//! An entry that asks for a folder: the list, the choice, and its words on every page.

use std::fs;

use super::*;
use crate::store::RoutingState;
use crate::store::tests::add_file;

/// The entry `project` asks for a folder in `one` and copies to `two` too.
const ROUTES: &str = r#"
schema = 1
[[destination]]
id = "one"
label = "Projects"
path = "$/one"
marker = ".mounted"
choose_folder = true
subfolder = "incoming"
exclude = ["old*"]
[[destination]]
id = "two"
path = "$/two"
on_name_taken = "refuse"
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "project"
queue = "inbox"
label = "To a project"
description = "Its new documents"
route = [{ copy = "one" }, { copy = "two" }, { release = true }]
"#;

const OTHER: &str = r#"
[[entry]]
id = "other"
queue = "inbox"
label = "Other"
description = "Two"
route = [{ copy = "two" }, { release = true }]
"#;

/// Names that a page and an address must treat with care.
const STRANGE: &str = "Élan & <b> \"50%\" #1 +?";

impl App {
    fn with_folders(entries: &str) -> Self {
        let app = Self::empty();
        for folder in [
            "one",
            "two",
            "one/alpha",
            "one/beta_two",
            "one/old",
            "one/.x",
        ] {
            fs::create_dir(app.path(folder)).unwrap();
        }
        fs::create_dir(app.path("one").join(STRANGE)).unwrap();
        fs::write(app.path("one/.mounted"), "").unwrap();
        app.activate_folders(entries, "incoming");
        app.start();
        app
    }

    fn activate_folders(&self, entries: &str, subfolder: &str) {
        let root = self.shares.path().to_str().unwrap();
        let text = ROUTES.replace('$', root) + entries;
        self.activate(&text.replace("incoming", subfolder));
    }

    /// Where htmx goes when it asks this for a part of the page, or nothing when it gets it.
    async fn part(&self, uri: &str) -> Option<String> {
        let request = Request::get(uri).header("hx-request", "true");
        let answer = self.send(request.body(Body::empty()).unwrap()).await;
        assert_eq!(answer.status, StatusCode::OK, "{uri}");
        let address = answer.headers.get("hx-redirect")?;
        assert!(answer.body.is_empty());
        Some(address.to_str().unwrap().to_owned())
    }

    fn a_document(&self, name: &str) -> String {
        add_file(&self.store, name, name.as_bytes())
    }

    fn place(&self) -> String {
        let active = self.store.active().unwrap().unwrap();
        active.config.as_ref().unwrap().destinations[0].place()
    }

    /// Chooses a folder as the page does, and returns where that leads.
    async fn choose_folder(&self, id: &str, folder: &str) -> String {
        let into = self.place();
        let folder = encode(folder);
        let fields = [("entry", "project"), ("folder", &folder), ("into", &into)];
        self.leads(&format!("/documents/{id}/route"), &fields).await
    }
}

/// The names on the buttons of the folders, in order.
fn offered(page: &str) -> Vec<&str> {
    let buttons = page.split("<button class=\"folder\"").skip(1);
    buttons
        .map(|button| {
            let (_, rest) = button.split_once('>').unwrap();
            rest.split(['<']).next().unwrap().trim()
        })
        .collect()
}

#[tokio::test]
async fn the_folders_show_once_the_entry_is_asked_and_are_read_each_time() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    let uri = format!("/documents/{id}");
    let closed = app.get(&uri).await.body;
    let choose = format!("href=\"{uri}?choose=project#choose-project\"");
    contains_all(
        &closed,
        &[
            "To a project",
            "choose a folder",
            &choose,
            "aria-expanded=\"false\"",
        ],
    );
    assert!(offered(&closed).is_empty());

    let strange = "Élan &#38; &#60;b&#62; &#34;50%&#34; #1 +?";
    let open = app.get(&format!("{uri}?choose=project")).await.body;
    assert_eq!(offered(&open), ["alpha", "beta_two", strange]);
    contains_all(
        &open,
        &[
            "The copy goes into the subfolder incoming",
            "3 folders",
            "aria-expanded=\"true\"",
            // Everything works without scripts.
            "<form id=\"folder-search-form\" method=\"get\"",
            "name=\"choose\" value=\"project\"",
            &format!("<form id=\"folder-form\" method=\"post\" action=\"{uri}/route\""),
            &format!("name=\"into\" value=\"{}\"", app.place()),
            &format!("value=\"{strange}\""),
            "Refresh",
            "name=\"entry\" value=\"other\"",
        ],
    );
    assert!(!open.contains("Recent folders"));
    for text in [
        "style=", "<style", "hx-on", "onclick", "http://", "https://",
    ] {
        assert!(!open.contains(text), "{text}");
    }
    for control in ["<input type=\"search\"", "<textarea"] {
        for tag in open.split(control).skip(1) {
            let id = tag
                .split("id=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            contains_all(&open, &[&format!("<label for=\"{id}\">")]);
        }
    }

    fs::create_dir(app.path("one/new")).unwrap();
    let open = app.get(&format!("{uri}?choose=project")).await.body;
    assert_eq!(offered(&open), ["alpha", "beta_two", strange, "new"]);
    let french = app
        .get_in(&format!("{uri}?choose=project"), "fr")
        .await
        .body;
    contains_all(
        &french,
        &[
            "4 dossiers",
            "Actualiser",
            "Chercher",
            "dans le sous-dossier incoming",
        ],
    );
}

#[tokio::test]
async fn the_only_entry_shows_its_folders_at_once() {
    let app = App::with_folders("");
    let id = app.a_document("a.pdf");
    let page = app.get(&format!("/documents/{id}")).await.body;
    assert_eq!(offered(&page).len(), 3);
    assert!(!page.contains("aria-expanded"));
    let page = app.get("/queues/inbox").await.body;
    assert_eq!(offered(&page).len(), 3);
}

#[tokio::test]
async fn a_search_shows_the_matching_folders_with_and_without_scripts() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    for (search, expected) in [
        (
            "ELAN+50",
            vec!["Élan &#38; &#60;b&#62; &#34;50%&#34; #1 +?"],
        ),
        ("beta-two", vec!["beta_two"]),
        (
            "a",
            vec![
                "alpha",
                "beta_two",
                "Élan &#38; &#60;b&#62; &#34;50%&#34; #1 +?",
            ],
        ),
        ("zzz", vec![]),
        ("old", vec![]),
        (
            "",
            vec![
                "alpha",
                "beta_two",
                "Élan &#38; &#60;b&#62; &#34;50%&#34; #1 +?",
            ],
        ),
    ] {
        let page = app
            .get(&format!("/documents/{id}?choose=project&q={search}"))
            .await;
        assert_eq!(offered(&page.body), expected, "{search}");
        let list = app
            .get(&format!("/documents/{id}/folders?entry=project&q={search}"))
            .await;
        assert_eq!(list.status, StatusCode::OK);
        assert_eq!(offered(&list.body), expected, "{search}");
        assert!(!list.body.contains("<html"));
    }
    let none = app
        .get(&format!("/documents/{id}?choose=project&q=%22%3Cz%3E"))
        .await
        .body;
    contains_all(
        &none,
        &[
            "No folder has these words",
            "value=\"&#34;&#60;z&#62;\"",
            "&amp;q=%22%3Cz%3E#",
        ],
    );
    let missing = "/documents/missing/folders?entry=project&q=";
    assert_eq!(app.get(missing).await.status, StatusCode::NOT_FOUND);
}

/// A search or a link of a page that is out of date never changes a part of it: the whole page
/// tells what happened.
#[tokio::test]
async fn a_page_that_is_out_of_date_is_left_for_one_that_says_why() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    app.a_document("b.pdf");
    let uri = format!("/documents/{id}");
    for (entry, notice, text) in [
        ("missing", "entry-gone", "no longer in the configuration"),
        ("other", "folder-undecided", "Choose the folder again."),
    ] {
        let asked = app.part(&format!("{uri}/folders?entry={entry}&q=a")).await;
        let expected = format!("{uri}?notice={notice}");
        assert_eq!(asked, Some(expected.clone()));
        contains_all(&app.get(&expected).await.body, &[text]);
    }

    // Somebody else sends the document, then the pages that still show it ask.
    let parts = [
        uri.clone(),
        format!("{uri}?choose=project"),
        format!("{uri}/folders?entry=project&q=a"),
    ];
    for part in &parts {
        assert_eq!(app.part(part).await, None, "{part}");
    }
    app.choose(&id, &[("entry", "other")]).await;
    assert_eq!(app.last(&id).state, RoutingState::Done);
    let gone = "/queues/inbox?notice=already-routed".to_owned();
    for part in &parts {
        assert_eq!(app.part(part).await, Some(gone.clone()), "{part}");
    }
    let page = app.get(&gone).await.body;
    contains_all(&page, &["no longer in this queue", "b.pdf</h1>"]);

    // A page without scripts has the document on the screen too.
    let stale = format!("{uri}?choose=project&q=a");
    assert_eq!(app.leads_to(&stale).await, gone);
    assert_eq!(app.leads_to(&parts[2]).await, gone);
    assert_eq!(app.leads_to(&uri).await, "/queues/inbox");

    // And when somebody discarded it.
    let id = app.a_document("c.pdf");
    let discard = format!("/documents/{id}/discard");
    app.leads(&discard, &[("confirm", "yes")]).await;
    for part in [
        format!("/documents/{id}?choose=project"),
        format!("/documents/{id}/folders?entry=project&q=a"),
    ] {
        let address = app.part(&part).await.unwrap();
        assert!(address.starts_with("/discards/"), "{address}");
        assert_eq!(app.leads_to(&part).await, address);
        contains_all(
            &app.get(&address).await.body,
            &["was discarded or returned"],
        );
    }

    // A routing that is not known any more.
    let missing = "/routings/missing";
    assert_eq!(app.part(missing).await.as_deref(), Some(missing));
}

/// The column names its document, and the links take nothing but the column of this one.
#[tokio::test]
async fn the_entries_belong_to_the_document_on_the_page() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    let uri = format!("/documents/{id}");
    let page = app.get(&format!("{uri}?choose=project")).await.body;
    contains_all(
        &page,
        &[&format!(
            "<section class=\"entry-column\" id=\"entries-of-{id}\""
        )],
    );
    let again = format!("data-page=\"{uri}?choose=project\"");
    contains_all(&page, &[&again]);
    let select = format!("hx-select=\"#entries-of-{id}\"");
    let parts: Vec<&str> = page.split("hx-select=").skip(1).collect();
    assert_eq!((parts.len(), page.matches(&select).count()), (2, 2));
    // An error takes the place of nothing; the script then changes the page.
    for (tag, count) in [
        ("<a class=\"entry\"", 1),
        ("id=\"folder-refresh\"", 1),
        ("<input type=\"search\"", 1),
    ] {
        let tags: Vec<&str> = page.split(tag).skip(1).collect();
        assert_eq!(tags.len(), count, "{tag}");
        let tag = tags[0].split_once("\">").unwrap().0;
        contains_all(
            tag,
            &["hx-status:4xx=\"swap:none\"", "hx-status:5xx=\"swap:none"],
        );
    }
}

#[tokio::test]
async fn an_empty_list_invites_to_create_a_folder_only_where_the_share_is_mounted() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    for folder in ["alpha", "beta_two", STRANGE] {
        fs::remove_dir(app.path("one").join(folder)).unwrap();
    }
    let uri = format!("/documents/{id}?choose=project");
    let page = app.get(&uri).await.body;
    contains_all(
        &page,
        &["There is no folder to choose here. Create one in Projects, then refresh."],
    );
    let root = app.shares.path().to_str().unwrap();
    let text = ROUTES
        .replace('$', root)
        .replace("marker = \".mounted\"\n", "")
        + OTHER;
    app.activate(&text);
    let page = app.get(&uri).await.body;
    contains_all(
        &page,
        &["The share of Projects may not be mounted: check this first."],
    );
    assert!(!page.contains("Create one in"));
    let page = app.get_in(&uri, "fr").await.body;
    contains_all(&page, &["Projects n&#39;est peut-être pas monté"]);
}

/// The copy of a step may have arrived, and its folder is gone.
#[tokio::test]
async fn a_copy_that_nothing_tells_of_is_asked_about() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    fs::write(app.path("two/a.pdf"), "taken").unwrap();
    app.choose_folder(&id, "alpha").await;
    assert_eq!(app.last(&id).state, RoutingState::Failed);
    raw(app.folder.path())
        .execute_batch(
            "DELETE FROM copies;
             UPDATE steps SET state = 'uncertain' WHERE chosen_folder IS NOT NULL",
        )
        .unwrap();
    fs::remove_file(app.path("two/a.pdf")).unwrap();
    fs::rename(app.path("one/alpha"), app.path("one/renamed")).unwrap();
    let uri = format!("/documents/{id}");
    let page = app.get(&uri).await.body;
    let place = "Projects › alpha";
    contains_all(&page, &["Copy not confirmed", place]);
    assert!(!page.contains("name=\"unconfirmed\""));

    let address = app.choose_folder(&id, "beta_two").await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Pointsman cannot tell whether an earlier copy arrived in Projects › alpha",
            "the document may be delivered twice.",
            "Route anyway</button>",
        ],
    );
    let step = hidden(&page, "unconfirmed");
    // A step of another document, or of none, changes nothing.
    let into = app.place();
    let fields = |step: &str| {
        [
            ("entry", "project".to_owned()),
            ("confirmed", "yes".to_owned()),
            ("folder", "beta_two".to_owned()),
            ("into", into.clone()),
            ("unconfirmed", step.to_owned()),
        ]
    };
    let choose = async |step: &str| {
        let fields = fields(step);
        let fields: Vec<_> = fields.iter().map(|(n, v)| (*n, v.as_str())).collect();
        app.choose(&id, &fields).await
    };
    contains_all(&choose("missing").await, &["Not routed yet."]);
    assert!(!app.path("one/beta_two/incoming").exists());

    // The same question before a discard.
    let ask = format!("{uri}/discard");
    let page = app.get(&ask).await.body;
    contains_all(&page, &["it discards the document all the same"]);
    assert_eq!(hidden(&page, "unconfirmed"), step);

    let page = choose(&step).await;
    contains_all(&page, &["2 copies delivered and verified."]);
    assert!(app.path("one/beta_two/incoming/a.pdf").exists());
}

#[tokio::test]
async fn a_copy_that_cannot_be_compared_is_said_to_stay() {
    let app = App::with_folders(OTHER);
    let (one, two) = (app.a_document("a.pdf"), app.a_document("a.pdf"));
    app.choose_folder(&one, "alpha").await;
    let into = app.place();
    let fields = [
        ("entry", "project"),
        ("folder", "beta_two"),
        ("into", into.as_str()),
        ("confirm_hold", "true"),
    ];
    app.choose(&two, &fields).await;
    assert_eq!(app.last(&two).state, RoutingState::Done);
    // Without a marker, the share of a folder that is not there may not be mounted.
    let root = app.shares.path().to_str().unwrap();
    let text = ROUTES
        .replace('$', root)
        .replace("marker = \".mounted\"\n", "")
        + OTHER;
    app.activate(&text);
    fs::rename(app.path("one/beta_two"), app.path("one/renamed")).unwrap();
    let undo = format!("/routings/{}/undo", app.last(&one).id);
    let page = app.get(&undo).await.body;
    contains_all(
        &page,
        &["Pointsman could not check whether the file a.pdf is also another copy."],
    );
    let page = app.get_in(&undo, "fr").await.body;
    contains_all(
        &page,
        &["Pointsman n&#39;a pas pu vérifier si le fichier a.pdf est aussi une autre copie."],
    );

    let copy = app.copy_id(&one, "two");
    let answer = [("confirm", "yes"), (copy.as_str(), "leave")];
    app.leads(&undo, &answer).await;
    let copy = app.copy_id(&one, "one");
    let remove = format!("/documents/{one}/copies/{copy}/remove");
    let address = app.leads(&remove, &[("confirm", "yes")]).await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &["Nothing was removed: Pointsman could not check whether the same file is also"],
    );
    let page = app.get_in(&address, "fr").await.body;
    contains_all(
        &page,
        &["Rien n&#39;a été supprimé : Pointsman n&#39;a pas pu vérifier"],
    );
    assert!(app.path("one/alpha/incoming/a.pdf").exists());
}

#[tokio::test]
async fn a_failed_routing_tells_why_a_copy_could_not_be_taken_back() {
    let app = App::with_folders(OTHER);
    let (one, two) = (app.a_document("a.pdf"), app.a_document("a.pdf"));
    app.choose_folder(&one, "beta_two").await;
    let root = app.shares.path().to_str().unwrap();
    let text = ROUTES
        .replace('$', root)
        .replace("marker = \".mounted\"\n", "allow_delete = true\n")
        + OTHER;
    app.activate(&text);
    fs::rename(app.path("one/beta_two"), app.path("one/renamed")).unwrap();
    fs::write(app.path("two/a.pdf"), "other").unwrap();
    let into = app.place();
    let fields = [
        ("entry", "project"),
        ("folder", "alpha"),
        ("into", into.as_str()),
        ("confirm_hold", "true"),
    ];
    let page = app.choose(&two, &fields).await;
    assert_eq!(app.last(&two).state, RoutingState::Failed);
    contains_all(
        &page,
        &["Projects › alpha: copy left in place. Pointsman could not check whether the file a.pdf"],
    );
    assert!(app.path("one/alpha/incoming/a.pdf").exists());
}

#[tokio::test]
async fn a_file_that_is_being_removed_is_said_to_hold_the_routing() {
    let app = App::with_folders(OTHER);
    let (one, two) = (app.a_document("a.pdf"), app.a_document("a.pdf"));
    app.choose_folder(&one, "alpha").await;
    fs::write(app.path("two/a.pdf"), "other").unwrap();
    let into = app.place();
    let fields = [
        ("entry", "project"),
        ("folder", "alpha"),
        ("into", into.as_str()),
        ("confirm_hold", "true"),
    ];
    app.choose(&two, &fields).await;
    assert_eq!(app.last(&two).state, RoutingState::Failed);
    raw(app.folder.path())
        .execute_batch(
            "UPDATE steps SET state = 'removing', staging_path = '/nowhere'
             WHERE chosen_folder IS NOT NULL AND state = 'published'",
        )
        .unwrap();
    fs::remove_file(app.path("two/a.pdf")).unwrap();
    let page = app.choose(&two, &fields).await;
    contains_all(
        &page,
        &["Not routed. Pointsman is removing the file in Projects › alpha for another document"],
    );
    assert!(!app.path("two/a.pdf").exists());
}

#[tokio::test]
async fn a_destination_that_is_not_mounted_says_so_and_leaves_the_other_entries() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    fs::remove_file(app.path("one/.mounted")).unwrap();
    let page = app.get(&format!("/documents/{id}?choose=project")).await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(
        &page.body,
        &[
            "The folders of Projects cannot be shown: share not mounted",
            "The entries for other places still work.",
            "name=\"entry\" value=\"other\"",
        ],
    );
    assert!(offered(&page.body).is_empty());
    // Not when there is none, or none for another place.
    let same = OTHER.replace("two", "one");
    for entries in ["", same.as_str()] {
        app.activate_folders(entries, "incoming");
        let page = app.get(&format!("/documents/{id}?choose=project")).await;
        contains_all(&page.body, &["The folders of Projects cannot be shown"]);
        assert!(!page.body.contains("still work"), "{entries}");
    }
    app.activate_folders(OTHER, "incoming");
    let page = app.choose(&id, &[("entry", "other")]).await;
    assert!(page.contains("1 copy delivered and verified."), "{page}");
}

#[tokio::test]
async fn the_chosen_folder_is_named_wherever_its_copy_is() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    let address = app.choose_folder(&id, STRANGE).await;
    assert!(
        app.path("one")
            .join(STRANGE)
            .join("incoming/a.pdf")
            .exists()
    );
    let place = "Projects › Élan &#38; &#60;b&#62; &#34;50%&#34; #1 +?";
    let delivered = format!("{place}: delivered and verified");
    let routing = app.last(&id).id;
    let choice = place.replace("Projects", "To a project");
    let sent = format!("a.pdf sent to {choice}: 2 copies delivered and verified.");
    for uri in [address, format!("/routings/{routing}")] {
        contains_all(&app.get(&uri).await.body, &[&sent, &delivered]);
    }
    let listed = format!("<td>{choice}</td>");
    contains_all(&app.get("/history").await.body, &[&listed]);

    let undo = format!("/routings/{routing}/undo");
    contains_all(&app.get(&undo).await.body, &[place]);
    // Somebody took it: an incident names the folder.
    fs::remove_file(app.path("one").join(STRANGE).join("incoming/a.pdf")).unwrap();
    let copies = app.store.copies(&id).unwrap();
    let decisions: Vec<String> = copies
        .iter()
        .map(|copy| format!("copy.{}", copy.id))
        .collect();
    let mut fields = vec![("confirm", "yes")];
    fields.extend(decisions.iter().map(|name| (name.as_str(), "leave")));
    assert_eq!(
        app.leads(&undo, &fields).await,
        format!("/routings/{routing}")
    );
    let page = app.get(&format!("/routings/{routing}")).await.body;
    contains_all(&page, &[place]);
    contains_all(&app.get("/incidents").await.body, &[place]);

    // The last one first, and only those that are there.
    let next = app.a_document("b.pdf");
    let page = app
        .get(&format!("/documents/{next}?choose=project"))
        .await
        .body;
    contains_all(&page, &["Recent folders"]);
    assert_eq!(offered(&page).len(), 4);
    let search = format!("/documents/{next}?choose=project&q=a");
    assert!(!app.get(&search).await.body.contains("Recent folders"));
    fs::remove_dir_all(app.path("one").join(STRANGE)).unwrap();
    let page = app
        .get(&format!("/documents/{next}?choose=project"))
        .await
        .body;
    assert_eq!(offered(&page), ["alpha", "beta_two"]);
}

#[tokio::test]
async fn five_recent_folders_come_first() {
    let app = App::with_folders(OTHER);
    for number in 1..=7 {
        let folder = format!("p{number}");
        fs::create_dir(app.path("one").join(&folder)).unwrap();
        let id = app.a_document(&format!("{number}.pdf"));
        app.choose_folder(&id, &folder).await;
        assert_eq!(app.last(&id).state, RoutingState::Done);
    }
    let id = app.a_document("a.pdf");
    fs::remove_dir_all(app.path("one/p6")).unwrap();
    let page = app
        .get(&format!("/documents/{id}?choose=project"))
        .await
        .body;
    assert_eq!(offered(&page)[..5], ["p7", "p5", "p4", "p3", "p2"]);
    assert_eq!(offered(&page).len(), 5 + 9);
}

#[tokio::test]
async fn a_folder_that_is_gone_is_refused_by_its_name() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    let address = app.choose_folder(&id, "gone & <away>").await;
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Projects › gone &#38; &#60;away&#62; is not a folder that can be chosen now",
            "Nothing was copied.",
        ],
    );
    let page = app.get(&format!("/documents/{id}")).await.body;
    contains_all(&page, &["no such folder to choose"]);
    let incidents = app.get("/incidents").await.body;
    contains_all(&incidents, &["Projects › gone &#38; &#60;away&#62;"]);
}

#[tokio::test]
async fn a_held_document_keeps_its_folder_through_the_confirmation() {
    let app = App::with_folders(OTHER);
    app.a_document("a.pdf");
    let id = add_file(&app.store, "again.pdf", b"a.pdf");
    let address = app.choose_folder(&id, STRANGE).await;
    assert!(address.starts_with(&format!("/documents/{id}?entry=project&folder=")));
    let page = app.get(&address).await.body;
    contains_all(&page, &["To a project › Élan &#38; &#60;b&#62;"]);
    assert_eq!(hidden(&page, "confirm_hold"), "true");
    let start = page.find("<form class=\"confirm\"").unwrap();
    let form = &page[start..];
    let folder = hidden(form, "folder").replace("&#38;", "&");
    assert_eq!(folder, STRANGE);
    let (folder, into) = (encode(&folder), hidden(form, "into"));
    let fields = [
        ("entry", "project"),
        ("confirm_hold", "true"),
        ("confirmed", "yes"),
        ("folder", &folder),
        ("into", &into),
    ];
    let page = app.choose(&id, &fields).await;
    contains_all(&page, &["2 copies delivered and verified."]);
    let place = app.path("one").join(STRANGE).join("incoming/again.pdf");
    assert!(place.exists());
}

#[tokio::test]
async fn another_folder_asks_what_becomes_of_the_first_copy() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    fs::write(app.path("two/a.pdf"), "taken").unwrap();
    app.choose_folder(&id, "alpha").await;
    let failed = app.last(&id);
    assert_eq!(failed.state, RoutingState::Failed);
    // As if a copy in another folder could not be removed: that one is named.
    let reason = |code: &str, destination: &str, folder: Option<&str>| {
        raw(app.folder.path())
            .execute(
                "UPDATE routings SET reason = ?1, reason_destination_id = ?2,
                     reason_chosen_folder = ?3",
                (code, destination, folder),
            )
            .unwrap();
    };
    reason("io_error", "one", Some("old"));
    let page = app.get(&format!("/routings/{}", failed.id)).await.body;
    contains_all(
        &page,
        &["could not remove the earlier copy in Projects › old."],
    );
    reason("name_taken", "two", None);
    fs::remove_file(app.path("two/a.pdf")).unwrap();
    let page = app
        .get(&format!("/documents/{id}?choose=project"))
        .await
        .body;
    contains_all(
        &page,
        &[
            "Delivered: Projects › alpha. Missing: two.",
            "this document has a copy here",
        ],
    );
    assert_eq!(page.matches("this document has a copy here").count(), 2);

    let address = app.choose_folder(&id, "beta_two").await;
    let page = app.get(&address).await.body;
    let copy = app.store.copies(&id).unwrap().remove(0).id;
    contains_all(
        &page,
        &[
            "then route to To a project › beta_two",
            "Projects › alpha: delivered and verified",
            &format!("name=\"copy.{copy}\" value=\"remove\""),
            "name=\"folder\" value=\"beta_two\"",
        ],
    );
    let (decision, into) = (format!("copy.{copy}"), app.place());
    let fields = [
        ("entry", "project"),
        ("confirmed", "yes"),
        ("folder", "beta_two"),
        ("into", &into),
        (&decision, "remove"),
    ];
    let page = app.choose(&id, &fields).await;
    contains_all(
        &page,
        &[
            "Projects › beta_two: delivered and verified",
            "Projects › alpha: copy removed by local",
        ],
    );
    assert!(!app.path("one/alpha/incoming/a.pdf").exists());
    assert!(app.path("one/beta_two/incoming/a.pdf").exists());
}

#[tokio::test]
async fn a_choice_for_a_place_that_changed_shows_the_folders_again() {
    let app = App::with_folders(OTHER);
    let id = app.a_document("a.pdf");
    let before = app.place();
    app.activate_folders(OTHER, "another");
    let uri = format!("/documents/{id}/route");
    let shown = format!("/documents/{id}?notice=folder-undecided&choose=project#choose-project");
    for fields in [
        vec![("entry", "project"), ("folder", "alpha"), ("into", &before)],
        vec![("entry", "project"), ("folder", "alpha")],
        // A page from before the entry asked for a folder.
        vec![("entry", "project")],
    ] {
        assert_eq!(app.leads(&uri, &fields).await, shown);
    }
    let page = app.get(shown.split('#').next().unwrap()).await.body;
    contains_all(&page, &["Choose the folder again.", "subfolder another"]);
    assert_eq!(offered(&page).len(), 3);
    assert!(app.store.last_routing(&id).unwrap().is_none());
}
