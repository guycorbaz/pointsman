use axum::body::Body;
use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_LANGUAGE, CONTENT_DISPOSITION, HOST, LOCATION, ORIGIN, VARY};
use http_body_util::BodyExt;
use jiff::SignedDuration;
use tempfile::TempDir;
use tower::ServiceExt;

mod configurator;
mod discard;
mod folders;
mod incidents;
mod mail;
mod moves;
mod retention;
mod routing;
mod undo;

use std::cell::RefCell;
use std::time::Duration;

use super::*;
use crate::auth::PersonActor;
use crate::config::IMPORT_LIMIT;
use crate::intake::tests::Fake;
use crate::intake::{InputStatus, Reason, SourceKept, Unavailable};
use crate::routing::Executor;
use crate::store::tests::{MINIMAL, add_document, add_duplicate, configuration, leave_queue, raw};
use crate::store::{Activation, SnapshotFailure, SnapshotOutcome, Source};
use crate::task::Bell;

const GIB: u64 = 1024 * 1024 * 1024;

struct App {
    folder: TempDir,
    /// Where destinations may be.
    shares: TempDir,
    store: Arc<Store>,
    files: Fake,
    monitor: Monitor,
    /// Runs nothing until `start` is called.
    executor: RefCell<Option<(Executor, Bell)>>,
    desk: Desk,
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl App {
    /// On a database without revision.
    fn empty() -> Self {
        Self::answering_within(Duration::from_secs(30))
    }

    fn answering_within(answer: Duration) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(folder.path()).unwrap());
        let files = Fake::with_free_space(100 * GIB);
        let monitor = Monitor::new(folder.path().to_owned(), files.clone());
        let executor = Executor::answering_within(store.clone(), answer);
        Self {
            folder,
            shares: tempfile::tempdir().unwrap(),
            store,
            files,
            monitor,
            desk: executor.0.desk(),
            executor: RefCell::new(Some(executor)),
        }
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
        let response = router(self.store.clone(), self.monitor.clone(), self.desk.clone())
            .oneshot(request)
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        let answer = Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8_lossy(&body).into_owned(),
        };
        let content_type = answer.headers.get(CONTENT_TYPE);
        if content_type.is_some_and(|value| value.as_bytes().starts_with(b"text/html")) {
            let missing = answer.body.split("Unknown localization").nth(1);
            let missing = missing.map(|it| it.split('<').next());
            assert_eq!(missing, None, "a key without a text");
            assert!(!answer.body.contains("{$"), "{}", answer.body);
        }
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

    async fn post(&self, uri: &str) -> Answer {
        self.send(Request::post(uri).body(Body::empty()).unwrap())
            .await
    }

    /// Skips a document on the page of this queue.
    async fn skip(&self, id: &str, queue: &str) -> Answer {
        self.form(&format!("/documents/{id}/skip"), &[("queue", queue)])
            .await
    }

    /// With the queue `inbox` active, and its entries.
    fn with_queue() -> Self {
        let app = Self::empty();
        app.activate(&with_entries());
        app
    }

    /// Adds a document to the queue `inbox`.
    fn add(&self, name: &str, content: &[u8]) -> String {
        add_document(&self.store, name, content)
    }

    /// Adds a document with the content of another one: it is held.
    fn add_duplicate(&self, name: &str, of: &str) -> String {
        add_duplicate(&self.store, name, b"x", of)
    }

    fn states(&self) -> Vec<String> {
        raw(self.folder.path())
            .prepare("SELECT state FROM documents ORDER BY id")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn set_status(&self, input: &str, status: InputStatus) {
        self.monitor.set_status(input, status);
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

fn with_entries() -> String {
    "schema = 1
[[destination]]
id = \"out\"
path = \"/nas/out\"
[[queue]]
id = \"inbox\"
label = \"À <trier>\"
[[input]]
id = \"scans\"
label = \"Scanner\"
path = \"/nas/scans\"
queue = \"inbox\"
[[entry]]
id = \"b\"
queue = \"inbox\"
label = \"Zèbre & Cie\"
description = \"Première <description>\"
route = [{ copy = \"out\" }, { release = true }]
[[entry]]
id = \"a\"
queue = \"inbox\"
label = \"Archive\"
description = \"Second one\"
route = [{ copy = \"out\" }, { release = true }]
"
    .to_owned()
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
    assert!(body.contains("Files"), "{body}");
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
    for (app, config, intake) in [
        (App::empty(), "none", "paused_config"),
        (App::configured(), "valid", "running"),
    ] {
        let health = app.get("/health").await;
        assert_eq!(health.status, StatusCode::OK);
        assert_eq!(health.headers[CONTENT_TYPE], "application/json");
        assert_eq!(
            health.body,
            format!(
                r#"{{"status":"ok","version":"{VERSION}","executor":"idle","oldest_running_routing_s":null,"config":"{config}","intake":"{intake}","snapshot_last_ok_at":null,"free_mb":102400,"abandoned_operations":0}}"#
            )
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
        "3 destinations<",
        "2 queues<",
        "4 entries<",
        "Importing replaces the whole active configuration.",
        "Replace the active configuration",
        // The folders of the example do not exist here.
        "5 warnings.",
        "Line 19, destination[0].path: This folder does not exist now.",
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
    assert_eq!(app.get("/queues/inbox").await.status, StatusCode::OK);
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

fn contains_all(page: &str, texts: &[&str]) {
    for text in texts {
        assert!(page.contains(text), "{text}: {page}");
    }
}

fn position(page: &str, text: &str) -> usize {
    page.find(text).unwrap_or_else(|| panic!("{text}: {page}"))
}

#[tokio::test]
async fn the_only_queue_opens_by_itself_unless_something_needs_attention() {
    let app = App::with_queue();
    let mut waiting = InputStatus::default();
    waiting.count(Reason::Waiting, 2);
    waiting.count(Reason::Ignored, 1);
    for status in [None, Some(InputStatus::default()), Some(waiting)] {
        if let Some(status) = status {
            app.set_status("scans", status);
        }
        let answer = app.get("/").await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER);
        assert_eq!(answer.headers[LOCATION], "/queues/inbox");
    }
    let mut incomplete = InputStatus::default();
    incomplete.count(Reason::PossiblyIncomplete, 1);
    app.set_status("scans", incomplete);
    assert_eq!(app.get("/").await.status, StatusCode::OK);
    app.set_status("scans", InputStatus::default());
    app.files.set_free_space(GIB * 3 / 2);
    assert_eq!(app.get("/").await.status, StatusCode::OK);

    app.files.set_free_space(100 * GIB);
    let second = with_entries() + "[[queue]]\nid = \"second\"\nlabel = \"Second\"\n";
    app.activate(&second);
    let page = app.get("/").await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(&page.body, &["À &#60;trier&#62;", "/queues/second"]);
}

#[tokio::test]
async fn the_overview_shows_counts_ages_and_what_is_left_behind() {
    let app = App::with_queue();
    for _ in 0..2 {
        app.add("scan.pdf", b"x");
    }
    raw(app.folder.path())
        .execute(
            "UPDATE documents SET taken_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-3 days', '-1 hour')
             WHERE id = (SELECT MIN(id) FROM documents)",
            [],
        )
        .unwrap();
    let mut status = InputStatus::default();
    for (reason, files) in [
        (Reason::Waiting, 1),
        (Reason::PossiblyIncomplete, 2),
        (Reason::Empty, 3),
        (Reason::Subfolder, 4),
        (Reason::Ignored, 5),
        (Reason::UnreadableName, 1),
    ] {
        status.count(reason, files);
    }
    app.set_status("scans", status);
    let page = app.get("/").await.body;
    contains_all(
        &page,
        &[
            "2 documents<",
            "Oldest waiting: 3 days",
            "Scanner",
            "Error",
            "16 files present but not taken",
            "1 waiting until unchanged",
            "2 possibly incomplete",
            "3 empty (0 bytes)",
            "4 in subfolders",
            "5 with an ignored name",
            "1 with an unreadable name",
            "The input Scanner holds a file whose name is not valid text",
            "Pointsman leaves these files where they are.",
        ],
    );
    let page = app.get_in("/", "fr").await.body;
    contains_all(
        &page,
        &[
            "Le plus ancien attend depuis 3 jours",
            "16 fichiers présents",
        ],
    );
}

#[tokio::test]
async fn an_input_with_a_problem_is_named_with_its_reason() {
    let app = App::with_queue();
    for (status, english, french) in [
        (
            InputStatus {
                unavailable: Some(Unavailable::NotFound),
                ..InputStatus::default()
            },
            "The input Scanner is unavailable: the folder is missing.",
            "L&#39;entrée Scanner est indisponible : le dossier est introuvable.",
        ),
        (
            InputStatus {
                source_kept: Some(SourceKept::ReadOnly),
                ..InputStatus::default()
            },
            "cannot delete files from the input Scanner: the folder is read-only.",
            "supprimer les fichiers de l&#39;entrée Scanner : le dossier est en lecture seule.",
        ),
        (
            InputStatus {
                failed: true,
                ..InputStatus::default()
            },
            "could not take files from the input Scanner because of an internal error",
            "de l&#39;entrée Scanner à cause d&#39;une erreur interne",
        ),
    ] {
        app.set_status("scans", status);
        for uri in ["/", "/queues/inbox", "/config"] {
            let page = app.get(uri).await.body;
            contains_all(&page.replace("&#39;", "'"), &[english]);
            contains_all(&app.get_in(uri, "fr").await.body, &[french]);
        }
    }
}

/// Every reason an input can give has its words.
#[tokio::test]
async fn every_reason_has_its_words() {
    let app = App::with_queue();
    let unavailable = [
        Unavailable::NotFound,
        Unavailable::PermissionDenied,
        Unavailable::NotADirectory,
        Unavailable::Other,
    ]
    .map(|reason| InputStatus {
        unavailable: Some(reason),
        ..InputStatus::default()
    });
    let kept = [
        SourceKept::PermissionDenied,
        SourceKept::ReadOnly,
        SourceKept::Unverified,
        SourceKept::Other,
    ]
    .map(|reason| InputStatus {
        source_kept: Some(reason),
        ..InputStatus::default()
    });
    let mut all = InputStatus::default();
    for reason in [
        Reason::Waiting,
        Reason::LowSpace,
        Reason::PossiblyIncomplete,
        Reason::Empty,
        Reason::Subfolder,
        Reason::Ignored,
        Reason::UnreadableName,
        Reason::Unreadable,
    ] {
        all.count(reason, 1);
    }
    for status in unavailable.into_iter().chain(kept).chain([all]) {
        app.set_status("scans", status);
        // `send` refuses a page with a missing text.
        assert_eq!(app.get("/").await.status, StatusCode::OK);
        assert_eq!(app.get_in("/", "fr").await.status, StatusCode::OK);
    }
}

#[tokio::test]
async fn low_space_shows_on_every_page() {
    let app = App::with_queue();
    let id = app.add("scan.pdf", b"x");
    let document = format!("/documents/{id}");
    for (free, notice) in [
        (
            GIB * 3 / 2,
            "has 1.5 GiB left. Below 1 GiB, Pointsman takes no new file.",
        ),
        (
            GIB / 2,
            "has only 512 MiB left, so Pointsman takes no new file.",
        ),
    ] {
        app.files.set_free_space(free);
        for uri in [
            "/",
            "/queues/inbox",
            &document,
            "/config",
            "/queues/unknown",
        ] {
            contains_all(&app.get(uri).await.body, &[notice]);
        }
    }
    contains_all(
        &app.get_in("/config", "fr").await.body,
        &["n&#39;a plus que 512 Mio de libre ; Pointsman"],
    );
}

#[tokio::test]
async fn without_queue_the_overview_leads_to_the_configuration() {
    let page = App::configured().get("/").await.body;
    contains_all(&page, &["No queue yet.", "href=\"/config\""]);
}

#[tokio::test]
async fn a_queue_opens_on_its_oldest_document_with_its_preview_and_entries() {
    let app = App::with_queue();
    let first = app.add("Facture <1>.pdf", &[b'x'; 2048]);
    app.add("second.png", b"x");
    let page = app.get("/queues/inbox").await;
    assert_eq!(page.status, StatusCode::OK);
    let body = page.body;
    contains_all(
        &body,
        &[
            "Facture &#60;1&#62;.pdf",
            "2 KiB · input Scanner",
            "2 documents · oldest waiting less than 1 minute",
            &format!("<iframe src=\"/documents/{first}/file\""),
            "Open in new tab",
            "All documents (2)",
            "data-close>Close</button>",
            &format!("hx-post=\"/documents/{first}/claim\" hx-trigger=\"every 60s\""),
            "Zèbre &#38; Cie",
            "Première &#60;description&#62;",
            "aria-current=\"page\"",
            "<span class=\"badge\">2</span>",
        ],
    );
    // In the order of the configuration, and none chosen.
    assert!(position(&body, "Zèbre") < position(&body, "Archive"));
    assert_eq!(body.matches("class=\"entry\" name=\"entry\"").count(), 2);
    assert!(!body.contains("autofocus") && !body.contains("checked"));
    assert_eq!(body.matches("<form").count(), 2, "the entries and Skip");

    let claims: i64 = raw(app.folder.path())
        .query_row(
            "SELECT COUNT(*) FROM claims WHERE document_id = ?1 AND actor_id = 'local'",
            [&first],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(claims, 1);
}

#[tokio::test]
async fn a_page_loads_nothing_from_elsewhere_and_runs_no_inline_code() {
    let app = App::with_queue();
    let empty = app.get("/queues/inbox").await.body;
    app.add("a.pdf", b"x");
    let full = app.get("/queues/inbox").await.body;
    for page in [empty, full, app.get("/config").await.body] {
        for text in [
            "http://", "https://", "style=", "<style", "hx-on", "onclick", "\"//",
        ] {
            assert!(!page.contains(text), "{text}: {page}");
        }
        for script in page.split("<script").skip(1) {
            assert!(script.starts_with(" src=\"/assets/"), "{script}");
        }
    }
    let script = app.get("/assets/js/htmx-4.0.2.min.js").await;
    assert_eq!(script.status, StatusCode::OK);
    assert!(
        script.headers[CONTENT_TYPE]
            .to_str()
            .unwrap()
            .contains("javascript")
    );
}

#[tokio::test]
async fn an_empty_queue_says_so_and_asks_again() {
    let app = App::with_queue();
    let page = app.get("/queues/inbox").await.body;
    contains_all(
        &page,
        &[
            "Nothing waiting in À &#60;trier&#62;.",
            "hx-get=\"/queues/inbox\" hx-trigger=\"every 10s\"",
        ],
    );
    contains_all(
        &app.get_in("/queues/inbox", "fr").await.body,
        &["Rien en attente dans"],
    );
}

#[tokio::test]
async fn a_queue_without_entry_still_shows_its_document() {
    let app = App::empty();
    app.activate("schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n");
    app.add("a.pdf", b"x");
    let page = app.get("/queues/inbox").await.body;
    contains_all(&page, &["a.pdf", "This queue has no entries yet."]);
}

#[tokio::test]
async fn skip_shows_the_next_document_and_wraps() {
    let app = App::with_queue();
    let ids = [app.add("a", b"x"), app.add("b", b"x"), app.add("c", b"x")];
    for (current, next) in [(0, 1), (1, 2), (2, 0)] {
        let answer = app.skip(&ids[current], "inbox").await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER);
        assert_eq!(
            answer.headers[LOCATION].to_str().unwrap(),
            format!("/documents/{}", ids[next])
        );
    }
    leave_queue(app.folder.path(), &ids[0]);
    let answer = app.skip(&ids[0], "inbox").await;
    assert_eq!(answer.headers[LOCATION], "/queues/inbox");
}

#[tokio::test]
async fn any_document_opens_from_the_list() {
    let app = App::with_queue();
    let ids = [app.add("a.pdf", b"x"), app.add("b.pdf", b"x")];
    let uri = format!("/queues/inbox/documents?current={}", ids[1]);
    let request = Request::get(&uri).header("HX-Request", "true");
    let fragment = app.send(request.body(Body::empty()).unwrap()).await.body;
    assert!(!fragment.contains("<html"), "{fragment}");
    assert!(position(&fragment, "a.pdf") < position(&fragment, "b.pdf"));
    contains_all(
        &fragment,
        &[
            &format!("href=\"/documents/{}\">", ids[0]),
            &format!("href=\"/documents/{}\" aria-current=\"true\">", ids[1]),
        ],
    );
    let page = app.get(&uri).await;
    contains_all(&page.body, &["<html", "a.pdf", "b.pdf"]);
    let vary: Vec<_> = page.headers.get_all(VARY).iter().collect();
    assert_eq!(vary, ["Accept-Language", "HX-Request"]);

    let page = app.get(&format!("/documents/{}", ids[1])).await.body;
    contains_all(&page, &["b.pdf", "Skip to next document"]);
}

#[tokio::test]
async fn unknown_and_routed_documents_lead_to_a_page_that_says_so() {
    let app = App::with_queue();
    let id = app.add("secret-name.pdf", b"x");
    leave_queue(app.folder.path(), &id);
    let answer = app.get(&format!("/documents/{id}")).await;
    assert_eq!(answer.status, StatusCode::SEE_OTHER);
    assert_eq!(answer.headers[LOCATION], "/queues/inbox");
    for uri in [
        "/documents/unknown",
        "/documents/unknown/file",
        "/queues/unknown",
        "/queues/unknown/documents",
    ] {
        let page = app.get(uri).await;
        assert_eq!(page.status, StatusCode::NOT_FOUND, "{uri}");
        contains_all(&page.body, &["There is no such"]);
        assert!(!page.body.contains("secret-name"), "{}", page.body);
    }
    assert_eq!(
        app.skip("unknown", "inbox").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_claim_is_renewed_unless_somebody_else_holds_it() {
    let app = App::with_queue();
    let id = app.add("a.pdf", b"x");
    let uri = format!("/documents/{id}/claim");
    assert_eq!(app.post(&uri).await.status, StatusCode::NO_CONTENT);
    raw(app.folder.path())
        .execute("UPDATE claims SET actor_id = 'other'", [])
        .unwrap();
    assert_eq!(app.post(&uri).await.status, StatusCode::CONFLICT);
    leave_queue(app.folder.path(), &id);
    assert_eq!(app.post(&uri).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn only_the_allowed_types_are_served_to_be_shown() {
    let app = App::with_queue();
    for (name, content_type, disposition) in [
        ("a.PDF", "application/pdf", "inline"),
        ("a.jpeg", "image/jpeg", "inline"),
        ("a.webp", "image/webp", "inline"),
        ("a.html", "application/octet-stream", "attachment"),
        ("a.svg", "application/octet-stream", "attachment"),
        ("a.docx", "application/octet-stream", "attachment"),
    ] {
        let id = app.add(name, b"content");
        let file = app.get(&format!("/documents/{id}/file")).await;
        assert_eq!(file.status, StatusCode::OK);
        assert_eq!(file.body, "content");
        assert_eq!(file.headers[CONTENT_TYPE], content_type, "{name}");
        let expected = format!("{disposition}; filename=\"{name}\"; filename*=UTF-8''{name}");
        assert_eq!(
            file.headers[CONTENT_DISPOSITION].to_str().unwrap(),
            expected
        );
        assert_eq!(file.headers[X_CONTENT_TYPE_OPTIONS], "nosniff");

        let page = app.get(&format!("/documents/{id}")).await.body;
        let no_preview = disposition == "attachment";
        assert_eq!(page.contains("No preview for this file type."), no_preview);
        assert_eq!(page.contains("Download"), no_preview);
        assert_eq!(page.contains("Open in new tab"), !no_preview);
    }
}

#[tokio::test]
async fn a_part_of_a_file_can_be_asked_for() {
    let app = App::with_queue();
    let id = app.add("a.pdf", b"0123456789");
    let request = Request::get(format!("/documents/{id}/file"))
        .header("range", "bytes=2-4")
        .body(Body::empty())
        .unwrap();
    let part = app.send(request).await;
    assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.body, "234");
    assert_eq!(part.headers[CONTENT_TYPE], "application/pdf");
}

#[tokio::test]
async fn a_stored_file_that_is_gone_or_cut_is_said_to_be_unreadable() {
    let app = App::with_queue();
    let id = app.add("secret-name.pdf", b"content");
    let stored = app.store.documents_folder().join(&id);
    std::fs::write(&stored, b"cont").unwrap();
    for _ in ["cut", "gone"] {
        let page = app.get(&format!("/documents/{id}")).await;
        assert_eq!(page.status, StatusCode::OK);
        contains_all(&page.body, &["The file cannot be read.", "Archive"]);
        assert!(!page.body.contains("<iframe"));

        let file = app.get(&format!("/documents/{id}/file")).await;
        assert_eq!(file.status, StatusCode::INTERNAL_SERVER_ERROR);
        contains_all(&file.body, &["The file cannot be read."]);
        assert!(!file.body.contains("secret-name"), "{}", file.body);
        let _ = std::fs::remove_file(&stored);
    }
}

#[tokio::test]
async fn an_import_that_removes_a_queue_in_use_is_refused_in_both_steps() {
    let app = App::with_queue();
    app.add("a.pdf", b"x");
    for page in [
        app.check(MINIMAL.as_bytes()).await,
        app.confirm(MINIMAL, "1").await,
    ] {
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
        contains_all(
            &page.body,
            &[
                "The file has 1 error. Nothing was imported.",
                "The queue inbox cannot be removed or renamed: 1 document still needs it",
                "state.in_use",
            ],
        );
        assert!(!page.body.contains("/config/import/confirm"));
    }
    assert_eq!(app.store.active().unwrap().unwrap().number, 1);
}

#[tokio::test]
async fn with_an_invalid_configuration_the_documents_stay_within_reach() {
    let mut app = App::with_queue();
    let id = app.add("a.pdf", b"x");
    raw(app.folder.path())
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();
    app.store = Arc::new(Store::open(app.folder.path()).unwrap());
    let page = app.get("/").await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(
        &page.body,
        &["The active configuration has errors", "/queues/inbox"],
    );
    let page = app.get("/queues/inbox").await.body;
    contains_all(
        &page,
        &["a.pdf", &id, "The active configuration has errors"],
    );
    assert!(!page.contains("This queue has no entries yet."));
}

#[tokio::test]
async fn a_held_document_says_why_and_leads_to_the_earlier_one() {
    let app = App::with_queue();
    let first = app.add("first <1>.pdf", b"x");
    let held = app.add_duplicate("second.pdf", &first);
    let uri = format!("/documents/{held}");
    let link = format!("<a href=\"/documents/{first}\">");
    let page = app.get(&uri).await.body;
    let title = "Held: same content already waiting";
    contains_all(
        &page,
        &[
            "is already waiting in À &#60;trier&#62; (file first &#60;1&#62;.pdf). \
             Routing both may deliver it twice.",
            &format!("{link}See the earlier document</a>"),
            "<iframe",
            "Skip to next document",
        ],
    );
    assert_eq!(page.matches(title).count(), 2, "badge and panel: {page}");
    assert!(position(&page, title) < position(&page, "second.pdf</h1>") + 200);
    let panel = position(&page, "class=\"condition-panel\"");
    assert!(position(&page, "class=\"entry-column\"") < panel);
    assert!(panel < position(&page, "class=\"entry\""));
    // No way out but the entries, the skip, the discard, the file and the other documents.
    assert_eq!(page.matches("<form").count(), 2);
    let discard = format!("<a class=\"button\" href=\"/documents/{held}/discard\">Discard…</a>");
    assert!(page.contains(&discard), "{page}");
    for text in ["Delete", "delete", "Trash", "trash"] {
        assert!(!page.contains(text), "{text}: {page}");
    }
    contains_all(
        &app.get_in(&uri, "fr").await.body,
        &[
            "Retenu : même contenu déjà en attente",
            "attend déjà dans À &#60;trier&#62; (fichier first &#60;1&#62;.pdf)",
            &format!("{link}Voir le document précédent</a>"),
        ],
    );
    let page = app.get(&format!("/documents/{first}")).await.body;
    assert!(!page.contains("condition-"), "{page}");

    leave_queue(app.folder.path(), &first);
    let page = app.get(&uri).await.body;
    contains_all(
        &page,
        &[
            "Held: same content taken before",
            "Pointsman took a file with the same content before.",
        ],
    );
    assert!(!page.contains(&first), "{page}");
    assert!(!page.contains(title), "{page}");
    contains_all(
        &app.get_in(&uri, "fr").await.body,
        &["Retenu : même contenu déjà pris"],
    );
}

#[tokio::test]
async fn a_held_document_needs_attention_on_every_page() {
    let app = App::with_queue();
    let first = app.add("a.pdf", b"x");
    let dot = "class=\"attention-dot\"";
    assert!(!app.get("/config").await.body.contains(dot));
    assert_eq!(app.get("/").await.status, StatusCode::SEE_OTHER);

    app.add_duplicate("b.pdf", &first);
    let page = app.get("/").await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(&page.body, &["2 documents<", ">1 held<", dot]);
    contains_all(&app.get_in("/", "fr").await.body, &[">1 retenu<"]);
    contains_all(&app.get("/config").await.body, &[dot, "needs attention"]);
    contains_all(
        &app.get_in("/config", "fr").await.body,
        &["demande votre attention"],
    );

    let list = app.get("/queues/inbox/documents").await.body;
    assert_eq!(list.matches("class=\"condition-badge\"").count(), 1);
    assert!(position(&list, "b.pdf") < position(&list, "Held: same content already waiting"));
}

#[tokio::test]
async fn no_request_releases_a_held_document() {
    let app = App::with_queue();
    let first = app.add("a.pdf", b"x");
    let held = app.add_duplicate("b.pdf", &first);
    let last = app.add("c.pdf", b"y");
    let states = app.states();
    assert_eq!(states, ["queued", "held", "queued"]);

    // In its place: the skip of the first leads to it, its own to the last.
    for (current, next) in [(&first, &held), (&held, &last), (&last, &first)] {
        let answer = app.skip(current, "inbox").await;
        assert_eq!(answer.headers[LOCATION], *format!("/documents/{next}"));
    }
    for (uri, expected) in [("", 200), ("/file", 200)] {
        let answer = app.get(&format!("/documents/{held}{uri}")).await;
        assert_eq!(answer.status.as_u16(), expected, "{uri}");
    }
    for (action, expected) in [
        ("claim", 204),
        // Without the form of a page.
        ("route", 415),
        ("discard", 415),
        ("confirm", 404),
    ] {
        let uri = format!("/documents/{held}/{action}?confirm_hold=true");
        assert_eq!(app.post(&uri).await.status.as_u16(), expected, "{action}");
    }
    for uri in ["/", "/queues/inbox", "/queues/inbox/documents", "/config"] {
        assert_eq!(app.get(uri).await.status, StatusCode::OK, "{uri}");
    }
    app.activate(&with_entries().replace("Scanner", "Other"));
    assert_eq!(app.states(), states);
}

#[tokio::test]
async fn an_earlier_document_in_a_queue_out_of_sight_is_not_revealed() {
    let app = App::with_queue();
    let first = app.add("secret-name.pdf", b"x");
    let held = app.add_duplicate("b.pdf", &first);
    // As for a person who may not see its queue: the context lacks it.
    raw(app.folder.path())
        .execute(
            "UPDATE documents SET queue_id = 'elsewhere' WHERE id = ?1",
            [&first],
        )
        .unwrap();
    let page = app.get(&format!("/documents/{held}")).await.body;
    contains_all(
        &page,
        &["Pointsman took a file with the same content before."],
    );
    let list = app.get("/queues/inbox/documents").await.body;
    for (body, titles) in [(page, 2), (list, 1)] {
        let title = "Held: same content taken before";
        assert_eq!(body.matches(title).count(), titles, "{body}");
        for text in ["already waiting", "secret-name", "elsewhere", &first] {
            assert!(!body.contains(text), "{text}: {body}");
        }
    }
}

/// What the job does at the end of a snapshot.
fn record(app: &App, outcome: SnapshotOutcome, hours_ago: i64) {
    let at = Timestamp::now() - SignedDuration::from_hours(hours_ago);
    app.store.record_snapshot(outcome, at).unwrap();
}

const WRITTEN: SnapshotOutcome = SnapshotOutcome::Written {
    documents: 1,
    seconds: 0,
};

#[tokio::test]
async fn a_failed_snapshot_shows_on_every_page_until_the_next_success() {
    let mut app = App::with_queue();
    let document = format!("/documents/{}", app.add("a.pdf", b"x"));
    assert_eq!(app.get("/").await.status, StatusCode::SEE_OTHER);
    let pages = ["/", "/queues/inbox", &document, "/config", "/queues/none"];

    let failed = SnapshotOutcome::Failed(SnapshotFailure::LowSpace);
    record(&app, failed, 1);
    for uri in pages {
        let notice = "The snapshot failed (not enough space). There is no good snapshot yet.";
        contains_all(&app.get(uri).await.body, &[notice]);
    }
    record(&app, WRITTEN, 1);
    for uri in pages {
        assert!(
            !app.get(uri).await.body.contains("snapshot failed"),
            "{uri}"
        );
    }
    for failure in SnapshotFailure::ALL {
        record(&app, SnapshotOutcome::Failed(failure), 0);
        // `send` refuses a page with a missing text.
        app.get("/config").await;
        app.get_in("/config", "fr").await;
    }
    record(&app, failed, 0);
    app.store = Arc::new(Store::open(app.folder.path()).unwrap());
    for uri in pages {
        contains_all(
            &app.get(uri).await.body.replace("&#39;", "'"),
            &["Last night's snapshot failed (not enough space). The last good snapshot is from "],
        );
        contains_all(
            &app.get_in(uri, "fr").await.body.replace("&#39;", "'"),
            &["L'instantané de cette nuit a échoué (espace insuffisant). Le dernier"],
        );
    }

    app.activate(&format!("{}[snapshot]\nenabled = false\n", with_entries()));
    assert!(!app.get("/config").await.body.contains("snapshot failed"));
    assert_eq!(app.get("/").await.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn health_is_degraded_without_a_recent_snapshot() {
    let app = App::configured();
    let health = async || -> (u16, serde_json::Value) {
        let answer = app.get("/health").await;
        let body = serde_json::from_str(&answer.body).unwrap();
        (answer.status.as_u16(), body)
    };
    let shift = |sql: &str| raw(app.folder.path()).execute(sql, []).unwrap();
    let (_, body) = health().await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["snapshot_last_ok_at"], serde_json::Value::Null);

    // Since the first event, as long as there is no success.
    shift("UPDATE journal_events SET at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-37 hours')");
    let (status, body) = health().await;
    assert_eq!((status, &body["status"]), (200, &"degraded".into()));

    record(&app, WRITTEN, 37);
    record(&app, SnapshotOutcome::Failed(SnapshotFailure::Other), 1);
    let (status, body) = health().await;
    assert_eq!((status, &body["status"]), (200, &"degraded".into()));
    assert!(body["snapshot_last_ok_at"].is_string());
    record(&app, WRITTEN, 35);
    assert_eq!(health().await.1["status"], "ok");
    record(&app, WRITTEN, 37);
    app.activate("schema = 1\nsnapshot.enabled = false");
    assert_eq!(health().await.1["status"], "ok");

    shift("DROP TABLE config_revisions");
    let (status, body) = health().await;
    assert_eq!((status, &body["status"]), (503, &"degraded".into()));
    assert_eq!(body["version"], VERSION);
}

#[tokio::test]
async fn documents_held_after_a_restore_say_so() {
    let app = App::with_queue();
    let first = app.add("a.pdf", b"x");
    raw(app.folder.path())
        .execute(
            "INSERT INTO meta VALUES ('restored_mark', '2026-12-10T02:00:00.000Z')",
            [],
        )
        .unwrap();
    assert_eq!(app.store.hold_after_restore().unwrap(), Some(1));
    let notice = "1 document is held after a restore. It needs a check before routing.";
    contains_all(&app.get("/config").await.body, &[notice]);

    let uri = format!("/documents/{first}");
    let page = app.get(&uri).await.body;
    let title = "Verify before routing";
    assert_eq!(page.matches(title).count(), 2, "badge and panel: {page}");
    contains_all(
        &page,
        &[
            notice,
            "Pointsman was restored from a backup taken on ",
            " Dec 2026, ",
            "Check its destinations before you route it.",
            "<iframe",
        ],
    );
    contains_all(
        &app.get_in(&uri, "fr").await.body.replace("&#39;", "'"),
        &[
            "1 document est retenu après une restauration.",
            "À vérifier avant l'envoi",
            "restauré à partir d'une sauvegarde du ",
        ],
    );
    let list = app.get("/queues/inbox/documents").await.body;
    assert_eq!(list.matches(title).count(), 1);
    contains_all(&app.get("/").await.body, &[notice, ">1 held<"]);

    raw(app.folder.path())
        .execute(
            "UPDATE documents SET state = 'queued', held_reason = NULL",
            [],
        )
        .unwrap();
    assert!(!app.get("/config").await.body.contains("after a restore"));
}
