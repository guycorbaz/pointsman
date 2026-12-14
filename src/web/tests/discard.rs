//! The discard of a document and its return, as a person goes through them.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::store::tests::add_file;

const NAME: &str = "scan <1>.pdf";
const CONFIRMED: [(&str, &str); 1] = [("confirm", "yes")];

impl App {
    /// Confirms the discard of a document without copies, and returns the address it leads to.
    async fn discard(&self, id: &str) -> String {
        self.leads(&format!("/documents/{id}/discard"), &CONFIRMED)
            .await
    }

    /// The address of the page of the only open discard of a document.
    async fn discard_of(&self, id: &str) -> String {
        let address = self.leads_to(&format!("/documents/{id}")).await;
        assert!(address.starts_with("/discards/"), "{address}");
        address
    }
}

#[tokio::test]
async fn a_person_discards_a_document_and_returns_it_from_the_history() {
    let app = App::with_queue();
    let ids = [
        app.add("a.pdf", b"x"),
        app.add(NAME, b"y"),
        app.add("c.pdf", b"z"),
    ];
    let document = format!("/documents/{}", ids[1]);
    let ask = format!("{document}/discard");
    let page = app.get(&document).await.body;
    contains_all(&page, &[&format!("href=\"{ask}\">Discard…</a>")]);

    let page = app.get(&ask).await.body;
    contains_all(
        &page,
        &[
            "<h1>Discard a document</h1>",
            "scan &#60;1&#62;.pdf",
            "The document leaves its queue. Nothing is sent.",
            "can come back from the history",
            "Pointsman keeps its original.",
            &format!("method=\"post\" action=\"{ask}\""),
            &format!("href=\"{document}\">Change nothing"),
            "Discard this document</button>",
        ],
    );
    for text in ["copies already", "consumer", "receiving application"] {
        assert!(!page.contains(text), "{text}: {page}");
    }
    contains_all(
        &app.get_in(&ask, "fr").await.body,
        &["Rien n&#39;est envoyé.", "Pointsman conserve son original."],
    );
    // A look, or a form without the confirmation, changes nothing.
    assert_eq!(app.leads(&ask, &[]).await, ask);
    assert_eq!(app.states(), ["queued"; 3]);

    // It leads to the next document, which tells it.
    let next = app.discard(&ids[1]).await;
    assert!(next.starts_with(&format!("/documents/{}?discarded=", ids[2])));
    assert_eq!(app.states(), ["queued", "discarded", "queued"]);
    let discard = app.discard_of(&ids[1]).await;
    let link = format!("<a href=\"{discard}\">See the discard, or take it back</a>");
    let told = ["scan &#60;1&#62;.pdf discarded.", &link];
    contains_all(&app.get(&next).await.body, &told);
    assert_eq!(app.get(&document).await.status, StatusCode::SEE_OTHER);
    let list = app.get("/queues/inbox/documents").await.body;
    assert!(!list.contains("scan"), "{list}");
    let file = app.get(&format!("{document}/file")).await;
    assert_eq!((file.status, file.body.as_str()), (StatusCode::OK, "y"));

    let page = app.get(&discard).await.body;
    contains_all(
        &page,
        &[
            "<h1>scan &#60;1&#62;.pdf</h1>",
            "discarded on ",
            " by local.",
            "Original kept",
            &format!("href=\"{document}/file\""),
            &format!("action=\"{discard}/return\""),
            "Return to its queue</button>",
        ],
    );
    let page = app.get("/history").await.body;
    contains_all(
        &page,
        &[
            &format!("href=\"{discard}\" title=\"scan &#60;1&#62;.pdf\""),
            "Discarded",
            "Original kept",
            &format!("<a href=\"{discard}\">Return to its queue…</a>"),
        ],
    );
    contains_all(
        &app.get_in("/history", "fr").await.body,
        &["Écarté", "Original conservé", "Remettre dans sa file…"],
    );

    // Whatever an older page asks for leads to the discard.
    let outdated = format!("{discard}?notice=outdated");
    assert_eq!(app.discard(&ids[1]).await, outdated);
    assert_eq!(app.leads_to(&ask).await, outdated);
    let entry = [("entry", "a"), ("last_routing", "")];
    let route = format!("{document}/route");
    assert_eq!(app.leads(&route, &entry).await, outdated);
    contains_all(
        &app.get(&outdated).await.body,
        &["Nothing was changed: the document was discarded or returned meanwhile."],
    );

    let back = format!("{discard}/return");
    let address = app.leads(&back, &[]).await;
    assert_eq!(address, format!("{document}?notice=returned"));
    contains_all(
        &app.get(&address).await.body,
        &[
            "The document is back in its queue.",
            "Skip to next document",
        ],
    );
    assert_eq!(app.states(), ["queued"; 3]);
    assert_eq!(app.leads(&back, &[]).await, outdated);
    let page = app.get(&discard).await.body;
    contains_all(
        &page,
        &[
            "Returned to its queue on ",
            &format!("href=\"{document}\">Open the document"),
        ],
    );
    assert!(!page.contains("<form"), "{page}");
    let page = app.get("/history").await.body;
    contains_all(&page, &["returned on "]);
    assert!(!page.contains("Return to its queue…"), "{page}");

    for unknown in ["/discards/x", "/documents/x/discard"] {
        let answer = app.get(unknown).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{unknown}");
    }
    let unknown = app.form("/discards/x/return", &[]).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    // From another site, it is refused like every change.
    let request = Request::post(&ask)
        .header("sec-fetch-site", "cross-site")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("confirm=yes"))
        .unwrap();
    assert_eq!(app.send(request).await.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_last_document_leaves_an_empty_queue_that_tells_it() {
    let app = App::with_queue();
    let id = app.add(NAME, b"x");
    let address = app.discard(&id).await;
    let start = "/queues/inbox?discarded=";
    assert!(address.starts_with(start), "{address}");
    let page = app.get(&address).await.body;
    contains_all(&page, &["scan &#60;1&#62;.pdf discarded."]);
    // The page that looks for new documents keeps the notice.
    assert!(page.matches(&address).count() >= 1, "{page}");
    // An unknown one tells nothing.
    let page = app.get(&format!("{start}x")).await.body;
    assert!(!page.contains("discarded."), "{page}");
}

#[tokio::test]
async fn a_discard_asks_what_happens_to_each_copy() {
    let app = App::with_routes();
    app.start();
    let id = app.partly_deliver().await;
    let ask = format!("/documents/{id}/discard");
    let one = app.choice(&id, "one");
    let page = app.get(&ask).await.body;
    contains_all(
        &page,
        &[
            "This is what happens to each copy already delivered:",
            "Archive &#60;1&#62;: the copy scan &#60;1&#62;.pdf is in the folder.",
            &format!("name=\"{one}\" value=\"leave\" checked"),
            "The owner of each receiving application corrects its records",
        ],
    );
    let page = app.form(&ask, &CONFIRMED).await.body;
    contains_all(
        &page,
        &["Nothing was changed. A copy or a setting", "<fieldset>"],
    );

    // The destination is away.
    fs::rename(app.path("one"), app.path("away")).unwrap();
    let remove = [("confirm", "yes"), (one.as_str(), "remove")];
    for page in [app.get(&ask).await.body, app.form(&ask, &remove).await.body] {
        contains_all(
            &page,
            &[
                "Not discarded. Pointsman must reach every destination",
                "Archive &#60;1&#62;: folder missing",
                "role=\"alert\"",
            ],
        );
        assert!(!page.contains("<form"), "{page}");
    }
    fs::rename(app.path("away"), app.path("one")).unwrap();

    // Nor may Pointsman write there.
    let mode = |mode| {
        let mode = fs::Permissions::from_mode(mode);
        fs::set_permissions(app.path("one"), mode).unwrap();
    };
    mode(0o555);
    let page = app.form(&ask, &remove).await.body;
    mode(0o755);
    contains_all(
        &page,
        &[
            "Not discarded.",
            "The document stays in its queue.",
            "Archive &#60;1&#62;: not writable",
        ],
    );
    assert_eq!(app.states(), ["queued"]);

    let leave = [("confirm", "yes"), (one.as_str(), "leave")];
    app.leads(&ask, &leave).await;
    assert!(app.path("one").join(NAME).exists());
    let page = app.get(&app.discard_of(&id).await).await.body;
    contains_all(
        &page,
        &[
            "Archive &#60;1&#62;: copy scan &#60;1&#62;.pdf left in place",
            "Incidents <span class=\"badge\">1</span>",
            "lists those that nobody has settled yet",
        ],
    );
}

#[tokio::test]
async fn the_confirmation_names_a_destination_that_may_have_its_copy() {
    let app = App::with_routes();
    app.start();
    let id = app.partly_deliver().await;
    let ask = format!("/documents/{id}/discard");
    let text = "two: Pointsman does not know whether the copy arrived.";
    assert!(!app.get(&ask).await.body.contains(text));
    raw(app.folder.path())
        .execute(
            "UPDATE steps SET state = 'uncertain' WHERE destination_id = 'two'",
            [],
        )
        .unwrap();
    let page = app.get(&ask).await.body;
    contains_all(&page, &[text, "Discard this document</button>"]);
    contains_all(
        &app.get_in(&ask, "fr").await.body,
        &["two : Pointsman ne sait pas si la copie est arrivée."],
    );
}

#[tokio::test]
async fn a_document_with_the_content_of_a_discarded_one_says_so() {
    let app = App::with_routes();
    let first = add_file(&app.store, NAME, b"content");
    app.discard(&first).await;
    let discard = app.discard_of(&first).await;
    let held = add_file(&app.store, "other.pdf", b"content");
    let uri = format!("/documents/{held}");
    contains_all(
        &app.get(&uri).await.body,
        &[
            "Held: same content discarded before",
            "The same content was discarded on ",
            " by local (file scan &#60;1&#62;.pdf).",
            &format!("<a href=\"{discard}\">See the discard</a>"),
        ],
    );
    contains_all(
        &app.get(&format!("{uri}?entry=both")).await.body,
        &["although the same content was discarded?"],
    );
    contains_all(
        &app.get_in(&uri, "fr").await.body,
        &[
            "Retenu : même contenu déjà écarté",
            "Le même contenu a été écarté le ",
        ],
    );
    // Discarded and returned, it says the same.
    app.discard(&held).await;
    let other = app.discard_of(&held).await;
    app.leads(&format!("{other}/return"), &[]).await;
    contains_all(
        &app.get(&uri).await.body,
        &["Held: same content discarded before"],
    );
}

#[tokio::test]
async fn a_discard_works_without_a_usable_configuration_and_a_return_waits_for_it() {
    let app = App::with_queue();
    let id = app.add(NAME, b"x");
    raw(app.folder.path())
        .execute(
            "UPDATE config_revisions SET toml = 'schema = 1
wrong = 1'",
            [],
        )
        .unwrap();
    let store = Arc::new(Store::open(app.folder.path()).unwrap());
    let executor = Executor::answering_within(store.clone(), Duration::from_secs(30));
    let app = App {
        desk: executor.0.desk(),
        executor: RefCell::new(Some(executor)),
        store,
        ..app
    };
    let address = app.discard(&id).await;
    assert_eq!(address, app.discard_of(&id).await);
    assert_eq!(app.get(&address).await.status, StatusCode::OK);
    let page = app.form(&format!("{address}/return"), &[]).await.body;
    contains_all(
        &page,
        &["Not returned. The active configuration has errors"],
    );
    assert_eq!(app.states(), ["discarded"]);
}

#[tokio::test]
async fn a_document_without_a_queue_to_return_to_stays_discarded() {
    let app = App::with_queue();
    let id = app.add(NAME, b"x");
    app.discard(&id).await;
    let discard = app.discard_of(&id).await;
    app.activate(MINIMAL);
    let page = app.form(&format!("{discard}/return"), &[]).await;
    contains_all(
        &page.body,
        &[
            "Not returned. The queue that the document left",
            "It stays discarded.",
        ],
    );
    assert_eq!(app.states(), ["discarded"]);
}

/// Every text of a discard, in both languages. `send` checks that none is missing.
#[test]
fn the_texts_of_a_discard_lack_nothing() {
    let args = [
        ("destination", "Ledger"),
        ("file", "a.pdf"),
        ("time", "T"),
        ("date", "D"),
        ("days", "90"),
        ("entry", "E"),
        ("actor", "A"),
    ];
    for (language, source) in [
        (
            Language::English,
            include_str!("../../../locales/en/discard.ftl"),
        ),
        (
            Language::French,
            include_str!("../../../locales/fr/discard.ftl"),
        ),
    ] {
        let keys = source.lines().filter_map(|line| line.split_once(" ="));
        let keys: Vec<_> = keys
            .map(|(key, _)| key)
            .filter(|key| !key.starts_with([' ', '#']))
            .collect();
        assert!(keys.len() > 30);
        for key in keys {
            let args = args.map(|(name, value)| (name, value.to_owned()));
            let text = language.text_with(key, args);
            for bad in ["Unknown localization", "{$"] {
                assert!(!text.contains(bad), "{key}: {text}");
            }
        }
    }
}
