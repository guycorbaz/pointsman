//! What the pages tell of the originals, and of the periods that delete them.

use std::fs;

use jiff::SignedDuration;

use super::configurator::Pairs;
use super::*;
use crate::store::tests::add_file;
use crate::store::{PurgeEnd, Purged, Rule};

const NAME: &str = "scan <1>.pdf";
const CONFIRMED: [(&str, &str); 1] = [("confirm", "yes")];

const ROUTES: &str = r#"
schema = 1
[[destination]]
id = "one"
path = "$/one"
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "all"
queue = "inbox"
label = "All"
description = "One"
route = [{ copy = "one" }, { release = true }]
"#;

/// The settings of a purge with other periods than the defaults.
const SETTINGS: Pairs = &[
    ("store.min_free_mb", "2048"),
    ("snapshot.enabled", "true"),
    ("snapshot.at", "03:15"),
    ("store.purge", "true"),
    ("store.retention_days", "30"),
    ("store.fingerprint_days", "40"),
    ("journal.retention_days", "50"),
];

/// A document that was routed, and one that was discarded, with the pages about them.
struct Past {
    app: App,
    routed: String,
    discarded: String,
    routing: String,
    discard: String,
}

impl Past {
    async fn new() -> Self {
        let app = App::empty();
        fs::create_dir(app.path("one")).unwrap();
        app.activate(&ROUTES.replace('$', app.shares.path().to_str().unwrap()));
        app.start();
        let routed = add_file(&app.store, NAME, b"routed");
        app.choose(&routed, &[("entry", "all")]).await;
        let discarded = add_file(&app.store, "notes.txt", b"discarded");
        app.leads(&format!("/documents/{discarded}/discard"), &CONFIRMED)
            .await;
        let discard = app.leads_to(&format!("/documents/{discarded}")).await;
        let routing = format!("/routings/{}", app.last(&routed).id);
        Self {
            app,
            routed,
            discarded,
            routing,
            discard,
        }
    }

    fn turn_on(&self) {
        let routes = ROUTES.replace('$', self.app.shares.path().to_str().unwrap());
        let text = routes.replace("schema = 1", "schema = 1\nstore.purge = true");
        let person = PersonActor::local().into();
        self.app
            .store
            .activate_confirmed(&text, Source::Import, None, &person)
            .unwrap();
    }

    /// The purges of a night after this many days, as the jobs run them.
    fn purge(&self, days: i64) {
        let store = &self.app.store;
        let revision = store.active().unwrap().unwrap();
        let rule = Rule {
            revision: revision.number,
            retention: revision.retention().unwrap(),
            now: Timestamp::now() + SignedDuration::from_hours(24 * days),
            is_checked: true,
        };
        for id in store.due_originals(&rule).unwrap() {
            assert!(store.expire_original(&id, &rule).unwrap());
            fs::remove_file(store.documents_folder().join(&id)).unwrap();
        }
        while store.purge_fingerprints(&rule).unwrap() > 0 {}
        for id in store.old_documents(&rule).unwrap() {
            store.forget_document(&id, &rule).unwrap();
        }
        while store.purge_events(&rule).unwrap() > 0 {}
    }

    fn files(&self) -> [String; 2] {
        [&self.routed, &self.discarded].map(|id| format!("/documents/{id}/file"))
    }
}

#[tokio::test]
async fn a_kept_original_opens_from_the_history_and_from_its_pages() {
    let past = Past::new().await;
    let files = past.files();
    let links = [
        format!("<a href=\"{}\">Open</a>", files[0]),
        format!("<a href=\"{}\">Download</a>", files[1]),
    ];
    // Without an end while the purges are off.
    let history = past.app.get("/history").await.body;
    contains_all(&history, &["Original kept", &links[0], &links[1]]);
    assert!(!history.contains("kept until"), "{history}");

    past.turn_on();
    let until = words::date(
        crate::i18n::Language::English,
        Timestamp::now() + SignedDuration::from_hours(24 * 90),
    );
    let until = format!("Original kept until {until}");
    let history = past.app.get("/history").await.body;
    contains_all(
        &history,
        &[&until, &links[0], &links[1], "Undo", "Return to its queue"],
    );
    contains_all(
        &past.app.get_in("/history", "fr").await.body,
        &["Original conservé jusqu", ">Ouvrir</a>", ">Télécharger</a>"],
    );
    for (page, link) in [(&past.routing, &links[0]), (&past.discard, &links[1])] {
        contains_all(&past.app.get(page).await.body, &[&until, link]);
    }

    for (file, content, kind, disposition) in [
        (&files[0], "routed", "application/pdf", "inline"),
        (
            &files[1],
            "discarded",
            "application/octet-stream",
            "attachment",
        ),
    ] {
        let answer = past.app.get(file).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.body, content);
        assert_eq!(answer.headers[CONTENT_TYPE], kind);
        let sent = answer.headers[CONTENT_DISPOSITION].to_str().unwrap();
        assert!(sent.starts_with(disposition), "{sent}");
        assert_eq!(answer.headers[X_CONTENT_TYPE_OPTIONS], "nosniff");
    }
}

#[tokio::test]
async fn an_expired_original_is_offered_nowhere() {
    let past = Past::new().await;
    past.turn_on();
    past.purge(91);
    let app = &past.app;
    for page in ["/history", &past.routing, &past.discard] {
        let body = app.get(page).await.body;
        contains_all(&body, &["Original expired"]);
        for offer in ["/file\"", "/undo", "Return to its queue", "kept until"] {
            assert!(!body.contains(offer), "{offer}: {body}");
        }
        contains_all(&app.get_in(page, "fr").await.body, &["Original expiré"]);
    }
    contains_all(
        &app.get("/history").await.body,
        &["scan &#60;1&#62;.pdf", "notes.txt", "Discarded"],
    );

    // Every old address says it plainly, and changes nothing.
    for file in past.files() {
        let page = app.get(&file).await;
        assert_eq!(page.status, StatusCode::GONE);
        contains_all(&page.body, &["The original of this document has expired"]);
        contains_all(
            &app.get_in(&file, "fr").await.body,
            &["<html lang=\"fr\">", "a expiré"],
        );
    }
    let undo = format!("{}/undo", past.routing);
    let refusal = "Nothing was changed: the original has expired";
    for address in [
        app.leads_to(&undo).await,
        app.leads(&undo, &CONFIRMED).await,
        app.leads(&format!("{}/return", past.discard), &[]).await,
    ] {
        contains_all(&app.get(&address).await.body, &[refusal]);
    }
    assert_eq!(app.states(), ["expired"; 2]);
    let document = format!("/documents/{}", past.routed);
    for address in [document.clone(), format!("{document}/discard")] {
        let answer = app.get(&address).await;
        assert!(answer.status.is_redirection(), "{address}");
    }
    let entry = [("entry", "all"), ("last_routing", "")];
    app.leads(&format!("{document}/route"), &entry).await;
    assert_eq!(app.states(), ["expired"; 2]);
}

#[tokio::test]
async fn every_page_opens_after_the_journal_was_purged() {
    let past = Past::new().await;
    past.turn_on();
    let app = &past.app;
    let again = add_file(&app.store, "again.pdf", b"routed");
    past.purge(400);
    assert_eq!(app.states(), ["held"]);
    for page in [
        "/",
        "/history",
        "/incidents",
        "/config",
        "/health",
        "/queues/inbox",
        "/queues/inbox/documents",
        &format!("/documents/{again}"),
        &format!("/documents/{again}/discard"),
        &format!("/documents/{again}/file"),
    ] {
        let status = app.get(page).await.status;
        let is_open = status.is_success() || status.is_redirection();
        assert!(is_open, "{page}: {status}");
    }
    let [routed, discarded] = past.files();
    for gone in [
        &routed,
        &discarded,
        &past.routing,
        &past.discard,
        &format!("{}/undo", past.routing),
        &format!("/documents/{}", past.routed),
        &format!(
            "/history?before={}",
            past.routing.trim_start_matches("/routings/")
        ),
    ] {
        let status = app.get(gone).await.status;
        assert!(!status.is_server_error(), "{gone}: {status}");
    }
    assert_eq!(app.get(&past.routing).await.status, StatusCode::NOT_FOUND);

    // Only the content tells what the document duplicates, and it still needs a person.
    let held = "A file with the same content was last routed or discarded on ";
    let page = format!("/documents/{again}");
    contains_all(
        &app.get(&page).await.body,
        &[held, "no longer in the history"],
    );
    contains_all(
        &app.get_in(&page, "fr").await.body,
        &["n&#39;est plus dans l&#39;historique"],
    );
    let told = app.choose(&again, &[("entry", "all")]).await;
    assert_eq!(app.states(), ["held"], "{told}");
    let confirmed = [
        ("entry", "all"),
        ("confirmed", "yes"),
        ("confirm_hold", "true"),
    ];
    app.choose(&again, &confirmed).await;
    assert_eq!(app.states(), ["routed"]);
}

#[tokio::test]
async fn a_failed_purge_shows_among_the_incidents() {
    let past = Past::new().await;
    past.turn_on();
    let record = |end| {
        let purged = Purged {
            removed: Vec::new(),
            end,
        };
        past.app
            .store
            .record_purges(&purged, Timestamp::now())
            .unwrap();
    };
    record(PurgeEnd::Failed);
    contains_all(
        &past.app.get("/incidents").await.body,
        &[
            "Nightly deletions failed",
            "The log of the container tells more",
        ],
    );
    contains_all(
        &past.app.get_in("/incidents", "fr").await.body,
        &["Suppressions de la nuit échouées"],
    );
    record(PurgeEnd::Done);
    let page = past.app.get("/incidents").await.body;
    assert!(!page.contains("Nightly deletions failed"), "{page}");
}

#[tokio::test]
async fn the_settings_ask_before_they_delete_earlier() {
    let past = Past::new().await;
    let app = &past.app;
    // Nothing is due yet, but the time of both documents is moved far back.
    raw(app.folder.path())
        .execute_batch(
            "UPDATE documents SET state_changed_at = '2020-01-01T00:00:00.000Z';
             UPDATE routings SET ended_at = '2020-01-01T00:00:00.000Z';
             UPDATE discards SET discarded_at = '2020-01-01T00:00:00.000Z';
             DELETE FROM journal_events WHERE document_id IS NOT NULL;",
        )
        .unwrap();
    let before = app.revisions();
    let page = app.save("/config/settings", SETTINGS).await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(
        &page.body,
        &[
            "Deletions to confirm",
            "turns on the nightly deletions",
            "kept for 30 days",
            "kept for 40 days",
            "kept for 50 days",
            "2 originals would be deleted the next night.",
            "Nothing is saved yet.",
            "action=\"/config/settings\"",
            "Save, and delete each night</button>",
        ],
    );
    assert_eq!(app.revisions(), before);
    for (name, value) in SETTINGS {
        assert_eq!(hidden(&page.body, name), *value);
    }
    let answer = hidden(&page.body, "confirm_purge");
    let base = hidden(&page.body, "base_revision");
    let mut confirmed = SETTINGS.to_vec();
    confirmed.extend([("confirm_purge", answer.as_str()), ("base_revision", &base)]);
    app.submit("/config/settings", &confirmed).await;
    assert_eq!(app.revisions(), before + 1);
    let retention = app.config().retention().unwrap();
    assert_eq!(
        (
            retention.originals,
            retention.fingerprints,
            retention.journal
        ),
        (30, 40, 50)
    );

    // The same file gives the same values, in both forms.
    let page = app.get("/config/settings").await.body;
    for (name, value) in &SETTINGS[4..] {
        contains_all(&page, &[&format!("name=\"{name}\" value=\"{value}\"")]);
    }
    contains_all(
        &app.get("/config/export").await.body,
        &[
            "purge = true\nretention_days = 30\nfingerprint_days = 40\n",
            "[journal]\nretention_days = 50\n",
        ],
    );

    // Each period asks when it gets shorter, and nothing asks otherwise.
    for (index, shorter) in [(4, "20"), (5, "35"), (6, "45")] {
        let mut fields = SETTINGS.to_vec();
        fields[index].1 = shorter;
        let page = app.save("/config/settings", &fields).await.body;
        contains_all(&page, &["shortens how long things are kept"]);
        assert_eq!(app.revisions(), before + 1);
    }
    let mut longer = SETTINGS.to_vec();
    longer[6].1 = "60";
    app.save("/config/settings", &longer).await;
    assert_eq!(app.revisions(), before + 2);
    longer.remove(3);
    app.save("/config/settings", &longer).await;
    assert_eq!(app.revisions(), before + 3);
    assert_eq!(app.config().retention(), None);
}

#[tokio::test]
async fn an_import_asks_before_it_deletes_earlier() {
    let app = App::configured();
    let text = "schema = 1\nstore.purge = true\n";
    for (language, texts) in [
        (
            "en",
            ["Deletions to confirm", "No original would be deleted"],
        ),
        ("fr", ["Suppressions à confirmer", "Aucun original"]),
    ] {
        let request = upload().header(ACCEPT_LANGUAGE, language);
        let page = app.send(request.body(upload_body(text.as_bytes())).unwrap());
        contains_all(&page.await.body, &texts);
    }
    let page = app.check(text.as_bytes()).await.body;
    let (toml, base) = (hidden(&page, "toml"), hidden(&page, "base_revision"));
    assert_eq!(hidden(&page, "confirm_purge"), "yes");
    // Without the field of the page that told it, it is told again.
    let again = app.confirm(&toml, &base).await;
    contains_all(&again.body, &["Deletions to confirm"]);
    assert_eq!(app.revisions(), 1);
    let confirmed = [
        ("toml", toml.as_str()),
        ("base_revision", &base),
        ("confirm_purge", "yes"),
    ];
    app.submit("/config/import/confirm", &confirmed).await;
    assert_eq!(app.revisions(), 2);

    // Nothing to confirm any more.
    let page = app.check(text.as_bytes()).await.body;
    assert!(!page.contains("confirm_purge"), "{page}");
}

#[tokio::test]
async fn a_period_that_is_too_short_is_refused_at_its_field() {
    let app = App::configured();
    for (index, id) in [
        (4, "field-store-retention-days"),
        (5, "field-store-fingerprint-days"),
        (6, "field-journal-retention-days"),
    ] {
        let mut fields = SETTINGS.to_vec();
        fields[index].1 = "6";
        let page = app.save("/config/settings", &fields).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
        let refusal = "This period must be at least 7 days.";
        contains_all(configurator::field(&page.body, id), &[refusal]);
    }
    // Also while the purges are off.
    for fields in [SETTINGS, &SETTINGS[1..]] {
        let mut fields = fields.to_vec();
        let period = fields.iter_mut();
        for (name, value) in period {
            if *name == "store.fingerprint_days" {
                *value = "30";
            }
        }
        let page = app.save("/config/settings", &fields).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
        contains_all(
            configurator::field(&page.body, "field-store-fingerprint-days"),
            &["30 days is not longer than 30 days"],
        );
    }
    let page = app.check(b"schema = 1\nstore.fingerprint_days = 90").await;
    contains_all(&page.body, &["90 days is not longer than 90 days"]);
    assert!(!page.body.contains("confirm_purge"));
    let mut fields = SETTINGS.to_vec();
    fields[6].1 = "29";
    let page = app.save("/config/settings", &fields).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        configurator::field(&page.body, "field-journal-retention-days"),
        &["29 days is shorter than 30 days"],
    );
    assert_eq!(app.revisions(), 1);
}
