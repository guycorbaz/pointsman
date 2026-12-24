//! The mail server on the settings page, its password, the test email, the notice of the
//! emails that wait, and what an email may tell.

use std::fs;
use std::thread;

use super::configurator::field;
use super::*;
use crate::alerts::Alerts;
use crate::alerts::testing::{FakeServer, Mode, REFUSAL};
use crate::config::Security;
use crate::task::Work;

const PASSWORD: &str = "hunter2 & <co>";

/// Every name that a person gave holds `secret`.
const ROUTES: &str = r#"
[[destination]]
id = "secret-archive"
label = "Secret archive"
path = "$/secret-one"
[[destination]]
id = "secret-ledger"
path = "$/secret-two"
[[queue]]
id = "inbox"
label = "Secret inbox"
[[entry]]
id = "secret-both"
queue = "inbox"
label = "Secret entry"
description = "Secret description"
route = [{ copy = "secret-archive" }, { copy = "secret-ledger" }, { release = true }]
"#;

/// Names with their values, or fields with what they tell.
type Pairs<'a> = &'a [(&'a str, &'a str)];

fn smtp(server: &FakeServer) -> String {
    format!(
        "[smtp]\nhost = \"127.0.0.1\"\nport = {}\nsender = \"pointsman@example.org\"\n\
         recipient = \"admin@example.org\"\n",
        server.port
    )
}

impl App {
    /// With a mail server in the configuration, and these lines before it.
    fn with_mail(server: &FakeServer, top: &str) -> Self {
        let app = Self::empty();
        app.activate(&format!("schema = 1\n{top}{}", smtp(server)));
        app
    }

    fn fail_snapshot(&self) {
        let failed = SnapshotOutcome::Failed(SnapshotFailure::IoError);
        let now = jiff::Timestamp::now();
        self.store.record_snapshot(failed, now).unwrap();
    }

    /// What the task of the emails does at each look.
    fn send_emails(&self) {
        Alerts::without_digest(self.store.clone(), self.monitor.clone()).tick();
    }

    fn count(&self, sql: &str) -> i64 {
        raw(self.folder.path())
            .query_row(sql, [], |row| row.get(0))
            .unwrap()
    }

    /// Posts a form and returns the page that it leads to.
    async fn then(&self, uri: &str, fields: &[(&str, &str)], language: &str) -> String {
        let answer = self.submit(uri, fields).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{}", answer.body);
        let address = answer.headers[LOCATION].to_str().unwrap().to_owned();
        assert!(address.starts_with("/config/settings?notice="), "{address}");
        self.get_in(&address, language).await.body
    }
}

#[tokio::test]
async fn the_settings_form_shows_and_saves_the_mail_server_the_kinds_and_the_address() {
    let app = App::configured();
    let page = app.get("/config/settings").await.body;
    contains_all(
        &page,
        &[
            "Mail server",
            "name=\"smtp.host\"",
            "name=\"smtp.port\"",
            "name=\"smtp.user\"",
            "name=\"smtp.sender\"",
            "name=\"smtp.recipient\"",
            "name=\"address\"",
            "Incidents that send an email",
            "Language of the emails",
            "No password is stored.",
            "action=\"/config/mail/password\"",
            "action=\"/config/mail/test\"",
        ],
    );
    // The encryption has two choices, and neither is "none".
    assert_eq!(page.matches("name=\"smtp.security\"").count(), 2);
    assert!(page.contains("name=\"smtp.security\" value=\"starttls\" checked"));
    // Seven kinds, four of them ticked, and the mark that the boxes were shown.
    assert_eq!(
        page.matches("type=\"checkbox\" name=\"alerts.kinds\"")
            .count(),
        7
    );
    assert_eq!(page.matches("name=\"alerts.kinds\"").count(), 8);
    for (kind, is_ticked) in [
        ("route_not_completed", true),
        ("undo_incomplete", true),
        ("snapshot_failed", true),
        ("copy_not_taken", true),
        ("correction_needed", false),
        ("routing_overdue", false),
        ("purge_failed", false),
    ] {
        let ticked = format!("name=\"alerts.kinds\" value=\"{kind}\" checked");
        assert_eq!(page.contains(&ticked), is_ticked, "{kind}");
        assert!(page.contains(&format!("name=\"alerts.kinds\" value=\"{kind}\"")));
    }
    assert!(page.contains("name=\"alerts.language\" value=\"en\" checked"));
    // The arrival email is on at first, with a pause of one hour.
    contains_all(
        &page,
        &[
            "name=\"alerts.arrival\" value=\"true\" checked",
            "name=\"alerts.arrival_pause\" value=\"60\"",
            "Send an email when new documents arrive",
        ],
    );
    // The digest leaves on Monday and Thursday at 07:00 at first.
    assert_eq!(
        page.matches("type=\"checkbox\" name=\"alerts.digest_days\"")
            .count(),
        7
    );
    assert_eq!(page.matches("name=\"alerts.digest_days\"").count(), 8);
    for (day, is_ticked) in [
        ("mon", true),
        ("tue", false),
        ("wed", false),
        ("thu", true),
        ("fri", false),
        ("sat", false),
        ("sun", false),
    ] {
        let ticked = format!("name=\"alerts.digest_days\" value=\"{day}\" checked");
        assert_eq!(page.contains(&ticked), is_ticked, "{day}");
        assert!(page.contains(&format!("name=\"alerts.digest_days\" value=\"{day}\"")));
    }
    contains_all(
        &page,
        &[
            "name=\"alerts.digest_at\" value=\"07:00\"",
            "Days of the digest",
            "Time of the digest",
            "Monday",
            "Sunday",
        ],
    );

    // Saved as shown, nothing changes.
    let shown = [
        ("store.min_free_mb", "1024"),
        ("snapshot.enabled", "true"),
        ("snapshot.at", "02:30"),
        ("journal.retention_days", "365"),
        ("smtp.security", "starttls"),
        ("alerts.kinds", ""),
        ("alerts.kinds", "route_not_completed"),
        ("alerts.kinds", "undo_incomplete"),
        ("alerts.kinds", "snapshot_failed"),
        ("alerts.kinds", "copy_not_taken"),
        ("alerts.language", "en"),
        ("alerts.arrival", "true"),
        ("alerts.arrival_pause", "60"),
        ("alerts.digest_days", ""),
        ("alerts.digest_days", "mon"),
        ("alerts.digest_days", "thu"),
        ("alerts.digest_at", "07:00"),
    ];
    let before = app.toml();
    let page = app.save("/config/settings", &shown).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert_eq!(app.toml(), before);

    let typed = [
        ("store.min_free_mb", "1024"),
        ("snapshot.enabled", "true"),
        ("snapshot.at", "02:30"),
        ("journal.retention_days", "365"),
        ("address", "https://pointsman.example.org"),
        ("smtp.host", "mail.example.org"),
        ("smtp.port", "465"),
        ("smtp.security", "tls"),
        ("smtp.user", "mailer"),
        ("smtp.sender", "pointsman@example.org"),
        ("smtp.recipient", "admin@example.org"),
        ("alerts.kinds", ""),
        ("alerts.kinds", "purge_failed"),
        ("alerts.kinds", "snapshot_failed"),
        ("alerts.language", "fr"),
        // The box of the arrival email is not ticked: a browser sends nothing for it.
        ("alerts.arrival_pause", "15"),
        ("alerts.digest_days", ""),
        ("alerts.digest_days", "sun"),
        ("alerts.digest_days", "tue"),
        ("alerts.digest_at", "16:30"),
    ];
    let page = app.save("/config/settings", &typed).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let toml = app.toml();
    contains_all(
        &toml,
        &[
            "address = \"https://pointsman.example.org\"\n",
            "[smtp]\nhost = \"mail.example.org\"\nport = 465\nsecurity = \"tls\"\n\
             user = \"mailer\"\nsender = \"pointsman@example.org\"\n\
             recipient = \"admin@example.org\"\n",
            "[alerts]\nkinds = [\"snapshot_failed\", \"purge_failed\"]\nlanguage = \"fr\"\n\
             arrival = false\narrival_pause = 15\ndigest_days = [\"tue\", \"sun\"]\n\
             digest_at = \"16:30\"\n",
        ],
    );
    // The form shows what is saved, in French as well.
    let page = app.get_in("/config/settings", "fr").await.body;
    contains_all(
        &page,
        &[
            "value=\"mail.example.org\"",
            "value=\"465\"",
            "name=\"smtp.security\" value=\"tls\" checked",
            "value=\"https://pointsman.example.org\"",
            "name=\"alerts.kinds\" value=\"purge_failed\" checked",
            "name=\"alerts.language\" value=\"fr\" checked",
            "name=\"alerts.arrival_pause\" value=\"15\"",
            "name=\"alerts.digest_days\" value=\"tue\" checked",
            "name=\"alerts.digest_days\" value=\"sun\" checked",
            "name=\"alerts.digest_at\" value=\"16:30\"",
            "Jours du récapitulatif",
            "Heure du récapitulatif",
            "Mardi",
            "Envoyer un courriel à l&#39;arrivée de nouveaux documents",
            "Serveur de messagerie",
            "Aucun mot de passe n&#39;est enregistré.",
        ],
    );
    assert!(!page.contains("name=\"alerts.kinds\" value=\"route_not_completed\" checked"));
    assert!(!page.contains("name=\"alerts.arrival\" value=\"true\" checked"));
    assert!(page.contains("name=\"alerts.arrival\" value=\"true\""));
    assert!(!page.contains("name=\"alerts.digest_days\" value=\"mon\" checked"));

    // Every field of the mail server emptied: there is none any more.
    let emptied: Vec<_> = typed
        .iter()
        .filter(|(name, _)| !name.starts_with("smtp.") || *name == "smtp.security")
        .copied()
        .collect();
    let page = app.save("/config/settings", &emptied).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert!(!app.toml().contains("[smtp]"), "{}", app.toml());
}

#[tokio::test]
async fn incomplete_or_wrong_mail_settings_are_refused_at_their_field() {
    let app = App::configured();
    let base = [
        ("store.min_free_mb", "1024"),
        ("snapshot.at", "02:30"),
        ("journal.retention_days", "365"),
        ("smtp.security", "starttls"),
    ];
    let cases: [(Pairs, Pairs); 5] = [
        (
            &[("smtp.host", "mail.example.org")],
            &[
                ("field-smtp-sender", "The key sender is required."),
                ("field-smtp-recipient", "The key recipient is required."),
            ],
        ),
        (
            &[("smtp.sender", "pointsman@example.org")],
            &[
                ("field-smtp-host", "The key host is required."),
                ("field-smtp-recipient", "The key recipient is required."),
            ],
        ),
        (
            &[
                ("smtp.host", "mail.example.org:587"),
                ("smtp.sender", "Pointsman"),
                ("smtp.recipient", "admin@example.org"),
            ],
            &[
                (
                    "field-smtp-host",
                    "must be a host name or an IP address alone",
                ),
                ("field-smtp-sender", "must be one email address"),
            ],
        ),
        (
            &[("address", "pointsman.example.org")],
            &[("field-address", "must start with http:// or https://")],
        ),
        (
            &[("address", "https://someone:hunter2@pointsman.example.org")],
            &[("field-address", "must not hold a user name or a password")],
        ),
    ];
    for (typed, errors) in cases {
        let fields = [&base[..], typed].concat();
        let page = app.save("/config/settings", &fields).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{typed:?}");
        for (id, text) in errors {
            assert!(
                field(&page.body, id).contains(text),
                "{id} {text}: {}",
                page.body
            );
        }
        // What was typed is still there.
        for (_, value) in typed.iter().filter(|(name, _)| *name != "address") {
            assert!(page.body.contains(&format!("value=\"{value}\"")), "{value}");
        }
    }
    assert_eq!(app.revisions(), 1);
    assert!(!app.toml().contains("smtp") && !app.toml().contains("address"));
    // The same file is refused when it is imported.
    let text = "schema = 1\n[smtp]\nhost = \"mail.example.org\"\n";
    let page = app.check(text.as_bytes()).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &["key.missing", "smtp.sender", "smtp.recipient"],
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_password_is_set_replaced_and_removed_without_ever_being_shown() {
    let server = FakeServer::start(Security::Starttls);
    server.expect_sign_in("mailer", PASSWORD);
    let app = App::empty();
    app.activate(&format!("schema = 1\n{}user = \"mailer\"\n", smtp(&server)));
    let revisions = app.revisions();

    let page = app
        .then("/config/mail/password", &[("password", "")], "en")
        .await;
    contains_all(&page, &["Nothing was changed", "No password is stored."]);
    let long = "x".repeat(1025);
    let page = app
        .then("/config/mail/password", &[("password", &long)], "en")
        .await;
    contains_all(&page, &["longer than 1024 bytes", "No password is stored."]);
    assert!(!page.contains("value=\"remove\""));

    let wrong = [("password", "first-secret"), ("change", "set")];
    let page = app.then("/config/mail/password", &wrong, "en").await;
    contains_all(
        &page,
        &[
            "The password of the mail server is stored.",
            "A password is stored.",
            "value=\"remove\"",
        ],
    );
    let page = app.then("/config/mail/test", &[], "en").await;
    contains_all(
        &page,
        &[
            "The test email was not sent: the mail server refused the user name or the password, or no password is stored.",
        ],
    );

    let right = [("password", PASSWORD), ("change", "set")];
    let page = app.then("/config/mail/password", &right, "fr").await;
    contains_all(
        &page,
        &[
            "Le mot de passe du serveur de messagerie est enregistré.",
            "Un mot de passe est enregistré.",
        ],
    );
    assert_eq!(app.count("SELECT COUNT(*) FROM mail_password"), 1);
    let page = app.then("/config/mail/test", &[], "en").await;
    contains_all(&page, &["The mail server accepted the test email."]);
    assert_eq!(server.received().len(), 1);

    // No page shows it, whatever was typed; the field of the form is always empty.
    let mut pages = vec![page];
    for uri in [
        "/",
        "/config",
        "/config/settings",
        "/config/export",
        "/history",
        "/incidents",
    ] {
        pages.push(app.get(uri).await.body);
    }
    for page in &pages {
        for secret in ["hunter2", "first-secret", "&#60;co&#62;"] {
            assert!(!page.contains(secret), "{page}");
        }
    }
    let settings = &pages[3];
    let input = field(settings, "mail-password-new");
    assert!(!input.contains("value="), "{input}");
    assert!(pages[4].contains("user = \"mailer\""), "{}", pages[4]);

    let page = app
        .then("/config/mail/password", &[("change", "remove")], "en")
        .await;
    contains_all(
        &page,
        &[
            "The password of the mail server is removed.",
            "No password is stored.",
        ],
    );
    assert_eq!(app.count("SELECT COUNT(*) FROM mail_password"), 0);
    // Neither a revision nor an event tells about the password.
    assert_eq!(app.revisions(), revisions);
    let events = "SELECT COUNT(*) FROM journal_events WHERE kind <> 'revision.activated'";
    assert_eq!(app.count(events), 0);
    assert_eq!(app.count("SELECT COUNT(*) FROM incidents"), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_test_email_tells_whether_the_mail_server_took_it() {
    let app = App::configured();
    let page = app.then("/config/mail/test", &[], "en").await;
    contains_all(
        &page,
        &["No email was sent: the settings name no mail server."],
    );

    let server = FakeServer::start(Security::Starttls);
    let app = App::with_mail(&server, "");
    let page = app.then("/config/mail/test", &[], "en").await;
    contains_all(&page, &["The mail server accepted the test email."]);
    let received = server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].to, ["admin@example.org"]);
    assert!(received[0].was_encrypted);

    for (mode, english, french) in [
        (
            Mode::RefuseMessage,
            "The test email was not sent: the mail server refused the sender, the recipient or \
             the email.",
            "Le courriel d'essai n'a pas été envoyé : le serveur de messagerie a refusé \
             l'expéditeur, le destinataire ou le courriel.",
        ),
        (
            Mode::Silent,
            "The test email was not sent: the mail server did not answer in time.",
            "Le courriel d'essai n'a pas été envoyé : le serveur de messagerie n'a pas répondu à \
             temps.",
        ),
        (
            Mode::Down,
            "The test email was not sent: Pointsman could not connect to the mail server.",
            "Le courriel d'essai n'a pas été envoyé : Pointsman n'a pas pu se connecter au \
             serveur de messagerie.",
        ),
    ] {
        server.set(mode);
        let page = app.then("/config/mail/test", &[], "en").await;
        // One of the reasons of the list, never the words of the server.
        contains_all(&page, &[english]);
        for said in [REFUSAL, "550", "secret-recipient"] {
            assert!(!page.contains(said), "{page}");
        }
        let page = app.then("/config/mail/test", &[], "fr").await;
        contains_all(&page, &[&french.replace('\'', "&#39;")]);
    }
    // A test email that fails is no incident, waits nowhere, and no page keeps telling it.
    assert_eq!(app.count("SELECT COUNT(*) FROM incidents"), 0);
    assert_eq!(app.count("SELECT COUNT(*) FROM outbox"), 0);
    assert_eq!(
        app.count("SELECT COUNT(*) FROM journal_events WHERE kind = 'alert.sent'"),
        0
    );
    assert!(
        !app.get("/config/settings")
            .await
            .body
            .contains("was not sent")
    );
    assert_eq!(server.received().len(), 1);
    // A notice that nobody wrote shows nothing.
    let page = app.get("/config/settings?notice=%3Cscript%3E").await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(!page.body.contains("<script>"));
}

#[tokio::test(flavor = "multi_thread")]
async fn every_page_tells_how_many_emails_wait_and_why_until_they_left() {
    let server = FakeServer::start(Security::Starttls);
    let app = App::with_mail(&server, "");
    app.fail_snapshot();
    // Not tried yet: nothing to tell.
    assert!(!app.get("/").await.body.contains("to be sent"));

    server.set(Mode::RefuseMessage);
    app.send_emails();
    for uri in ["/", "/config", "/config/settings", "/history", "/incidents"] {
        let page = app.get(uri).await.body;
        contains_all(
            &page,
            &[
                "1 email waits to be sent: the mail server refused the sender, the recipient or \
               the email. Pointsman tries again every minute.",
            ],
        );
        for said in [REFUSAL, "550", "secret-recipient"] {
            assert!(!page.contains(said), "{page}");
        }
    }
    server.set(Mode::Down);
    app.send_emails();
    let page = app.get_in("/", "fr").await.body;
    contains_all(
        &page,
        &[
            "1 courriel attend d&#39;être envoyé : Pointsman n&#39;a pas pu se connecter au \
           serveur de messagerie. Pointsman réessaie chaque minute.",
        ],
    );

    server.set(Mode::Accept);
    app.send_emails();
    assert_eq!(server.received().len(), 1);
    for language in ["en", "fr"] {
        let page = app.get_in("/", language).await.body;
        assert!(
            !page.contains("to be sent") && !page.contains("courriel"),
            "{page}"
        );
    }
    // The journal shows the email that left.
    let journal = app.get("/history").await;
    assert_eq!(journal.status, StatusCode::OK);
    assert_eq!(
        app.count("SELECT COUNT(*) FROM journal_events WHERE kind = 'alert.sent'"),
        1
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_email_about_a_document_names_nothing_that_a_person_named() {
    let (log, _guard) = crate::intake::tests::Log::capture();
    let server = FakeServer::start(Security::Starttls);
    let app = App::empty();
    for folder in ["secret-one", "secret-two"] {
        fs::create_dir(app.path(folder)).unwrap();
    }
    let root = app.shares.path().to_str().unwrap();
    let text = format!(
        "schema = 1\naddress = \"https://pointsman.example.org\"\n{}{}",
        smtp(&server),
        ROUTES.replace('$', root)
    );
    app.activate(&text);
    app.start();
    let id = crate::store::tests::add_file(&app.store, "secret scan.pdf", b"secret content");
    // The second destination is gone: the document is not routed.
    fs::remove_dir(app.path("secret-two")).unwrap();
    let page = app.choose(&id, &[("entry", "secret-both")]).await;
    contains_all(&page, &["secret scan.pdf"]);
    assert_eq!(
        app.count("SELECT COUNT(*) FROM incidents WHERE kind = 'route_not_completed'"),
        1
    );
    assert_eq!(app.count("SELECT COUNT(*) FROM outbox"), 1);

    server.set(Mode::RefuseMessage);
    // A first refusal makes every line of the task known. Tests that run beside this one,
    // without a log, may have turned these lines off as they met them first: once they
    // are all known, they are turned on again for the log of this test.
    app.send_emails();
    tracing::callsite::rebuild_interest_cache();
    app.send_emails();
    server.set(Mode::Accept);
    app.send_emails();
    let received = server.received();
    assert_eq!(received.len(), 1);
    let email = &received[0].data;
    contains_all(
        email,
        &[
            "Subject: Pointsman: a document was not routed",
            "Pointsman opened an incident: a document was not routed.",
            "https://pointsman.example.org/incidents\n",
        ],
    );
    let incident = app.store.open_incidents().unwrap().remove(0);
    let routing = app.last(&id).id;
    let said_by_the_server: Vec<String> = server.heard_in_clear();
    let event: String = raw(app.folder.path())
        .query_row(
            "SELECT data FROM journal_events WHERE kind = 'alert.sent'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    for text in [
        email.as_str(),
        event.as_str(),
        &said_by_the_server.join("\n"),
    ] {
        let lower = text.to_lowercase();
        assert!(!lower.contains("secret"), "{text}");
        assert!(!text.contains(root), "{text}");
        for name in [id.as_str(), routing.as_str()] {
            assert!(!text.contains(name), "{text}");
        }
    }
    assert!(!email.contains(&incident.id), "{email}");
    assert!(event.contains(&incident.id));
    // What the task of the emails logged names nothing either.
    let logged: Vec<&str> = (log.text().lines())
        .filter(|line| line.contains("mail") || line.contains("email"))
        .map(|line| line.to_owned().leak() as &str)
        .collect();
    assert!(!logged.is_empty(), "{}", log.text());
    for line in logged {
        assert!(!line.to_lowercase().contains("secret"), "{line}");
        assert!(!line.contains("550"), "{line}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_pages_and_the_database_go_on_while_the_mail_server_does_not_answer() {
    let server = FakeServer::start(Security::Starttls);
    let app = App::with_mail(&server, "[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n");
    app.fail_snapshot();
    server.set(Mode::Silent);
    let store = app.store.clone();
    let monitor = app.monitor.clone();
    let sending = thread::spawn(move || Alerts::without_digest(store, monitor).tick());
    while server.connections() == 0 {
        thread::sleep(Duration::from_millis(10));
    }
    // Pointsman waits for the server; meanwhile pages open and documents come in.
    let page = app.get("/").await;
    assert_eq!(page.status, StatusCode::OK);
    let id = app.add("a.pdf", b"content");
    assert!(
        app.get(&format!("/documents/{id}"))
            .await
            .status
            .is_success()
    );
    app.fail_snapshot();
    assert!(!sending.is_finished());
    // The wait has an end.
    sending.join().unwrap();
    let page = app.get("/").await.body;
    contains_all(&page, &["the mail server did not answer in time"]);
}

/// Every name that a person gave holds `secret`; the copies may be removed without asking.
const ARRIVALS: &str = r#"
[[destination]]
id = "secret-archive"
label = "Secret archive"
path = "$/secret-one"
allow_delete = true
[[queue]]
id = "inbox"
label = "Secret inbox"
[[input]]
id = "secret-scans"
label = "Secret scans"
path = "$/secret-in"
queue = "inbox"
[[entry]]
id = "secret-keep"
queue = "inbox"
label = "Secret entry"
description = "Secret description"
route = [{ copy = "secret-archive" }, { release = true }]
"#;

impl App {
    /// What intake does at the end of a cycle that took documents, with the arrival email on.
    fn end_cycle(&self) {
        self.store.note_arrival(true).unwrap();
    }

    /// Lets the pause between two arrival emails be over.
    fn end_pause(&self) {
        raw(self.folder.path())
            .execute(
                "UPDATE arrivals SET sent_at = '2000-01-01T00:00:00.000Z'",
                [],
            )
            .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_arrival_email_names_nothing_and_a_document_that_returns_is_not_new() {
    let server = FakeServer::start(Security::Starttls);
    let app = App::empty();
    for folder in ["secret-one", "secret-in"] {
        fs::create_dir(app.path(folder)).unwrap();
    }
    let root = app.shares.path().to_str().unwrap();
    let text = format!(
        "schema = 1\naddress = \"https://pointsman.example.org/\"\n{}{}",
        smtp(&server),
        ARRIVALS.replace('$', root)
    );
    app.activate(&text);
    app.start();
    let add = |name: &str| crate::store::tests::add_file(&app.store, name, name.as_bytes());

    // Two documents arrive in one cycle: one email, which tells a number and nothing else.
    let (routed, discarded) = (add("secret scan.pdf"), add("secret letter.pdf"));
    app.end_cycle();
    app.send_emails();
    let received = server.received();
    assert_eq!(received.len(), 1);
    let email = &received[0].data;
    contains_all(
        email,
        &[
            "Subject: Pointsman: new documents wait",
            "New documents arrived. 2 documents wait in Pointsman.",
            "Open Pointsman: https://pointsman.example.org/\n",
            "It names no document on purpose.",
        ],
    );
    let event: String = raw(app.folder.path())
        .query_row(
            "SELECT data FROM journal_events WHERE kind = 'alert.sent'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(event, r#"{"count":2,"email":"arrival"}"#);
    for text in [email.as_str(), &server.heard_in_clear().join("\n")] {
        assert!(!text.to_lowercase().contains("secret"), "{text}");
        assert!(!text.contains(root), "{text}");
        for id in [&routed, &discarded] {
            assert!(!text.contains(id.as_str()), "{text}");
        }
    }
    // One link, to the overview, without an identifier.
    assert_eq!(email.matches("http").count(), 1, "{email}");

    // One is routed and the other discarded. A third one arrives, and is discarded for good.
    app.choose(&routed, &[("entry", "secret-keep")]).await;
    let confirmed = [("confirm", "yes")];
    app.leads(&format!("/documents/{discarded}/discard"), &confirmed)
        .await;
    let third = add("secret third.pdf");
    app.end_cycle();
    app.leads(&format!("/documents/{third}/discard"), &confirmed)
        .await;
    assert_eq!(
        app.count("SELECT COUNT(*) FROM arrivals WHERE noted_at IS NOT NULL"),
        1
    );
    let waiting = "SELECT COUNT(*) FROM documents WHERE state IN ('queued', 'held', 'routing')";
    assert_eq!(app.count(waiting), 0);

    // The routing is undone and the discard taken back: both documents wait again.
    let routing = app.last(&routed).id;
    let copy = app.copy_id(&routed, "secret-archive");
    let undo = [("confirm", "yes"), ("announced", copy.as_str())];
    app.leads(&format!("/routings/{routing}/undo"), &undo).await;
    let discard = app.leads_to(&format!("/documents/{discarded}")).await;
    assert!(discard.starts_with("/discards/"), "{discard}");
    app.leads(&format!("{discard}/return"), &[]).await;
    assert_eq!(app.count(waiting), 2);

    // The pause ends. Two documents wait, and none of them is new: no email.
    app.end_pause();
    app.send_emails();
    assert_eq!(server.received().len(), 1);
    assert_eq!(
        app.count("SELECT COUNT(*) FROM arrivals WHERE noted_at IS NOT NULL"),
        0
    );
    assert_eq!(
        app.count("SELECT COUNT(*) FROM journal_events WHERE kind = 'alert.sent'"),
        1
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_arrival_email_that_waits_shows_in_the_notice_of_every_page() {
    let server = FakeServer::start(Security::Starttls);
    let app = App::with_mail(&server, "[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n");
    crate::store::tests::add_file(&app.store, "scan.pdf", b"content");
    app.end_cycle();
    // Noted, and not yet tried: nothing is late.
    assert!(!app.get("/history").await.body.contains("to be sent"));
    server.set(Mode::Down);
    app.send_emails();
    let page = app.get("/history").await.body;
    contains_all(&page, &["1 email waits to be sent: "]);
    server.set(Mode::Accept);
    app.send_emails();
    assert_eq!(server.received().len(), 1);
    assert!(!app.get("/history").await.body.contains("to be sent"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_digest_tells_the_counts_of_the_overview_and_names_nothing() {
    let server = FakeServer::start(Security::Starttls);
    let app = App::empty();
    for folder in ["secret-one", "secret-in"] {
        fs::create_dir(app.path(folder)).unwrap();
    }
    let root = app.shares.path().to_str().unwrap();
    let text = format!(
        "schema = 1\naddress = \"https://pointsman.example.org/\"\n{}[alerts]\nkinds = []\n{}",
        smtp(&server),
        ARRIVALS.replace('$', root)
    );
    app.activate(&text);
    let add = |name: &str, content: &[u8]| crate::store::tests::add_file(&app.store, name, content);
    // Three documents wait; the third has the content of the first, and is held.
    let ids = [
        add("secret scan.pdf", b"one"),
        add("secret letter.pdf", b"two"),
        add("secret copy.pdf", b"one"),
    ];
    let mut status = InputStatus::default();
    status.count(Reason::Waiting, 2);
    status.count(Reason::Subfolder, 1);
    app.set_status("secret-scans", status);
    app.fail_snapshot();

    // What the overview shows.
    let page = app.get("/").await.body;
    contains_all(
        &page,
        &[
            "3 documents",
            "1 held",
            "3 files present but not taken",
            "2 waiting until unchanged for long enough",
            "1 in a subfolder",
        ],
    );
    assert_eq!(app.store.open_incidents().unwrap().len(), 1);

    // A Monday or a Thursday at 07:00 lies within the next eight days.
    let week = jiff::SignedDuration::from_hours(8 * 24);
    let mut alerts = Alerts::later(app.store.clone(), app.monitor.clone(), week);
    for _ in 0..3 {
        alerts.tick();
    }
    let received = server.received();
    assert_eq!(received.len(), 1);
    let email = &received[0].data;
    contains_all(
        email,
        &[
            "Subject: Pointsman: what waits",
            "This is what waits in Pointsman at this moment.",
            "3 documents wait. One of them is held.",
            "3 files are in the input folders and were not taken:",
            "- 2 waiting until unchanged for long enough",
            "- 1 in a subfolder",
            "One incident is open:",
            "- 1: the nightly snapshot failed",
            "Open the overview of Pointsman: https://pointsman.example.org/\n",
            "It names no document on purpose.",
        ],
    );
    let event: String = raw(app.folder.path())
        .query_row(
            "SELECT data FROM journal_events WHERE kind = 'alert.sent'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        event,
        r#"{"email":"digest","held":1,"incidents":{"snapshot_failed":1},"not_taken":{"subfolder":1,"waiting":2},"waiting":3}"#
    );
    for text in [email.as_str(), &server.heard_in_clear().join("\n")] {
        assert!(!text.to_lowercase().contains("secret"), "{text}");
        assert!(!text.contains(root), "{text}");
        for id in &ids {
            assert!(!text.contains(id.as_str()), "{text}");
        }
    }
    // One link, to the overview, without an identifier; and no age of a document.
    assert_eq!(email.matches("http").count(), 1, "{email}");
    assert!(!email.contains("Oldest"), "{email}");

    // Nothing waits any more: the next digest says so.
    raw(app.folder.path())
        .execute(
            "UPDATE documents SET state = 'routed', held_reason = NULL",
            [],
        )
        .unwrap();
    app.set_status("secret-scans", InputStatus::default());
    let written = SnapshotOutcome::Written {
        documents: 0,
        seconds: 1,
    };
    let now = jiff::Timestamp::now();
    app.store.record_snapshot(written, now).unwrap();
    let mut alerts = Alerts::later(app.store.clone(), app.monitor.clone(), week * 2);
    alerts.tick();
    let received = server.received();
    assert_eq!(received.len(), 2);
    contains_all(
        &received[1].data,
        &["Nothing waits in Pointsman: no document, no file left in an input folder"],
    );
}
