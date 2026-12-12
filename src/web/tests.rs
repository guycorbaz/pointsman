use axum::body::Body;
use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_LANGUAGE, CONTENT_DISPOSITION, HOST, LOCATION, ORIGIN, VARY};
use http_body_util::BodyExt;
use tempfile::TempDir;
use tower::ServiceExt;

use super::*;
use crate::auth::PersonActor;
use crate::config::IMPORT_LIMIT;
use crate::store::tests::{MINIMAL, configuration, raw};
use crate::store::{Activation, Source};

struct App {
    folder: TempDir,
    store: Arc<Store>,
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl App {
    /// On a database without revision.
    fn empty() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(folder.path()).unwrap());
        Self { folder, store }
    }

    /// With revision 1 active.
    fn configured() -> Self {
        let app = Self::empty();
        assert_eq!(app.activate(MINIMAL), Activation::Added { number: 1 });
        app
    }

    fn activate(&self, text: &str) -> Activation {
        let actor = PersonActor::local().into();
        self.store
            .activate_revision(text, Source::Import, None, &actor)
            .unwrap()
    }

    fn revisions(&self) -> i64 {
        raw(self.folder.path())
            .query_row(
                "SELECT COUNT(*) FROM config_revisions JOIN journal_events
                 ON revision_id = config_revisions.id",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    async fn send(&self, request: Request) -> Answer {
        let response = router(self.store.clone()).oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        let answer = Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8(body.to_vec()).unwrap(),
        };
        assert!(!answer.body.contains("Unknown localization"));
        assert!(!answer.body.contains("{$"));
        answer
    }

    async fn get(&self, uri: &str) -> Answer {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    async fn get_in(&self, uri: &str, accept_language: &str) -> Answer {
        let request = Request::get(uri).header(ACCEPT_LANGUAGE, accept_language);
        self.send(request.body(Body::empty()).unwrap()).await
    }

    async fn check(&self, file: &[u8]) -> Answer {
        self.send(upload().body(upload_body(file)).unwrap()).await
    }

    async fn confirm(&self, toml: &str, base_revision: &str) -> Answer {
        let body = format!("base_revision={base_revision}&toml={}", encode(toml));
        let request = Request::post("/config/import/confirm")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }
}

fn upload() -> axum::http::request::Builder {
    Request::post("/config/import").header(CONTENT_TYPE, "multipart/form-data; boundary=edge")
}

fn upload_body(file: &[u8]) -> Body {
    let mut body = b"--edge\r\nContent-Disposition: form-data; name=\"file\"; \
        filename=\"p.toml\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        .to_vec();
    body.extend_from_slice(file);
    body.extend_from_slice(b"\r\n--edge--\r\n");
    Body::from(body)
}

/// Encodes a hidden field as a browser does: CRLF line ends, everything escaped.
fn encode(text: &str) -> String {
    text.replace('\n', "\r\n")
        .bytes()
        .map(|byte| format!("%{byte:02X}"))
        .collect()
}

/// The value of a hidden field of the confirmation form.
fn hidden(page: &str, name: &str) -> String {
    let start = format!("name=\"{name}\" value=\"");
    let (_, rest) = page.split_once(&start).expect("no such field");
    let (value, _) = rest.split_once('"').unwrap();
    value
        .replace("&#34;", "\"")
        .replace("&#39;", "'")
        .replace("&#60;", "<")
        .replace("&#62;", ">")
        .replace("&#38;", "&")
}

#[tokio::test]
async fn page_shows_the_name_and_version_in_english() {
    let app = App::configured();
    for accept_language in ["", "de", "fr;q=0", "fr;q=x"] {
        let page = app.get_in("/", accept_language).await;
        assert_eq!(page.status, StatusCode::OK);
        assert_eq!(page.headers[CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(page.headers[VARY], "Accept-Language");
        let body = page.body;
        assert!(body.contains(r#"<html lang="en">"#), "{body}");
        assert!(body.contains("<h1>Pointsman</h1>"), "{body}");
        // `scripts/smoke-test.sh` reads this one occurrence.
        let version = format!("Version {VERSION}<");
        assert_eq!(body.matches(&version).count(), 1, "{body}");
        assert!(body.contains("sends each incoming file"), "{body}");
        assert!(body.contains(r#"href="/config""#), "{body}");
    }
}

#[tokio::test]
async fn page_is_french_for_a_french_browser() {
    let page = App::configured().get_in("/", "fr-CH, en;q=0.5").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.headers[VARY], "Accept-Language");
    let body = page.body;
    assert!(body.contains(r#"<html lang="fr">"#), "{body}");
    assert!(body.contains(&format!("Version {VERSION}<")), "{body}");
    assert!(body.contains("envoie chaque fichier"), "{body}");
}

#[tokio::test]
async fn every_response_carries_the_security_headers() {
    let app = App::configured();
    let foreign = Request::post("/config/import").header("sec-fetch-site", "cross-site");
    let mut answers = vec![
        app.check(b"schema = 99").await,
        app.send(foreign.body(Body::empty()).unwrap()).await,
        App::empty().get("/").await,
    ];
    for (uri, expected) in [
        ("/", StatusCode::OK),
        ("/config", StatusCode::OK),
        ("/config/export", StatusCode::OK),
        ("/config/import", StatusCode::METHOD_NOT_ALLOWED),
        ("/health", StatusCode::OK),
        ("/assets/app.css", StatusCode::OK),
        ("/assets/missing.css", StatusCode::NOT_FOUND),
        ("/missing", StatusCode::NOT_FOUND),
    ] {
        let answer = app.get(uri).await;
        assert_eq!(answer.status, expected, "{uri}");
        answers.push(answer);
    }
    for answer in answers {
        assert_eq!(
            answer.headers[CONTENT_SECURITY_POLICY],
            "default-src 'self'; frame-ancestors 'self'"
        );
        assert_eq!(answer.headers[X_CONTENT_TYPE_OPTIONS], "nosniff");
    }
}

#[tokio::test]
async fn stylesheet_is_embedded_and_linked() {
    let app = App::configured();
    let page = app.get("/").await.body;
    assert!(page.contains(r#"href="/assets/app.css""#), "{page}");
    let stylesheet = app.get("/assets/app.css").await;
    assert_eq!(stylesheet.headers[CONTENT_TYPE], "text/css");
}

#[tokio::test]
async fn health_reports_ok_and_the_version() {
    for app in [App::empty(), App::configured()] {
        let health = app.get("/health").await;
        assert_eq!(health.status, StatusCode::OK);
        assert_eq!(health.headers[CONTENT_TYPE], "application/json");
        assert_eq!(
            health.body,
            format!(r#"{{"status":"ok","version":"{VERSION}"}}"#)
        );
    }
}

#[tokio::test]
async fn without_revision_every_page_leads_to_the_import() {
    let app = App::empty();
    for uri in ["/", "/unknown", "/configuration", "/queues/inbox"] {
        let answer = app.get(uri).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{uri}");
        assert_eq!(answer.headers[LOCATION], "/config", "{uri}");
    }
    assert_eq!(app.get("/assets/app.css").await.status, StatusCode::OK);
    assert_eq!(app.get("/config/export").await.headers[LOCATION], "/config");

    let page = app.get("/config").await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("Set up Pointsman"), "{}", page.body);
    assert!(page.body.contains(r#"action="/config/import""#));
    assert!(page.body.contains(r#"<label for="import-file">"#));
    assert!(!page.body.contains("/config/export"), "{}", page.body);
}

#[tokio::test]
async fn an_import_is_stored_only_once_confirmed() {
    let app = App::empty();
    let example = include_str!("../../examples/pointsman.toml");
    let page = app.check(example.as_bytes()).await;
    assert_eq!(page.status, StatusCode::OK);
    for text in [
        "The file is valid.",
        "1 input<",
        "2 destinations<",
        "1 queue<",
        "1 entry<",
        "Importing replaces the whole active configuration.",
        "Replace the active configuration",
        // The folders of the example do not exist here.
        "4 warnings.",
        "Line 13, destination[0].path: This folder does not exist now.",
    ] {
        assert!(page.body.contains(text), "{text}: {}", page.body);
    }
    assert_eq!(app.revisions(), 0);

    let toml = hidden(&page.body, "toml");
    assert_eq!(toml, example);
    let base = hidden(&page.body, "base_revision");
    let page = app.confirm(&toml, &base).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(
        page.body.contains("Imported. Active revision is now 1."),
        "{}",
        page.body
    );
    assert!(page.body.contains("Active revision 1 · saved "));
    assert!(page.body.contains(" · by local"));
    assert_eq!(app.revisions(), 1);
    assert_eq!(app.get("/").await.status, StatusCode::OK);
}

#[tokio::test]
async fn an_unchanged_export_changes_nothing() {
    let app = App::configured();
    let export = app.get("/config/export").await;
    assert_eq!(export.headers[CONTENT_TYPE], "text/plain; charset=utf-8");
    let today = jiff::ZonedDateTime::now().date();
    assert_eq!(
        export.headers[CONTENT_DISPOSITION],
        format!("attachment; filename=\"pointsman-config-rev-1-{today}.toml\"")
    );
    let stored = app.store.active().unwrap().unwrap().toml.clone();
    assert_eq!(export.body, stored);

    for page in [
        app.check(export.body.as_bytes()).await,
        app.confirm(&export.body, "1").await,
    ] {
        assert_eq!(page.status, StatusCode::OK);
        assert!(
            page.body
                .contains("No change from the active configuration."),
            "{}",
            page.body
        );
        assert!(!page.body.contains("/config/import/confirm"));
    }
    assert_eq!(app.revisions(), 1);
}

#[tokio::test]
async fn a_refused_file_lists_every_error_and_changes_nothing() {
    let app = App::configured();
    let file = r#"schema = 1
[[destination]]
id = "out"
path = "/nas/scans/out"
[[destination]]
id = "out"
path = "/nas/<b>"
[[queue]]
id = "inbox"
label = "Inbox"
[[input]]
id = "scans"
path = "/nas/scans"
queue = "inbox"
[[entry]]
id = "e"
queue = "inbox"
label = "E"
description = "E"
route = [{ copy = "nowhere" }, { release = true }]
"#;
    for page in [
        app.check(file.as_bytes()).await,
        app.confirm(file, "1").await,
    ] {
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
        for text in [
            "The file has 3 errors. Nothing was imported.",
            "Line 4, destination[0].path: This creates a loop: /nas/scans/out",
            "path.loop",
            "Line 6, destination[1].id: Another destination already uses the id out.",
            "id.duplicate",
            "Line 20, entry[0].route[0].copy: The destination nowhere does not exist.",
            "ref.destination",
            r#"<span class="line-number">6</span><span>id = &#34;out&#34;</span>"#,
            r#"role="alert" tabindex="-1" autofocus"#,
            "Active revision 1",
        ] {
            assert!(page.body.contains(text), "{text}: {}", page.body);
        }
        assert_eq!(page.body.matches("autofocus").count(), 1);
        assert!(!page.body.contains("/config/import/confirm"));
    }
    assert_eq!(app.revisions(), 1);
}

#[tokio::test]
async fn a_file_that_cannot_be_read_is_refused_and_located() {
    let app = App::configured();
    for (file, expected) in [
        (
            &b"schema = 1\nlabel = \n"[..],
            "Line 2: The file is not valid TOML: ",
        ),
        (
            b"schema = 1\n# caf\xe9",
            "Line 2: The file is not UTF-8 text.",
        ),
        (b"schema = 1\ntypo = 1", "Line 2, typo: Unknown key typo."),
        (b"", "Line 1, schema: The key schema is missing."),
        (b"schema = 99", "Line 1, schema: Schema 99 is not supported"),
    ] {
        let page = app.check(file).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(page.body.contains(expected), "{expected}: {}", page.body);
    }
    assert_eq!(app.revisions(), 1);
}

#[tokio::test]
async fn a_file_over_the_limit_is_refused_unread() {
    let app = App::empty();
    let padded = |size: usize| {
        let mut file = b"schema = 1\n#".to_vec();
        file.resize(size, b'x');
        file
    };
    let page = app.check(&padded(IMPORT_LIMIT)).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("The file is valid."));

    for size in [IMPORT_LIMIT + 1, 2 * IMPORT_LIMIT, 20 * IMPORT_LIMIT] {
        let page = app.check(&padded(size)).await;
        assert_eq!(page.status, StatusCode::PAYLOAD_TOO_LARGE, "{size}");
        let message = "This file is larger than 1 MiB and was not checked.";
        assert!(page.body.contains(message), "{size}");
    }
}

#[tokio::test]
async fn a_request_without_file_asks_for_one() {
    let app = App::empty();
    let nameless = "--edge\r\nContent-Disposition: form-data; name=\"file\"; filename=\"\"\r\n\r\n\r\n--edge--\r\n";
    let requests = [
        upload().body(Body::from(nameless)).unwrap(),
        upload().body(Body::from("--edge--\r\n")).unwrap(),
        upload().body(Body::from("nonsense")).unwrap(),
        Request::post("/config/import").body(Body::empty()).unwrap(),
        Request::post("/config/import/confirm")
            .body(Body::empty())
            .unwrap(),
    ];
    for request in requests {
        let page = app.send(request).await;
        assert_eq!(page.status, StatusCode::BAD_REQUEST);
        assert!(page.body.contains("Choose a configuration file first."));
    }
}

/// The defaults written out make the canonical text much longer than the file.
#[tokio::test]
async fn any_file_the_check_accepts_can_be_confirmed() {
    let app = App::empty();
    let mut file = String::from("schema=1\ndestination=[");
    for index in 0.. {
        let item = format!("{{id=\"{index:x}\",path=\"/{index:x}\"}},");
        if file.len() + item.len() + 1 > IMPORT_LIMIT {
            break;
        }
        file += &item;
    }
    file.push(']');
    let page = app.check(file.as_bytes()).await;
    assert_eq!(page.status, StatusCode::OK);
    let toml = hidden(&page.body, "toml");
    assert!(toml.len() > 4 * IMPORT_LIMIT, "{}", toml.len());
    let page = app.confirm(&toml, "0").await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("Active revision is now 1."));
}

#[tokio::test]
async fn warnings_are_listed_before_the_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().to_str().unwrap();
    std::fs::create_dir_all(format!("{root}/out/staging")).unwrap();
    let file = format!(
        "schema = 1
[[destination]]
id = \"a\"
path = \"{root}/out\"
staging = \"{root}/out/staging\"
allow_delete = true
[[destination]]
id = \"b\"
path = \"{root}/missing\"
"
    );
    let app = App::empty();
    let page = app.check(file.as_bytes()).await.body;
    for text in [
        "3 warnings. You can still import this file.",
        "Line 5, destination[0].staging: The staging folder lies inside the destination.",
        "Line 6, destination[0].allow_delete: Files here may be someone",
        "Line 9, destination[1].path: This folder does not exist now.",
        "/config/import/confirm",
    ] {
        assert!(page.contains(text), "{text}: {page}");
    }
}

#[tokio::test]
async fn a_stale_confirmation_is_refused_with_both_numbers() {
    let app = App::configured();
    let page = app.check(configuration(200).as_bytes()).await.body;
    let (toml, base) = (hidden(&page, "toml"), hidden(&page, "base_revision"));
    app.activate(&configuration(300));

    let page = app.confirm(&toml, &base).await;
    assert_eq!(page.status, StatusCode::CONFLICT);
    assert!(page.body.contains("(revision 1 → 2)"), "{}", page.body);
    assert!(page.body.contains("Active revision 2"), "{}", page.body);
    assert!(page.body.contains("Reload"));
    assert_eq!(app.revisions(), 2);
}

#[tokio::test]
async fn an_invalid_active_revision_shows_on_every_page_until_it_is_replaced() {
    let mut app = App::configured();
    raw(app.folder.path())
        .execute(
            "UPDATE config_revisions SET toml = 'schema = 1\ntypo = 1'",
            [],
        )
        .unwrap();
    app.store = Arc::new(Store::open(app.folder.path()).unwrap());

    let notice = "The active configuration has errors. Pointsman takes no new file";
    assert!(app.get("/").await.body.contains(notice));
    let page = app.get("/config").await.body;
    for text in [
        notice,
        "The active configuration has 1 error:",
        "Line 2, typo: Unknown key typo.",
    ] {
        assert!(page.contains(text), "{text}: {page}");
    }
    assert_eq!(app.get("/health").await.status, StatusCode::OK);

    let page = app.confirm(MINIMAL, "1").await.body;
    assert!(page.contains("Active revision is now 2."), "{page}");
    assert!(!page.contains(notice), "{page}");
}

#[tokio::test]
async fn a_change_from_another_site_is_refused() {
    let app = App::configured();
    for (name, value) in [
        ("sec-fetch-site", "cross-site"),
        (ORIGIN.as_str(), "http://example.org"),
    ] {
        for uri in ["/config/import", "/config/import/confirm", "/unknown"] {
            let request = Request::post(uri)
                .header(HOST, "nas:8080")
                .header(name, value)
                .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(
                    "base_revision=1&toml=schema%3D1%0Astore.min_free_mb%3D200",
                ))
                .unwrap();
            let page = app.send(request).await;
            assert_eq!(page.status, StatusCode::FORBIDDEN, "{uri}");
            assert!(page.body.contains("did not come from a Pointsman page"));
            assert!(page.body.contains("href=\"/config\""), "{}", page.body);
        }
    }
    assert_eq!(app.revisions(), 1);

    let request = Request::get("/config")
        .header("sec-fetch-site", "cross-site")
        .body(Body::empty())
        .unwrap();
    assert_eq!(app.send(request).await.status, StatusCode::OK, "a link");
}

#[tokio::test]
async fn a_database_failure_is_a_page_without_detail() {
    let app = App::configured();
    raw(app.folder.path())
        .execute_batch("DROP TABLE config_revisions")
        .unwrap();
    let page = app.get("/").await;
    assert_eq!(page.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(page.body.contains("internal error"), "{}", page.body);
    assert!(!page.body.contains("config_revisions"), "{}", page.body);
}
