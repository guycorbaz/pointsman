//! The undo of a routing and the incidents, as a person goes through them.

use std::fs;

use super::*;
use crate::store::{RoutingState, tests::add_file};

const NAME: &str = "scan <1>.pdf";

/// `one` allows the removal and has a label, `two` asks, `taker` takes files.
const ROUTES: &str = r#"
schema = 1
[[destination]]
id = "one"
label = "Archive <1>"
path = "$/one"
allow_delete = true
[[destination]]
id = "two"
path = "$/two"
[[destination]]
id = "taker"
path = "$/taker"
consumer = "takes"
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "all"
queue = "inbox"
label = "All"
description = "All three"
route = [{ copy = "one" }, { copy = "two" }, { copy = "taker" }, { release = true }]
"#;

impl App {
    /// With a document that was sent everywhere, and whose copy in `taker` was taken.
    async fn with_routed() -> (Self, String, String) {
        let app = Self::empty();
        for folder in ["one", "two", "taker"] {
            fs::create_dir(app.path(folder)).unwrap();
        }
        let root = app.shares.path().to_str().unwrap();
        app.activate(&ROUTES.replace('$', root));
        app.start();
        let id = add_file(&app.store, NAME, b"content");
        app.choose(&id, &[("entry", "all")]).await;
        fs::remove_file(app.path("taker").join(NAME)).unwrap();
        let routing = app.last(&id).id;
        (app, id, routing)
    }

    /// The field of the choice for the copy at a destination.
    pub fn choice(&self, document: &str, destination: &str) -> String {
        format!("copy.{}", self.copy_id(document, destination))
    }

    pub(super) fn copy_id(&self, document: &str, destination: &str) -> String {
        let copies = self.store.copies(document).unwrap();
        let copy = copies
            .iter()
            .find(|copy| copy.destination_id == destination);
        copy.unwrap().id.clone()
    }

    /// The address that a page leads to.
    pub async fn leads_to(&self, uri: &str) -> String {
        let answer = self.get(uri).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{}", answer.body);
        answer.headers[LOCATION].to_str().unwrap().to_owned()
    }

    fn incident(&self, number: usize) -> String {
        self.store.open_incidents().unwrap()[number].id.clone()
    }
}

#[tokio::test]
async fn a_person_undoes_a_routing_from_the_history() {
    let (app, id, routing) = App::with_routed().await;
    let ask = format!("/routings/{routing}/undo");
    for (address, text) in [
        ("/history", "Undo</a>"),
        (&format!("/routings/{routing}"), "Undo this routing…"),
    ] {
        let page = app.get(address).await.body;
        contains_all(&page, &[&format!("href=\"{ask}\""), text]);
        assert!(!page.contains("class=\"badge\">2"), "{page}");
    }
    let two = app.choice(&id, "two");
    let page = app.get(&ask).await.body;
    contains_all(
        &page,
        &[
            "Archive &#60;1&#62;: the copy scan &#60;1&#62;.pdf will be removed.",
            "two: the copy scan &#60;1&#62;.pdf is in the folder. It may already have been used.",
            "taker: the copy scan &#60;1&#62;.pdf was taken.",
            &format!("name=\"{two}\" value=\"leave\" checked"),
            &format!("name=\"{two}\" value=\"remove\">"),
            "The owner of each receiving application corrects its records",
            &format!("method=\"post\" action=\"{ask}\""),
        ],
    );
    assert_eq!(page.matches("<fieldset>").count(), 1);

    // Without the confirmation, or without the choice, nothing happens.
    assert_eq!(app.leads(&ask, &[]).await, ask);
    let again = app.form(&ask, &[("confirm", "yes")]).await;
    contains_all(
        &again.body,
        &["Nothing was changed. A copy or a setting", "<fieldset>"],
    );
    assert_eq!(app.states(), ["routed"]);

    // Nor when the page did not say that the copy in `one` would be removed.
    let told = [("confirm", "yes"), (two.as_str(), "leave")];
    let again = app.form(&ask, &told).await;
    contains_all(&again.body, &["Nothing was changed. A copy or a setting"]);
    assert_eq!(app.states(), ["routed"]);

    let one = app.copy_id(&id, "one");
    contains_all(&page, &[&format!("name=\"announced\" value=\"{one}\"")]);
    assert_eq!(page.matches("name=\"announced\"").count(), 1);
    let answer = [told[0], told[1], ("announced", one.as_str())];
    let address = app.leads(&ask, &answer).await;
    assert_eq!(address, format!("/routings/{routing}"));
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Routing of scan &#60;1&#62;.pdf to All undone on ",
            " by local.",
            "Archive &#60;1&#62;: copy scan &#60;1&#62;.pdf removed",
            "two: copy scan &#60;1&#62;.pdf left in place",
            "taker: the copy scan &#60;1&#62;.pdf had been taken",
            "<details open>",
            &format!("href=\"/documents/{id}\">Open the document in its queue"),
            "Incidents <span class=\"badge\">2</span>",
        ],
    );
    assert!(!page.contains(&ask), "{page}");
    assert!(!app.path("one").join(NAME).exists());
    assert!(app.path("two").join(NAME).exists());

    // The other page shows the current state.
    let address = app.leads(&ask, &answer).await;
    let page = app.get(&address).await.body;
    contains_all(&page, &["this routing cannot be undone", "undone on "]);
    assert_eq!(app.leads_to(&ask).await, address);
    contains_all(
        &app.get("/history").await.body,
        &["↶</span> undone", "<h1>History</h1>"],
    );

    // The document says that it is back, and not that copies are missing.
    let page = app.get(&format!("/documents/{id}")).await.body;
    contains_all(
        &page,
        &[
            "Routing undone",
            "still count as delivered",
            "two: earlier copy left in place",
            "Remove this copy…",
            "href=\"/incidents\">See the open incidents",
            "Delivers only the missing copies (1)",
        ],
    );
    for text in ["Partly delivered", "Missing:"] {
        assert!(!page.contains(text), "{text}: {page}");
    }
    let list = app.get("/queues/inbox/documents").await.body;
    contains_all(&list, &["Routing undone"]);
    assert!(!list.contains("Partly delivered"));
}

#[tokio::test]
async fn incidents_count_on_every_page_until_they_are_settled() {
    let (app, id, routing) = App::with_routed().await;
    contains_all(&app.get("/incidents").await.body, &["No open incident."]);
    let two = app.choice(&id, "two");
    let one = app.copy_id(&id, "one");
    let answer = [
        ("confirm", "yes"),
        (two.as_str(), "leave"),
        ("announced", one.as_str()),
    ];
    let undo = format!("/routings/{routing}/undo");
    app.leads(&undo, &answer).await;

    let count = |page: &str, count: usize| {
        let badge = format!("Incidents <span class=\"badge\">{count}</span>");
        assert_eq!(page.contains(&badge), count > 0, "{page}");
    };
    let document = format!("/documents/{id}");
    // Nothing needs attention in the only queue, which opens by itself.
    assert_eq!(app.leads_to("/").await, "/queues/inbox");
    for address in ["/history", "/config", "/queues/inbox", &document] {
        let page = app.get(address).await;
        assert_eq!(page.status, StatusCode::OK, "{address}");
        count(&page.body, 2);
    }
    let page = app.get("/incidents").await.body;
    count(&page, 2);
    contains_all(
        &page,
        &[
            "Correction needed",
            &format!("href=\"{document}\" title=\"scan &#60;1&#62;.pdf\""),
            "The copy scan &#60;1&#62;.pdf was taken.",
            "The copy scan &#60;1&#62;.pdf was left in the folder; it may already have been used.",
            "The owner of the receiving application corrects its records",
            "Pointsman cannot check your answer.",
            "value=\"removed_there\"",
            "value=\"kept_there\"",
        ],
    );
    let french = app.get_in("/incidents", "fr").await.body;
    contains_all(
        &french,
        &[
            "Correction nécessaire",
            "a été prise",
            "Gardé là-bas",
            "Historique",
        ],
    );

    // The one of `taker`, whose copy came first: an unknown answer changes nothing.
    let first = app.incident(0);
    let settle = format!("/incidents/{first}/settle");
    assert_eq!(app.leads(&settle, &[("answer", "x")]).await, "/incidents");
    let removed = [("answer", "removed_there")];
    let address = app.leads(&settle, &removed).await;
    let page = app.get(&address).await.body;
    count(&page, 1);
    contains_all(&page, &["The incident is settled."]);
    let address = app.leads(&settle, &removed).await;
    contains_all(
        &app.get(&address).await.body,
        &["this incident was already closed"],
    );
    let unknown = app.form("/incidents/x/settle", &removed).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);

    // Delivered again where it was removed; the copy in `two` is counted, which closes
    // the other incident.
    let page = app.choose(&id, &[("entry", "all")]).await;
    contains_all(
        &page,
        &[
            "2 remaining copies delivered and verified.",
            "two: delivered earlier; not copied again",
        ],
    );
    count(&page, 0);
    assert!(app.path("taker").join(NAME).exists());
}

#[tokio::test]
async fn an_undo_that_is_refused_names_the_destination() {
    let (app, _, routing) = App::with_routed().await;
    fs::rename(app.path("one"), app.path("away")).unwrap();
    let undo = format!("/routings/{routing}/undo");
    for page in [
        app.get(&undo).await.body,
        app.form(&undo, &[("confirm", "yes")]).await.body,
    ] {
        contains_all(
            &page,
            &[
                "Not undone. Pointsman must reach every destination",
                "Archive &#60;1&#62;: folder missing",
                "role=\"alert\"",
            ],
        );
        assert!(!page.contains("<form"), "{page}");
    }
    contains_all(
        &app.get_in(&undo, "fr").await.body,
        &["Non annulé.", "dossier introuvable"],
    );
    assert_eq!(app.states(), ["routed"]);
    let unknown = app.get("/routings/x/undo").await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);

    // An undo from another site is refused like every change.
    let request = Request::post(&undo)
        .header("sec-fetch-site", "cross-site")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("confirm=yes"))
        .unwrap();
    assert_eq!(app.send(request).await.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_undo_that_did_not_end_is_started_again() {
    let (app, id, routing) = App::with_routed().await;
    let two = app.choice(&id, "two");
    let one = app.copy_id(&id, "one");
    let answer = [
        ("confirm", "yes"),
        (two.as_str(), "remove"),
        ("announced", one.as_str()),
    ];
    let undo = format!("/routings/{routing}/undo");
    raw(app.folder.path())
        .execute_batch(
            "CREATE TRIGGER crash BEFORE UPDATE ON routings
             BEGIN SELECT RAISE(ABORT, 'crash'); END;",
        )
        .unwrap();
    let address = app.leads(&undo, &answer).await;
    raw(app.folder.path())
        .execute_batch("DROP TRIGGER crash")
        .unwrap();
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "did not end because of an internal error",
            "The document is still routed, and its original is kept.",
            &format!("href=\"{undo}\">Start the undo again"),
            "two: copy removed by local",
            "Archive &#60;1&#62;: copy removed",
        ],
    );
    contains_all(
        &app.get("/history").await.body,
        &["done · undo not finished", "Start the undo again"],
    );
    contains_all(
        &app.get("/incidents").await.body,
        &[
            "Undo not finished",
            &format!("href=\"{undo}\">Start the undo again"),
        ],
    );
    let address = app.leads(&undo, &[("confirm", "yes")]).await;
    let page = app.get_in(&address, "fr").await.body;
    contains_all(
        &page,
        &[
            "annulé le ",
            "two : copie scan &#60;1&#62;.pdf supprimée",
            "taker : la copie scan &#60;1&#62;.pdf avait été prise",
        ],
    );
    assert_eq!(app.states(), ["queued"]);
}

/// Where files stay, nobody takes a copy; elsewhere it may have been taken.
#[test]
fn no_text_says_that_a_copy_was_taken_where_files_stay() {
    for (key, state) in [
        ("routing-copy-delivered", ""),
        ("routing-copy-left-kept", ""),
        ("routing-copy-remove-prompt", ""),
        ("routing-failed-copy-left-missing", ""),
        ("undo-copy-asks", ""),
        ("undo-copy-gone", ""),
        ("undo-outcome-gone", ""),
        ("incident-copy", "gone"),
        ("incident-copy", "left"),
    ] {
        for (language, taken) in [
            (Language::English, ["taken", "used"]),
            (Language::French, ["prise", "utilisée"]),
        ] {
            let text = |consumer: &str| {
                let args = [
                    ("consumer", consumer),
                    ("state", state),
                    ("destination", "Archive"),
                    ("file", "a.pdf"),
                ];
                language.text_with(key, args)
            };
            let says = |text: String| taken.iter().any(|word| text.contains(word));
            assert!(!says(text("keeps")), "{}", text("keeps"));
            assert!(says(text("unknown")), "{}", text("unknown"));
        }
    }
}

/// Every text that depends on what a destination does, in both languages. `send` checks
/// that none is missing.
#[test]
fn the_texts_of_an_undo_lack_nothing() {
    let args = |state: &str, consumer: &str| {
        [
            ("state", state.to_owned()),
            ("consumer", consumer.to_owned()),
            ("destination", "Ledger".to_owned()),
            ("file", "a.pdf".to_owned()),
            ("time", "T".to_owned()),
            ("entry", "E".to_owned()),
            ("actor", "A".to_owned()),
        ]
    };
    let source = include_str!("../../../locales/en/undo.ftl");
    let keys = source.lines().filter_map(|line| line.split_once(" ="));
    let keys: Vec<_> = keys
        .map(|(key, _)| key)
        .filter(|key| !key.starts_with([' ', '#']))
        .collect();
    assert!(keys.len() > 50);
    for language in [Language::English, Language::French] {
        for key in &keys {
            for consumer in ["takes", "keeps", "unknown"] {
                for state in ["present", "left", "gone", "changed"] {
                    let text = language.text_with(key, args(state, consumer));
                    for bad in ["Unknown localization", "{$"] {
                        assert!(!text.contains(bad), "{key}: {text}");
                    }
                }
            }
        }
    }
}

#[tokio::test]
async fn an_undone_document_says_so_until_something_is_delivered() {
    let (app, id, routing) = App::with_routed().await;
    let (one, two) = (app.copy_id(&id, "one"), app.choice(&id, "two"));
    let answer = [
        ("confirm", "yes"),
        (two.as_str(), "leave"),
        ("announced", one.as_str()),
    ];
    app.leads(&format!("/routings/{routing}/undo"), &answer)
        .await;
    // The only queue opens by itself while nothing needs attention there.
    assert_eq!(app.leads_to("/").await, "/queues/inbox");

    // The entry of the attempt has another label than the one that was undone.
    let root = app.shares.path().to_str().unwrap();
    app.activate(&ROUTES.replace('$', root).replace("\"All\"", "\"Later\""));
    fs::rename(app.path("one"), app.path("away")).unwrap();
    app.choose(&id, &[("entry", "all")]).await;
    assert_eq!(app.last(&id).state, RoutingState::Refused);
    let page = app.get(&format!("/documents/{id}")).await.body;
    contains_all(&page, &["The routing with All on ", "Last routing refused"]);
    let list = app.get("/queues/inbox/documents").await.body;
    contains_all(&list, &["Routing undone", "Last routing refused"]);
    assert_eq!(app.leads_to("/").await, "/queues/inbox");
    for page in [page, list] {
        assert!(!page.to_lowercase().contains("partly delivered"), "{page}");
        assert!(!page.contains("attention-dot"), "{page}");
    }
}

#[tokio::test]
async fn a_file_that_another_document_uses_is_said_to_stay() {
    let (app, id, routing) = App::with_routed().await;
    let other = add_file(&app.store, NAME, b"content");
    let confirmed = [("entry", "all"), ("confirm_hold", "true")];
    app.choose(&other, &confirmed).await;
    assert_eq!(app.last(&other).state, RoutingState::Done);
    let undo = format!("/routings/{routing}/undo");
    let page = app.get(&undo).await.body;
    let said = "the file scan &#60;1&#62;.pdf is also another copy, of this document or of another one. Pointsman will leave it.";
    assert_eq!(page.matches(said).count(), 3, "{page}");
    assert!(!page.contains("<fieldset>") && !page.contains("announced"));
    let french = app.get_in(&undo, "fr").await.body;
    contains_all(
        &french,
        &["est aussi une autre copie, de ce document ou d&#39;un autre"],
    );

    app.leads(&undo, &[("confirm", "yes")]).await;
    let copy = app.copy_id(&id, "two");
    let remove = format!("/documents/{id}/copies/{copy}/remove");
    let address = app.leads(&remove, &[("confirm", "yes")]).await;
    contains_all(
        &app.get(&address).await.body,
        &["Nothing was removed: the same file is also another copy"],
    );
    assert!(app.path("two").join(NAME).exists());
}
