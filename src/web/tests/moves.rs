//! An entry that opens another queue, and the way back, as a person goes through them.

use super::*;
use crate::routing::Submission;
use crate::store::tests::add_file;

const NAME: &str = "scan <1>.pdf";

/// `inbox` opens `mail`, which opens `bills`.
const QUEUES: &str = "schema = 1
[[destination]]
id = \"out\"
path = \"$\"
[[queue]]
id = \"inbox\"
label = \"Inbox\"
[[queue]]
id = \"mail\"
label = \"Mail <&>\"
[[queue]]
id = \"bills\"
label = \"Bills\"
[[entry]]
id = \"open-mail\"
queue = \"inbox\"
label = \"It is mail\"
description = \"For letters\"
opens = \"mail\"
[[entry]]
id = \"keep\"
queue = \"inbox\"
label = \"Keep\"
description = \"The archive\"
route = [{ copy = \"out\" }, { release = true }]
[[entry]]
id = \"open-bills\"
queue = \"mail\"
label = \"It is a bill\"
description = \"To pay\"
opens = \"bills\"
[[entry]]
id = \"keep-bill\"
queue = \"bills\"
label = \"Keep the bill\"
description = \"The archive\"
route = [{ copy = \"out\" }, { release = true }]
";

impl App {
    fn with_moves() -> Self {
        let app = Self::empty();
        app.activate(&app.moves());
        app
    }

    fn moves(&self) -> String {
        QUEUES.replace('$', self.shares.path().to_str().unwrap())
    }

    async fn move_by(&self, id: &str, entry: &str) -> String {
        let uri = format!("/documents/{id}/move");
        self.leads(&uri, &[("entry", entry)]).await
    }

    async fn send_back(&self, id: &str) -> String {
        let way = self.store.way_back(id).unwrap().unwrap().id;
        let uri = format!("/documents/{id}/send-back");
        self.leads(&uri, &[("move", &way)]).await
    }

    fn events(&self, kind: &str) -> i64 {
        raw(self.folder.path())
            .query_row(
                "SELECT COUNT(*) FROM journal_events WHERE kind = ?1",
                [kind],
                |row| row.get(0),
            )
            .unwrap()
    }
}

#[tokio::test]
async fn an_entry_shows_the_document_in_the_queue_that_it_opens() {
    let app = App::with_moves();
    let ids = [app.add(NAME, b"x"), app.add("b.pdf", b"y")];
    let document = format!("/documents/{}", ids[0]);
    let page = app.get(&document).await.body;
    // It says where it leads, and has its own form: it copies nothing, so nothing waits.
    let entry = "form=\"move-form\" name=\"entry\" value=\"open-mail\"";
    contains_all(
        &page,
        &[
            entry,
            "</span> opens Mail &#60;&#38;&#62;</span>",
            &format!("<form id=\"move-form\" method=\"post\" action=\"{document}/move\">"),
        ],
    );
    // In the order of the configuration.
    assert!(position(&page, "value=\"open-mail\"") < position(&page, "value=\"keep\""));
    assert!(!page.contains("send-back"));

    let address = app.move_by(&ids[0], "open-mail").await;
    assert_eq!(address, format!("{document}?notice=moved"));
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &[
            "Now in Mail &#60;&#38;&#62;. Nothing was copied.",
            "scan &#60;1&#62;.pdf",
            "value=\"open-bills\"",
            "This document came from Inbox.",
            "</span> Send back to Inbox</button>",
        ],
    );
    assert!(!page.contains("value=\"keep\"") && !page.contains(entry));
    let french = app.get_in(&address, "fr").await.body;
    contains_all(
        &french.replace("&#39;", "'"),
        &[
            "Maintenant dans Mail &#60;&#38;&#62;. Rien n'a été copié.",
            "Renvoyer vers Inbox",
            "</span> ouvre Bills</span>",
        ],
    );
    assert!(
        std::fs::read_dir(app.shares.path())
            .unwrap()
            .next()
            .is_none()
    );
    assert_eq!(app.store.documents("inbox").unwrap().len(), 1);

    app.move_by(&ids[0], "open-bills").await;
    let page = app.get(&document).await.body;
    contains_all(
        &page,
        &["Keep the bill", "Send back to Mail &#60;&#38;&#62;"],
    );
    let address = app.send_back(&ids[0]).await;
    assert_eq!(address, format!("{document}?notice=sent-back"));
    let page = app.get(&address).await.body;
    contains_all(&page, &["Back in Mail", "Send back to Inbox"]);
    app.send_back(&ids[0]).await;
    let page = app.get(&document).await.body;
    assert!(
        page.contains(entry) && !page.contains("send-back"),
        "{page}"
    );
}

#[tokio::test]
async fn an_old_page_changes_nothing_and_shows_the_current_state() {
    let app = App::with_moves();
    let id = app.add(NAME, b"x");
    let document = format!("/documents/{id}");
    let moved = app.move_by(&id, "open-mail").await;
    // The second tap leads where the first one did.
    assert_eq!(app.move_by(&id, "open-mail").await, moved);
    assert_eq!(app.events("document.moved"), 1);
    let way = app.store.way_back(&id).unwrap().unwrap().id;
    app.move_by(&id, "open-bills").await;
    let back = format!("{document}/send-back");
    let address = app.leads(&back, &[("move", &way)]).await;
    assert_eq!(address, format!("{document}?notice=move-outdated"));
    // A routing of the queue before says the same, and not that the entry is gone.
    let route = format!("{document}/route");
    assert_eq!(app.leads(&route, &[("entry", "keep")]).await, address);
    assert_eq!(app.move_by(&id, "open-mail").await, address);
    contains_all(
        &app.get(&address).await.body,
        &["Nothing was changed", "Keep the bill"],
    );
    assert_eq!(app.events("document.sent_back"), 0);

    // An entry does not do what the page did not say: neither address takes the other kind.
    app.send_back(&id).await;
    app.send_back(&id).await;
    let address = app.move_by(&id, "keep").await;
    assert_eq!(address, format!("{document}?notice=move-outdated"));
    assert_eq!(app.leads(&route, &[("entry", "open-mail")]).await, address);
    let page = app.get(&address).await.body;
    contains_all(
        &page,
        &["the document or the configuration changed meanwhile"],
    );
    assert!(!page.contains("no longer in the configuration"), "{page}");
    // That one is said of an entry that is.
    let address = app.leads(&route, &[("entry", "never")]).await;
    assert_eq!(address, format!("{document}?notice=entry-gone"));
    contains_all(
        &app.get(&address).await.body,
        &["This entry is no longer in the configuration."],
    );
    assert_eq!(app.events("document.moved"), 2);
    assert_eq!(app.store.documents("inbox").unwrap().len(), 1);
    let unknown = app.form("/documents/unknown/move", &[("entry", "open-mail")]);
    assert_eq!(unknown.await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_document_that_is_chosen_or_gone_is_not_moved() {
    let app = App::with_moves();
    let ids = [app.add(NAME, b"x"), app.add("b.pdf", b"y")];
    app.move_by(&ids[0], "open-mail").await;
    app.move_by(&ids[0], "open-bills").await;
    let way = app.store.way_back(&ids[0]).unwrap().unwrap().id;
    // The routing waits: the executor does not run.
    let entry = app.config().entries[3].clone();
    let person = PersonActor::local();
    app.desk
        .submit(&ids[0], &entry, Default::default(), person.clone(), None)
        .unwrap();
    let document = format!("/documents/{}", ids[0]);
    let back = format!("{document}/send-back");
    let address = app.leads(&back, &[("move", &way)]).await;
    assert_eq!(address, format!("{document}?notice=move-busy"));
    let page = app.get(&address).await.body;
    let button = page.split("name=\"move\"").nth(1).unwrap();
    let button = button.split('>').next().unwrap();
    assert!(button.contains("disabled"), "{button}");

    // Discarded on another page: this one leads to the discard.
    let discard = app
        .store
        .discard_document(&ids[1], &Default::default(), &[], &person)
        .unwrap()
        .unwrap();
    let address = app.move_by(&ids[1], "open-mail").await;
    assert_eq!(address, format!("/discards/{discard}?notice=outdated"));
}

#[tokio::test]
async fn a_way_back_is_offered_while_its_queue_exists() {
    let app = App::with_moves();
    let id = app.add(NAME, b"x");
    app.move_by(&id, "open-mail").await;
    app.move_by(&id, "open-bills").await;
    let all = app.moves();
    let (before, rest) = all.split_once("[[queue]]\nid = \"mail\"").unwrap();
    let (_, rest) = rest.split_once("[[queue]]").unwrap();
    let (bills, _) = rest.split_once("[[entry]]").unwrap();
    app.activate(&format!("{before}[[queue]]{bills}"));
    let page = app.get(&format!("/documents/{id}")).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(!page.body.contains("send-back"), "{}", page.body);
}

#[tokio::test]
async fn a_held_document_moves_without_confirmation_and_stays_held() {
    let app = App::with_moves();
    let first = app.add(NAME, b"x");
    let held = app.add_duplicate("copy.pdf", &first);
    // No question is asked about a routing that the entry would not make.
    let asks = |page: &str| page.contains("name=\"confirm_hold\"");
    let document = format!("/documents/{held}");
    let page = app.get(&format!("{document}?entry=keep")).await.body;
    assert!(asks(&page), "{page}");
    let page = app.get(&format!("{document}?entry=open-mail")).await.body;
    assert!(!asks(&page), "{page}");
    let address = app.move_by(&held, "open-mail").await;
    let page = app.get(&address).await.body;
    contains_all(&page, &["Now in Mail", "condition-panel"]);
    assert_eq!(app.states(), ["queued", "held"]);
}

#[tokio::test]
async fn a_queue_without_such_an_entry_is_as_before() {
    let app = App::with_queue();
    let id = app.add(NAME, b"x");
    let page = app.get(&format!("/documents/{id}")).await.body;
    for text in ["move", "send-back", "entry-opens"] {
        assert!(!page.contains(text), "{text}: {page}");
    }
}

#[tokio::test]
async fn a_choice_that_waited_says_what_became_of_its_entry() {
    let app = App::with_moves();
    let keep = app.config().entries[1].clone();
    let person = PersonActor::local();
    let mut tickets = Vec::new();
    for name in ["a.pdf", "b.pdf"] {
        let id = app.add(name, name.as_bytes());
        let mut entry = keep.clone();
        if name == "b.pdf" {
            // Gone by the time that the executor looks.
            entry.id = "never".to_owned();
        }
        let submission = app
            .desk
            .submit(&id, &entry, Default::default(), person.clone(), None);
        let Submission::Taken(ticket) = submission.unwrap() else {
            panic!("not taken");
        };
        tickets.push(ticket);
    }
    let route = "route = [{ copy = \"out\" }, { release = true }]";
    app.activate(&app.moves().replacen(route, "opens = \"mail\"", 1));
    app.start();
    let mut pages = Vec::new();
    for ticket in &mut tickets {
        app.desk.wait(ticket).await;
        let uri = format!(
            "/documents/{}?routing={}",
            ticket.document_id, ticket.routing_id
        );
        pages.push(app.get(&uri).await.body);
    }
    contains_all(
        &pages[0],
        &["Nothing was changed: the document or the configuration changed"],
    );
    assert!(!pages[0].contains("no longer in the configuration"));
    contains_all(
        &pages[1],
        &["This entry is no longer in the configuration."],
    );
}

#[tokio::test]
async fn the_second_of_two_taps_tells_what_the_first_did() {
    let app = App::with_moves();
    let id = app.add(NAME, b"x");
    let document = format!("/documents/{id}");
    let reserve = || app.desk.reserve(&id).unwrap();
    // The first one is not done, or is another demand.
    let reserved = reserve();
    let busy = format!("{document}?notice=move-busy");
    assert_eq!(app.move_by(&id, "open-mail").await, busy);
    drop(reserved);
    let moved = app.move_by(&id, "open-mail").await;
    assert_eq!(moved, format!("{document}?notice=moved"));
    let reserved = reserve();
    assert_eq!(app.move_by(&id, "open-mail").await, moved);
    assert_eq!(app.move_by(&id, "open-bills").await, busy);

    let way = app.store.way_back(&id).unwrap().unwrap().id;
    let back = format!("{document}/send-back");
    let fields = [("move", way.as_str())];
    assert_eq!(app.leads(&back, &fields).await, busy);
    drop(reserved);
    let sent = format!("{document}?notice=sent-back");
    assert_eq!(app.leads(&back, &fields).await, sent);
    assert_eq!(app.leads(&back, &fields).await, sent);
    let reserved = reserve();
    assert_eq!(app.leads(&back, &fields).await, sent);
    drop(reserved);
    let events = ["document.moved", "document.sent_back"];
    assert_eq!(events.map(|kind| app.events(kind)), [1, 1]);

    // Moved again since: it is not back.
    app.move_by(&id, "open-mail").await;
    let outdated = format!("{document}?notice=move-outdated");
    assert_eq!(app.leads(&back, &fields).await, outdated);
    // Nor is a move done that the same entry would do from here.
    let inbox = "id = \"open-mail\"\nqueue = \"inbox\"";
    let mail = "id = \"open-mail\"\nqueue = \"mail\"";
    let text = app.moves().replace(inbox, mail);
    app.activate(&text.replacen("opens = \"mail\"", "opens = \"bills\"", 1));
    let reserved = reserve();
    assert_eq!(app.move_by(&id, "open-mail").await, busy);
    drop(reserved);
}

#[tokio::test]
async fn a_skip_goes_on_in_the_queue_of_its_page() {
    let app = App::with_moves();
    let ids = ["a.pdf", "b.pdf", "c.pdf"].map(|name| app.add(name, name.as_bytes()));
    for id in &ids[..2] {
        app.move_by(id, "open-mail").await;
        app.get(&format!("/documents/{id}")).await;
    }
    let page = app.get(&format!("/documents/{}", ids[0])).await.body;
    contains_all(
        &page,
        &["<input type=\"hidden\" name=\"queue\" value=\"mail\">"],
    );
    let claims = || -> i64 {
        raw(app.folder.path())
            .query_row("SELECT COUNT(*) FROM claims", [], |row| row.get(0))
            .unwrap()
    };
    // From the page of `inbox`, where the first one is no more.
    let next = app.skip(&ids[0], "inbox").await;
    assert_eq!(next.headers[LOCATION], format!("/documents/{}", ids[2]));
    assert_eq!(claims(), 2);
    // An opened queue keeps the person, even with nothing else to show.
    let next = app.skip(&ids[0], "mail").await;
    assert_eq!(next.headers[LOCATION], format!("/documents/{}", ids[1]));
    assert_eq!(claims(), 1);
    leave_queue(app.folder.path(), &ids[1]);
    let next = app.skip(&ids[0], "mail").await;
    assert_eq!(next.headers[LOCATION], format!("/documents/{}", ids[0]));
    // A document that is gone, and a queue that is not there.
    let next = app.skip(&ids[1], "inbox").await;
    assert_eq!(next.headers[LOCATION], "/queues/inbox");
    for queue in ["nowhere", "..%2Fconfig"] {
        let answer = app.skip(&ids[0], queue).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{queue}");
    }
}

#[tokio::test]
async fn an_empty_queue_says_how_documents_come_to_it() {
    let app = App::with_moves();
    let input = "[[input]]\nid = \"scans\"\npath = \"/nas/scans\"\nqueue = \"inbox\"\n";
    let closed = "[[queue]]\nid = \"closed\"\nlabel = \"Closed\"\n";
    app.activate(&(app.moves() + input + closed));
    for (queue, english, french) in [
        (
            "inbox",
            "A new file appears here once",
            "Un nouveau fichier",
        ),
        (
            "mail",
            "when a person chooses an entry that opens this queue",
            "une entrée qui ouvre cette file",
        ),
        (
            "closed",
            "No input fills this queue and no entry opens it",
            "Aucun dossier d'entrée ne remplit cette file",
        ),
    ] {
        let uri = format!("/queues/{queue}");
        contains_all(&app.get(&uri).await.body, &[english]);
        let page = app.get_in(&uri, "fr").await.body;
        contains_all(&page.replace("&#39;", "'"), &[french]);
        let is_filled = page.contains("Un nouveau fichier");
        assert_eq!(is_filled, queue == "inbox", "{page}");
    }
}

impl App {
    /// Moves a document to `bills`, by `mail`.
    async fn to_bills(&self, name: &str) -> String {
        let id = add_file(&self.store, name, name.as_bytes());
        self.move_by(&id, "open-mail").await;
        self.move_by(&id, "open-bills").await;
        id
    }

    /// Routes a document of `bills`, and returns the address it leads to with its routing.
    async fn keep_bill(&self, id: &str) -> (String, String) {
        let uri = format!("/documents/{id}/route");
        let address = self.leads(&uri, &[("entry", "keep-bill")]).await;
        let (address, routing) = address.split_once("?routing=").unwrap();
        (address.to_owned(), routing.to_owned())
    }
}

#[tokio::test]
async fn after_a_routing_the_nearest_queue_before_goes_on() {
    let app = App::with_moves();
    app.start();
    let bills = [app.to_bills("1.pdf").await, app.to_bills("2.pdf").await];
    let mail = add_file(&app.store, "3.pdf", b"3");
    app.move_by(&mail, "open-mail").await;
    let inbox = add_file(&app.store, "4.pdf", b"4");
    let last = app.to_bills("5.pdf").await;
    let page_of = |id: &String| format!("/documents/{id}");

    // In the queue of the document as long as it has another one.
    assert_eq!(app.keep_bill(&bills[0]).await.0, page_of(&bills[1]));
    assert_eq!(app.keep_bill(&bills[1]).await.0, page_of(&last));
    let (address, routing) = app.keep_bill(&last).await;
    assert_eq!(address, page_of(&mail));
    let page = app.get(&format!("{address}?routing={routing}")).await.body;
    contains_all(&page, &["5.pdf", "Keep the bill", "Entries", "3.pdf"]);
    assert!(page.contains("box-success"), "{page}");

    // `mail` offers none any more.
    app.move_by(&mail, "open-bills").await;
    let (address, routing) = app.keep_bill(&mail).await;
    assert_eq!(address, page_of(&inbox));

    // What a page that waits for the end gets, with scripts and without.
    let expected = format!("{address}?routing={routing}");
    let poll = Request::get(format!("/routings/{routing}")).header("hx-request", "true");
    let answer = app.send(poll.body(Body::empty()).unwrap()).await;
    assert_eq!(answer.headers["hx-redirect"], expected);
    let own = format!("/documents/{mail}?routing={routing}");
    assert_eq!(app.leads_to(&own).await, expected);
    // So does a page that is loaded again, where htmx kept the address; and to the queue of
    // the document while that has another one, as before.
    assert_eq!(app.leads_to(&page_of(&mail)).await, page_of(&inbox));
    let waiting = app.to_bills("6.pdf").await;
    assert_eq!(app.leads_to(&page_of(&mail)).await, "/queues/bills");
    assert_eq!(app.keep_bill(&waiting).await.0, page_of(&inbox));

    // Nothing waits: where the document started, with what became of it.
    app.move_by(&inbox, "open-mail").await;
    app.move_by(&inbox, "open-bills").await;
    let (address, routing) = app.keep_bill(&inbox).await;
    assert_eq!(address, "/queues/inbox");
    let page = app.get(&format!("{address}?routing={routing}")).await.body;
    contains_all(&page, &["Nothing waiting in Inbox", "box-success", "4.pdf"]);
}

#[tokio::test]
async fn after_a_discard_the_nearest_queue_before_goes_on() {
    let app = App::with_moves();
    let moved = [app.to_bills("1.pdf").await, app.to_bills("2.pdf").await];
    let inbox = add_file(&app.store, "3.pdf", b"3");
    let discard = async |id: &str| {
        let uri = format!("/documents/{id}/discard");
        let address = app.leads(&uri, &[("confirm", "yes")]).await;
        let (address, _) = address.split_once("?discarded=").unwrap();
        address.to_owned()
    };
    assert_eq!(discard(&moved[0]).await, format!("/documents/{}", moved[1]));
    assert_eq!(discard(&moved[1]).await, format!("/documents/{inbox}"));
    // One that came by no move stays in its queue.
    app.to_bills("4.pdf").await;
    assert_eq!(discard(&inbox).await, "/queues/inbox");
}

#[tokio::test]
async fn a_queue_that_is_gone_or_was_left_for_good_is_passed_over() {
    let app = App::with_moves();
    app.start();
    let moved = app.to_bills("1.pdf").await;
    let inbox = add_file(&app.store, "2.pdf", b"2");
    let sent_back = app.to_bills("3.pdf").await;
    app.send_back(&sent_back).await;
    let sent_back_again = app.to_bills("4.pdf").await;
    // Without `mail`, once nothing waits there.
    app.move_by(&sent_back, "open-bills").await;
    let all = app.moves();
    let (before, rest) = all.split_once("[[queue]]\nid = \"mail\"").unwrap();
    let (_, rest) = rest.split_once("[[queue]]").unwrap();
    let opened =
        format!("{before}[[queue]]{rest}").replacen("opens = \"mail\"", "opens = \"bills\"", 1);
    let (start, end) = opened.split_once("[[entry]]\nid = \"open-bills\"").unwrap();
    let (_, end) = end.split_once("[[entry]]").unwrap();
    app.activate(&format!("{start}[[entry]]{end}"));
    assert_eq!(app.config().queues.len(), 2);
    for (id, next) in [
        (&moved, &sent_back),
        (&sent_back, &sent_back_again),
        (&sent_back_again, &inbox),
    ] {
        assert_eq!(app.keep_bill(id).await.0, format!("/documents/{next}"));
    }

    // The queue where the document started is gone too.
    let app = App::with_moves();
    app.start();
    let moved = app.to_bills("1.pdf").await;
    let all = app.moves();
    let (start, mail) = all.split_once("[[queue]]\nid = \"inbox\"").unwrap();
    let (_, mail) = mail.split_once("[[queue]]").unwrap();
    let (queues, entries) = mail.split_once("[[entry]]").unwrap();
    let (_, entries) = entries
        .split_once("[[entry]]\nid = \"open-bills\"")
        .unwrap();
    app.activate(&format!(
        "{start}[[queue]]{queues}[[entry]]\nid = \"open-bills\"{entries}"
    ));
    assert_eq!(app.config().queues.len(), 2);
    assert_eq!(app.keep_bill(&moved).await.0, "/queues/mail");
}
