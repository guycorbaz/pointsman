//! The page of the incidents of every kind, and its count.

use std::fs;

use super::*;
use crate::store::tests::add_file;

const NAME: &str = "scan <1>.pdf";

const ROUTES: &str = r#"
schema = 1
[[destination]]
id = "one"
label = "Archive <1>"
path = "$/one"
[[destination]]
id = "taker"
path = "$/taker"
consumer = "takes"
expect_taken_within = 60
marker = ".mounted"
marker_in_parent = true
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "all"
queue = "inbox"
label = "All"
description = "Both"
route = [{ copy = "one" }, { copy = "taker" }, { release = true }]
"#;

impl App {
    fn expecting() -> Self {
        let app = Self::empty();
        for folder in ["one", "taker"] {
            fs::create_dir(app.path(folder)).unwrap();
        }
        fs::write(app.path(".mounted"), b"").unwrap();
        let root = app.shares.path().to_str().unwrap();
        app.activate(&ROUTES.replace('$', root));
        app.start();
        app
    }

    /// Opens an incident as the watch does, and returns its id.
    fn report(&self, kind: &str, document: &str, copy: Option<&str>) -> String {
        let id = format!("{kind}-{document}");
        let destination = copy.map(|_| "taker");
        raw(self.folder.path())
            .execute(
                "INSERT INTO incidents
                     (id, kind, document_id, routing_id, copy_id, destination_id, opened_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, '2026-12-14T08:00:00.000Z')",
                rusqlite::params![
                    id,
                    kind,
                    document,
                    self.last(document).id,
                    copy,
                    destination
                ],
            )
            .unwrap();
        id
    }
}

/// The rows of the list, without its head.
fn rows(page: &str) -> Vec<&str> {
    page.split("<tr>").skip(2).collect()
}

#[tokio::test]
async fn each_kind_of_incident_says_what_to_do_next() {
    let app = App::expecting();
    let sent = add_file(&app.store, NAME, b"sent");
    app.choose(&sent, &[("entry", "all")]).await;
    let copies = app.store.copies(&sent).unwrap();
    let copy = copies.iter().find(|copy| copy.destination_id == "taker");
    let late = app.report("copy_not_taken", &sent, Some(&copy.unwrap().id));
    app.report("routing_overdue", &sent, None);

    let refused = add_file(&app.store, "refused.pdf", b"refused");
    fs::rename(app.path("one"), app.path("away")).unwrap();
    app.choose(&refused, &[("entry", "all")]).await;
    // The cause is the one of the last routing.
    fs::rename(app.path("away"), app.path("one")).unwrap();
    fs::rename(app.path("taker"), app.path("away")).unwrap();
    app.choose(&refused, &[("entry", "all")]).await;
    fs::rename(app.path("away"), app.path("taker")).unwrap();
    record(&app, SnapshotOutcome::Failed(SnapshotFailure::Other), 1);

    let page = app.get("/incidents").await.body;
    contains_all(&page, &["Incidents <span class=\"badge\">4</span>"]);
    let find = |text: &str| {
        let rows = rows(&page);
        let found = rows.iter().find(|row| row.contains(text));
        found.unwrap_or_else(|| panic!("{page}")).to_string()
    };
    let row = find("Copy not taken");
    contains_all(
        &row,
        &[
            "the copy scan &#60;1&#62;.pdf is still in the folder.",
            "<td>taker<",
            "Check that the receiving application works.",
            "It stays there…",
            "value=\"kept_there\"",
        ],
    );
    assert!(!row.contains("removed_there"), "{row}");
    let row = find("Not routed");
    contains_all(
        &row,
        &[
            "Last routing refused on ",
            "(taker): folder missing.",
            &format!("href=\"/documents/{refused}\""),
            "choose the entry again.",
        ],
    );
    assert!(!row.contains("Archive") && !row.contains("<form"), "{row}");
    let row = find("Routing takes too long");
    contains_all(&row, &["Check that the destinations of this routing"]);
    assert!(!row.contains("<form"), "{row}");
    let row = find("Snapshot failed");
    contains_all(
        &row,
        &[
            "<td>–</td>",
            "See the notice about the snapshot on this page.",
        ],
    );
    assert!(!row.contains("href") && !row.contains("<form"), "{row}");
    contains_all(&page, &["The snapshot failed (internal error)."]);
    contains_all(
        &app.get_in("/incidents", "fr").await.body,
        &[
            "Copie non prise",
            "est toujours dans le dossier",
            "Document non envoyé",
            "Envoi trop long",
            "Instantané échoué",
        ],
    );

    // Only what the question offers is accepted.
    let settle = format!("/incidents/{late}/settle");
    let removed = [("answer", "removed_there")];
    assert_eq!(app.leads(&settle, &removed).await, "/incidents");
    let address = app.leads(&settle, &[("answer", "kept_there")]).await;
    let page = app.get(&address).await.body;
    contains_all(&page, &["The incident is settled."]);
    assert!(!page.contains("Copy not taken"), "{page}");

    // Routed at last, and a good snapshot.
    app.choose(&refused, &[("entry", "all")]).await;
    record(&app, WRITTEN, 0);
    let page = app.get("/incidents").await.body;
    let [row] = rows(&page)[..] else {
        panic!("{page}");
    };
    contains_all(row, &["Routing takes too long"]);
}

#[tokio::test]
async fn an_incident_without_document_counts_on_every_page() {
    let app = App::with_queue();
    record(&app, SnapshotOutcome::Failed(SnapshotFailure::LowSpace), 1);
    for uri in ["/queues/inbox", "/config", "/history"] {
        let badge = "Incidents <span class=\"badge\">1</span>";
        contains_all(&app.get(uri).await.body, &[badge]);
    }
    let id = app.store.open_incidents().unwrap()[0].id.clone();
    let settle = format!("/incidents/{id}/settle");
    let answer = app.form(&settle, &[("answer", "kept_there")]).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert_eq!(app.store.open_incidents().unwrap().len(), 1);
}
