use std::fs;
use std::path::PathBuf;

use super::*;
use crate::store::RoutingState;
use crate::store::tests::{add_file, routings};
use crate::task::Task;

/// Three destinations, `one` with a label, and the entries `both` (one and two) and
/// `three`.
const ROUTES: &str = r#"
schema = 1
[[destination]]
id = "one"
label = "Archive <1>"
path = "$/one"
[[destination]]
id = "two"
path = "$/two"
[[destination]]
id = "three"
path = "$/three"
consumer = "takes"
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "both"
queue = "inbox"
label = "Both <&>"
description = "One and two"
route = [{ copy = "one" }, { copy = "two" }, { release = true }]
[[entry]]
id = "three"
queue = "inbox"
label = "Third"
description = "Three"
route = [{ copy = "three" }, { release = true }]
"#;

const NAME: &str = "scan <1>.pdf";

impl App {
    pub fn with_routes() -> Self {
        Self::empty().and_routes()
    }

    fn and_routes(self) -> Self {
        for folder in ["one", "two", "three"] {
            fs::create_dir(self.path(folder)).unwrap();
        }
        let root = self.shares.path().to_str().unwrap();
        self.activate(&ROUTES.replace('$', root));
        self
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.shares.path().join(name)
    }

    /// Lets the routings run from now on.
    pub fn start(&self) {
        let (executor, bell) = self.executor.borrow_mut().take().unwrap();
        Task::start_with(executor, bell).unwrap();
    }

    fn file(&self, name: &str) -> String {
        add_file(&self.store, name, name.as_bytes())
    }

    pub async fn form(&self, uri: &str, fields: &[(&str, &str)]) -> Answer {
        let fields = fields.iter().map(|(name, value)| format!("{name}={value}"));
        let body = fields.collect::<Vec<_>>().join("&");
        let request = Request::post(uri)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }

    /// Sends a form and returns the address it leads to.
    pub async fn leads(&self, uri: &str, fields: &[(&str, &str)]) -> String {
        let answer = self.form(uri, fields).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{}", answer.body);
        answer.headers[LOCATION].to_str().unwrap().to_owned()
    }

    /// Chooses an entry and returns the page that tells the outcome.
    pub async fn choose(&self, id: &str, fields: &[(&str, &str)]) -> String {
        let address = self.leads(&format!("/documents/{id}/route"), fields).await;
        self.get(&address).await.body
    }

    pub fn last(&self, id: &str) -> crate::store::Routing {
        self.store.last_routing(id).unwrap().unwrap()
    }

    /// Leaves the document with its copy in `one` and none in `two`.
    pub async fn partly_deliver(&self) -> String {
        let id = self.file(NAME);
        // The name is taken by another file, and this destination wants no other name.
        let root = self.shares.path().to_str().unwrap();
        let text = ROUTES.replace('$', root);
        let refuse = "/two\"\non_name_taken = \"refuse\"";
        self.activate(&text.replace("/two\"", refuse));
        fs::write(self.path("two").join(NAME), "other").unwrap();
        let page = self.choose(&id, &[("entry", "both")]).await;
        contains_all(
            &page,
            &[
                "A different file named scan &#60;1&#62;.pdf is already in two",
                "Partly delivered",
            ],
        );
        fs::remove_file(self.path("two").join(NAME)).unwrap();
        id
    }
}

#[tokio::test]
async fn a_choice_routes_and_shows_the_next_document() {
    let app = App::with_routes();
    app.start();
    let ids = [app.file("a.pdf"), app.file(NAME), app.file("c.pdf")];
    let uri = format!("/documents/{}/route", ids[1]);
    let page = app.get(&format!("/documents/{}", ids[1])).await.body;
    contains_all(
        &page,
        &[
            &format!("action=\"{uri}\" hx-post=\"{uri}\""),
            "name=\"last_routing\" value=\"\"",
            "name=\"entry\" value=\"both\"",
            "data-running=\"Routing scan &#60;1&#62;.pdf to Both &#60;&#38;&#62;…\"",
        ],
    );
    let address = app
        .leads(&uri, &[("entry", "both"), ("last_routing", "")])
        .await;
    let routing = app.last(&ids[1]).id;
    assert_eq!(address, format!("/documents/{}?routing={routing}", ids[2]));
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "scan &#60;1&#62;.pdf sent to Both &#60;&#38;&#62;: 2 copies delivered and verified.",
            "Archive &#60;1&#62;: delivered and verified; it may already have been taken",
            "Whether the receiving application accepted it is checked in that application.",
            "role=\"status\"",
            "c.pdf</h1>",
        ],
    );
    assert!(!page.contains("disabled"), "{page}");
    assert_eq!(
        fs::read(app.path("one").join(NAME)).unwrap(),
        NAME.as_bytes()
    );

    // Twice: the document is gone from its queue.
    let address = app.leads(&uri, &[("entry", "three")]).await;
    contains_all(
        &app.get(&address).await.body,
        &["This document is no longer in this queue"],
    );
    assert!(fs::read_dir(app.path("three")).unwrap().next().is_none());

    // The empty queue keeps the message while it asks for documents.
    app.choose(&ids[0], &[("entry", "three")]).await;
    let uri = format!("/documents/{}/route", ids[2]);
    let address = app.leads(&uri, &[("entry", "three")]).await;
    let routing = app.last(&ids[2]).id;
    assert_eq!(address, format!("/queues/inbox?routing={routing}"));
    let page = app.get_in(&address, "fr").await.body;
    contains_all(
        &page,
        &[
            "c.pdf envoyé vers Third : 1 copie déposée et vérifiée.",
            &format!("hx-get=\"/queues/inbox?routing={routing}\""),
            "three : déposée et vérifiée<",
        ]
        .map(|text| text.trim_end_matches('<')),
    );
}

#[tokio::test]
async fn a_refusal_names_every_destination_and_keeps_the_document() {
    let app = App::with_routes();
    app.start();
    let id = app.file(NAME);
    fs::remove_dir(app.path("one")).unwrap();
    let page = app.choose(&id, &[("entry", "both")]).await;
    contains_all(
        &page,
        &[
            "Not routed. The destination Archive &#60;1&#62; is missing. Nothing was copied.",
            "role=\"alert\"",
            "scan &#60;1&#62;.pdf</h1>",
        ],
    );
    assert!(!page.contains("disabled") && !page.contains("condition-panel"));
    fs::remove_dir(app.path("two")).unwrap();
    fs::write(app.path("two"), "").unwrap();
    let page = app.choose(&id, &[("entry", "both")]).await;
    contains_all(
        &page,
        &["Archive &#60;1&#62;: folder missing", "two: not a folder"],
    );
    // Later, the header and the list tell.
    contains_all(
        &app.get(&format!("/documents/{id}")).await.body,
        &[
            "Last routing refused on ",
            "(Archive &#60;1&#62;): folder missing.",
        ],
    );
    contains_all(
        &app.get("/queues/inbox/documents").await.body,
        &["Last routing refused"],
    );
}

#[tokio::test]
async fn a_partly_delivered_document_says_what_is_missing() {
    let app = App::with_routes();
    app.start();
    let id = app.partly_deliver().await;
    let uri = format!("/documents/{id}");
    let page = app.get(&uri).await.body;
    contains_all(
        &page,
        &[
            "Routed with Both &#60;&#38;&#62; on ",
            "Delivered: Archive &#60;1&#62;. Missing: two.",
            "Delivers only the missing copies (1)",
            "Remove this copy…",
            "Last routing failed on ",
            "(two): name already taken.",
        ],
    );
    assert_eq!(page.matches("Delivers only").count(), 1);
    let overview = app.get("/").await;
    assert_eq!(overview.status, StatusCode::OK);
    contains_all(&overview.body, &["1 partly delivered", "attention-dot"]);
    contains_all(
        &app.get("/queues/inbox/documents").await.body,
        &["Partly delivered", "Last routing failed"],
    );

    // The copy was taken meanwhile: it is not delivered again, and nothing says that
    // it is there.
    fs::remove_file(app.path("one").join(NAME)).unwrap();
    let last = app.last(&id).id;
    let address = format!("{uri}/route");
    let address = app
        .leads(&address, &[("entry", "both"), ("last_routing", &last)])
        .await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "1 remaining copy delivered and verified. The others were delivered earlier.",
            "Archive &#60;1&#62;: delivered earlier and no longer there; not copied again",
            "two: delivered and verified",
        ],
    );
    for text in ["in place", "is in its folder"] {
        assert!(!page.contains(text), "{text}: {page}");
    }
    assert!(!app.path("one").join(NAME).exists());
}

#[tokio::test]
async fn another_entry_asks_once_what_becomes_of_the_copies() {
    let app = App::with_routes();
    app.start();
    let id = app.partly_deliver().await;
    let copy = app.store.copies(&id).unwrap()[0].id.clone();
    let uri = format!("/documents/{id}/route");
    let address = app.leads(&uri, &[("entry", "three")]).await;
    assert_eq!(address, format!("/documents/{id}?entry=three"));
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Choose for each one, then route to Third.",
            &format!("name=\"copy.{copy}\" value=\"leave\" checked"),
            &format!("name=\"copy.{copy}\" value=\"remove\""),
            "Route anyway",
            &format!("href=\"/documents/{id}\">Cancel"),
        ],
    );
    assert!(!page.contains("box-danger\" id=\"banner"), "{page}");
    assert_eq!(app.last(&id).state, RoutingState::Failed, "nothing began");

    // An older confirmation that does not answer it is told why.
    let stale = [("entry", "three"), ("confirmed", "yes")];
    let address = app.leads(&uri, &stale).await;
    contains_all(
        &app.get(&address).await.body,
        &[
            "Choose what happens to each copy already delivered",
            "Route anyway",
        ],
    );

    let decision = format!("copy.{copy}");
    let answer = [
        ("entry", "three"),
        ("confirmed", "yes"),
        (decision.as_str(), "remove"),
    ];
    let page = app.choose(&id, &answer).await;
    contains_all(
        &page,
        &[
            "1 copy delivered and verified.",
            "Archive &#60;1&#62;: copy removed by local",
        ],
    );
    assert!(!app.path("one").join(NAME).exists());
    assert!(app.path("three").join(NAME).exists());
}

#[tokio::test]
async fn a_held_document_routes_after_one_confirmation() {
    let app = App::with_routes();
    app.start();
    let first = app.file(NAME);
    app.choose(&first, &[("entry", "both")]).await;
    let routing = app.last(&first).id;
    let held = app.file(NAME);
    let uri = format!("/documents/{held}");
    let page = app.get(&uri).await.body;
    contains_all(
        &page,
        &[
            "Held: same content already routed",
            "A file with the same content was routed on ",
            " with Both &#60;&#38;&#62; (file scan &#60;1&#62;.pdf).",
            &format!("href=\"/routings/{routing}\">See the earlier routing"),
        ],
    );
    let route = format!("{uri}/route");
    let address = app.leads(&route, &[("entry", "three")]).await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Route to Third although the same content was already routed?",
            "name=\"confirm_hold\" value=\"true\"",
        ],
    );
    assert_eq!(app.states(), ["routed", "held"]);
    let confirmed = [("entry", "three"), ("confirm_hold", "true")];
    contains_all(
        &app.choose(&held, &confirmed).await,
        &["1 copy delivered and verified."],
    );
    assert_eq!(app.states(), ["routed", "routed"]);

    let page = app.get("/history").await.body;
    assert!(position(&page, "Third") < position(&page, "Both"));
    contains_all(&page, &["confirmed by local", "✓</span> done", "History"]);
    assert_eq!(page.matches("<tr>").count(), 3);
    let held_routing = app.last(&held).id;
    let older = app
        .get(&format!("/history?before={held_routing}"))
        .await
        .body;
    assert!(
        !older.contains("Third") && older.contains("Both"),
        "{older}"
    );
    let page = app.get(&format!("/routings/{routing}")).await.body;
    contains_all(
        &page,
        &[
            "Both &#60;&#38;&#62; · ",
            " · by local",
            "2 copies delivered",
        ],
    );
    assert_eq!(
        app.get("/routings/unknown").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_question_about_a_copy_knows_that_files_stay() {
    let app = App::with_routes();
    let root = app.shares.path().to_str().unwrap();
    let one = "path = \"$/one\"\n";
    let keeps = ROUTES.replace(one, &format!("{one}consumer = \"keeps\"\n"));
    assert_ne!(keeps, ROUTES);
    let refuse = "/two\"\non_name_taken = \"refuse\"";
    app.activate(&keeps.replace('$', root).replace("/two\"", refuse));
    app.start();
    let id = app.file(NAME);
    fs::write(app.path("two").join(NAME), "other").unwrap();
    app.choose(&id, &[("entry", "both")]).await;
    let last = app.last(&id).id;
    let files_stay = "Files stay there, so somebody may already rely on it";
    for uri in [
        format!("/documents/{id}"),
        format!("/documents/{id}?routing={last}"),
    ] {
        let page = app.get(&uri).await.body;
        let question =
            format!("Remove scan &#60;1&#62;.pdf from Archive &#60;1&#62;? {files_stay}");
        contains_all(&page, &[&question]);
        assert!(!page.contains("been taken"), "{page}");
    }
}

#[tokio::test]
async fn a_person_has_a_copy_removed_after_a_question() {
    let app = App::with_routes();
    app.start();
    let id = app.partly_deliver().await;
    let copy = app.store.copies(&id).unwrap()[0].id.clone();
    let page = app.get(&format!("/documents/{id}")).await.body;
    let uri = format!("/documents/{id}/copies/{copy}/remove");
    contains_all(
        &page,
        &[
            &format!("action=\"{uri}\""),
            "Remove scan &#60;1&#62;.pdf from Archive &#60;1&#62;? It may already have been taken.",
        ],
    );
    let address = app.leads(&uri, &[]).await;
    assert_eq!(
        address,
        format!("/documents/{id}"),
        "without the confirmation"
    );
    assert!(app.path("one").join(NAME).exists());

    // Not there: nothing is concluded, and the page says so.
    fs::rename(app.path("one"), app.path("away")).unwrap();
    let address = app.leads(&uri, &[("confirm", "yes")]).await;
    contains_all(
        &app.get(&address).await.body,
        &["Pointsman could not check or remove the copy"],
    );
    fs::rename(app.path("away"), app.path("one")).unwrap();

    fs::write(app.path("one").join(NAME), "changed").unwrap();
    let address = app.leads(&uri, &[("confirm", "yes")]).await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &["now has other content; Pointsman left it in place."],
    );
    assert!(!page.contains("Remove this copy…"), "{page}");
    assert!(app.path("one").join(NAME).exists());
}

#[tokio::test]
async fn a_routing_that_takes_long_shows_that_it_runs() {
    let app = App::answering_within(Duration::from_millis(50)).and_routes();
    let ids = [app.file("a.pdf"), app.file("b.pdf")];
    let uri = format!("/documents/{}/route", ids[0]);
    let address = app.leads(&uri, &[("entry", "both")]).await;
    let ticket = app.desk.ticket(&ids[0]).unwrap();
    let poll = format!("/routings/{}", ticket.routing_id);
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "a.pdf waits for its turn to be routed to Both",
            "Still routing.",
            &format!("hx-get=\"{poll}\" hx-trigger=\"every 2s\""),
            "<noscript><meta http-equiv=\"refresh\" content=\"5\"></noscript>",
        ],
    );
    assert_eq!(page.matches(" disabled").count(), 3, "entries and Skip");
    // A second tap waits for the same routing.
    let again = app.leads(&uri, &[("entry", "three")]).await;
    assert_eq!(again, address);

    let asks = async || {
        let request = Request::get(&poll).header("HX-Request", "true");
        app.send(request.body(Body::empty()).unwrap()).await
    };
    let fragment = asks().await;
    contains_all(&fragment.body, &["id=\"banner\"", &poll]);
    assert!(!fragment.body.contains("<html"));
    // Triage goes on with the other document, then with nothing.
    contains_all(&app.get("/queues/inbox").await.body, &["b.pdf</h1>"]);
    app.leads(
        &format!("/documents/{}/route", ids[1]),
        &[("entry", "both")],
    )
    .await;
    contains_all(
        &app.get("/queues/inbox").await.body,
        &["waits for its turn"],
    );
    contains_all(
        &app.get("/queues/inbox/documents").await.body,
        &["Being routed"],
    );

    app.start();
    let mut answer = asks().await;
    while !answer.headers.contains_key("hx-redirect") {
        tokio::time::sleep(Duration::from_millis(10)).await;
        answer = asks().await;
    }
    let address = answer.headers["hx-redirect"].to_str().unwrap();
    let page = app.get(address).await.body;
    contains_all(&page, &["a.pdf sent to Both"]);
}

#[tokio::test]
async fn a_late_second_tap_shows_how_the_first_ended() {
    let app = App::with_routes();
    app.start();
    let id = app.file(NAME);
    fs::remove_dir(app.path("two")).unwrap();
    let uri = format!("/documents/{id}/route");
    let tap = [("entry", "both"), ("last_routing", "")];
    let first = app.leads(&uri, &tap).await;
    fs::create_dir(app.path("two")).unwrap();
    assert_eq!(app.leads(&uri, &tap).await, first);
    assert_eq!(routings(&app.store).len(), 1);
    assert!(!app.path("one").join(NAME).exists());
}

#[tokio::test]
async fn what_cannot_be_chosen_is_said() {
    let app = App::with_routes();
    app.start();
    let id = app.file(NAME);
    contains_all(
        &app.choose(&id, &[("entry", "unknown")]).await,
        &["This entry is no longer in the configuration."],
    );
    let uri = format!("/documents/{id}?notice=%3Cb%3E&routing=unknown&copy=x&entry=y");
    assert_eq!(app.get(&uri).await.status, StatusCode::OK);
    let answer = app.form("/documents/unknown/route", &[("entry", "both")]);
    assert_eq!(answer.await.status, StatusCode::NOT_FOUND);

    // With an invalid revision the page has no entries, and an older page gets a reason.
    raw(app.folder.path())
        .execute(
            "INSERT INTO config_revisions SELECT 'x', 2, 1, 'schema = 99', 'cli', 'system',
                 'cli', created_at FROM config_revisions",
            [],
        )
        .unwrap();
    contains_all(
        &app.choose(&id, &[("entry", "both")]).await,
        &["The active configuration has errors, so Pointsman routes nothing"],
    );
    assert_eq!(app.states(), ["queued"]);
    let health: serde_json::Value = serde_json::from_str(&app.get("/health").await.body).unwrap();
    assert_eq!(health["config"], "invalid");
    assert_eq!(health["intake"], "paused_config");
    assert_eq!(health["status"], "degraded");
}

#[tokio::test]
async fn without_an_executor_every_page_and_health_say_so() {
    let app = App::with_routes();
    app.executor.borrow_mut().take();
    let answer = app.get("/health").await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    contains_all(&answer.body, &["\"degraded\"", "\"executor\":\"stalled\""]);
    contains_all(
        &app.get("/config").await.body,
        &["Pointsman no longer routes documents"],
    );
}

#[tokio::test]
async fn a_revision_names_the_destination_still_in_use() {
    let app = App::with_routes();
    app.start();
    app.partly_deliver().await;
    let without = "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";
    let page = app.check(without.as_bytes()).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &["The destination one cannot be removed or renamed: 1 document still needs it"],
    );
}

#[tokio::test]
async fn a_revision_names_the_destination_still_in_use_in_french_too() {
    let app = App::with_routes();
    let id = app.file(NAME);
    let active = app.store.active().unwrap().unwrap();
    let entry = &active.config.as_ref().unwrap().entries[1];
    app.store.reserve_routing(&id, entry).unwrap();
    let without = b"schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";
    let request = upload().header(ACCEPT_LANGUAGE, "fr");
    let page = app.send(request.body(upload_body(without)).unwrap()).await;
    contains_all(
        &page.body.replace("&#39;", "'"),
        &[
            "L'entrée three ne peut pas être supprimée",
            "La destination three ne peut pas être supprimée",
        ],
    );
}
