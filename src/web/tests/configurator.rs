//! The forms of the page `/config`.

use super::*;
use crate::config::{Config, parse_toml};

pub type Pairs<'p> = &'p [(&'p str, &'p str)];

impl App {
    /// Sends a form as a browser does: `encode` ends the lines with CRLF.
    pub async fn submit(&self, uri: &str, fields: &[(&str, &str)]) -> Answer {
        self.send(form_request(uri).body(body(fields)).unwrap())
            .await
    }

    /// Saves a form opened on the active revision.
    pub async fn save(&self, uri: &str, fields: &[(&str, &str)]) -> Answer {
        let base = self.number().to_string();
        let mut fields = fields.to_vec();
        fields.push(("base_revision", &base));
        self.submit(uri, &fields).await
    }

    fn number(&self) -> i64 {
        let active = self.store.active().unwrap();
        active.map_or(0, |active| active.number)
    }

    pub fn toml(&self) -> String {
        self.store.active().unwrap().unwrap().toml.clone()
    }

    pub fn config(&self) -> Config {
        parse_toml(&self.toml(), &[]).unwrap().config
    }

    /// Destinations `first` and `second`, queues `inbox` and `later`, one input and
    /// four entries. Every folder exists.
    fn furnished() -> (Self, TempDir) {
        let root = tempfile::tempdir().unwrap();
        for folder in ["first", "second", "scans", "staging"] {
            std::fs::create_dir(root.path().join(folder)).unwrap();
        }
        let folder = root.path().to_str().unwrap();
        let mut text = format!(
            "schema = 1
[[destination]]
id = \"first\"
label = \"First <one>\"
path = \"{folder}/first\"
[[destination]]
id = \"second\"
path = \"{folder}/second\"
[[queue]]
id = \"inbox\"
label = \"Inbox\"
[[queue]]
id = \"later\"
label = \"Later\"
[[input]]
id = \"scans\"
path = \"{folder}/scans\"
queue = \"inbox\"
"
        );
        for (id, queue) in [
            ("alpha", "inbox"),
            ("beta", "later"),
            ("gamma", "inbox"),
            ("delta", "inbox"),
        ] {
            text += &format!(
                "[[entry]]\nid = \"{id}\"\nqueue = \"{queue}\"\nlabel = \"{id}-label\"\n\
                 description = \"About {id}\"\n\
                 route = [{{ copy = \"first\" }}, {{ release = true }}]\n"
            );
        }
        let app = Self::empty();
        app.activate(&text);
        (app, root)
    }
}

fn form_request(uri: &str) -> axum::http::request::Builder {
    Request::post(uri).header(CONTENT_TYPE, "application/x-www-form-urlencoded")
}

fn body(fields: &[(&str, &str)]) -> Body {
    let pairs: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
        .collect();
    Body::from(pairs.join("&"))
}

/// The markup of one field, from its control to the end of its notes.
pub fn field<'p>(page: &'p str, id: &str) -> &'p str {
    let start = position(page, &format!("id=\"{id}\""));
    let rest = &page[start..];
    let end = [
        "<div class=\"field\">",
        "<fieldset",
        "<details",
        "form-actions",
    ]
    .iter()
    .filter_map(|next| rest.find(next))
    .min();
    &rest[..end.unwrap_or(rest.len())]
}

fn entry_fields<'f>(label: &'f str, copy: &'f str) -> [(&'f str, &'f str); 4] {
    [
        ("label", label),
        ("description", "What it is for"),
        ("queue", "inbox"),
        ("route[0].copy", copy),
    ]
}

/// The item of the checklist marked as the next one; it says so in words too.
fn next_object(page: &str) -> Option<&str> {
    assert!(page.matches("aria-current=\"step\"").count() <= 1);
    let (_, item) = page.split_once("aria-current=\"step\"")?;
    let (_, text) = item.split_once("<strong>Next</strong> ").unwrap();
    text.split('<').next()
}

#[tokio::test]
async fn the_first_run_shows_the_checklist_every_add_button_and_the_import() {
    let app = App::empty();
    assert_eq!(app.get("/").await.headers[LOCATION], "/config");
    let page = app.get("/config").await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(
        &page.body,
        &[
            "<h1>Set up Pointsman</h1>",
            "Or import a configuration file",
            "href=\"/config/destination/new\">Add a destination<",
            "href=\"/config/queue/new\">Add a queue<",
            "href=\"/config/input/new\">Add an input<",
            "href=\"/config/entry/new\">Add an entry<",
            "href=\"/config/settings\"",
            "action=\"/config/import\"",
        ],
    );
    assert!(!page.body.contains("class=\"done\""));
    assert_eq!(next_object(&page.body), Some("Add a destination"));
    assert_eq!(app.number(), 0);
}

#[tokio::test]
async fn the_first_switch_is_set_with_four_saves() {
    let app = App::empty();
    let root = tempfile::tempdir().unwrap();
    for folder in ["out", "in"] {
        std::fs::create_dir(root.path().join(folder)).unwrap();
    }
    let path = |folder: &str| format!("{}/{folder}", root.path().to_str().unwrap());
    let (output, input) = (path("out"), path("in"));
    let steps: [(&str, Pairs); 4] = [
        (
            "/config/destination",
            &[("label", "Archive"), ("id", "archive"), ("path", &output)],
        ),
        ("/config/queue", &[("label", "À trier"), ("id", "a-trier")]),
        (
            "/config/input",
            &[
                ("id", "scans"),
                ("path", &input),
                ("queue", "a-trier"),
                ("check_complete", "true"),
            ],
        ),
        (
            "/config/entry",
            &[
                ("id", "keep"),
                ("label", "Keep"),
                ("description", "To the archive"),
                ("queue", "a-trier"),
                ("route[0].copy", "archive"),
            ],
        ),
    ];
    for (index, (uri, fields)) in steps.iter().enumerate() {
        let page = app.save(uri, fields).await;
        assert_eq!(page.status, StatusCode::OK, "{uri}: {}", page.body);
        let saved = format!("Saved. Active revision is now {}.", index + 1);
        contains_all(
            &page.body,
            &[&saved, "role=\"status\" tabindex=\"-1\" autofocus"],
        );
        assert!(!page.body.contains("data-object-form"), "{}", page.body);
        let done = page.body.matches("class=\"done\"").count();
        assert_eq!(done, if index == 3 { 0 } else { index + 1 });
        let next = ["Add a queue", "Add an input", "Add an entry and its route"];
        assert_eq!(next_object(&page.body), next.get(index).copied());
        let is_ready = page.body.contains("Pointsman is ready.");
        assert_eq!(is_ready, index == 3, "{}", page.body);
        if is_ready {
            contains_all(
                &page.body,
                &[
                    "A document dropped into scans appears",
                    "href=\"/queues/a-trier\">Open À trier<",
                ],
            );
        }
    }
    let database = raw(app.folder.path());
    let mut statement = database
        .prepare(
            "SELECT source || ' ' || r.actor_kind || ':' || r.actor_id || ' ' || e.actor_id
             || ' ' || json_extract(data, '$.source')
             FROM config_revisions r JOIN journal_events e ON revision_id = r.id",
        )
        .unwrap();
    let rows = statement.query_map([], |row| row.get::<_, String>(0));
    let rows: Vec<String> = rows.unwrap().map(Result::unwrap).collect();
    assert_eq!(rows, ["configurator person:local local configurator"; 4]);

    // What the forms wrote comes back from an export.
    let export = app.get("/config/export").await.body;
    let page = app.check(export.as_bytes()).await.body;
    contains_all(&page, &["No change from the active configuration."]);
    let config = app.config();
    assert!(config.inputs[0].check_complete);
    assert_eq!(config.inputs[0].quiet_period, 60);
    assert_eq!(config.destinations[0].copy_timeout, 300);
}

#[tokio::test]
async fn a_broken_rule_shows_at_its_field_and_in_the_summary() {
    let (app, root) = App::furnished();
    let root = root.path().to_str().unwrap();
    let scans = format!("{root}/scans/out");
    let second = format!("{root}/second");
    let staging = format!("{root}/first/staging");
    let first = format!("{root}/first");
    let long = "x".repeat(81);
    let (before, number) = (app.toml(), app.number());
    // The form, what is typed, and the field, code and message of each error.
    type Case<'c> = (
        &'c str,
        Vec<(&'c str, &'c str)>,
        Vec<(&'c str, &'c str, &'c str)>,
    );
    let cases: Vec<Case> = vec![
        (
            "/config/destination/first",
            vec![("path", &scans)],
            vec![("field-path", "path.loop", "This creates a loop")],
        ),
        (
            "/config/destination/first",
            // Reported by the validator at the later of the two.
            vec![("path", &second)],
            vec![(
                "field-path",
                "path.duplicate",
                "is already used by destination second.",
            )],
        ),
        (
            "/config/destination/first",
            vec![("path", "relative"), ("copy_timeout", "ten")],
            vec![
                ("field-path", "path.not_absolute", "must start with /."),
                (
                    "field-copy-timeout",
                    "value.type",
                    "copy_timeout must be a whole number.",
                ),
            ],
        ),
        (
            "/config/destination/first",
            vec![
                ("path", &first),
                ("staging", &staging),
                ("watches_subfolders", "true"),
                ("label", &long),
            ],
            vec![
                (
                    "field-staging",
                    "staging.inside_watched_destination",
                    "it would pick up unfinished copies",
                ),
                (
                    "field-label",
                    "text.too_long",
                    "label is longer than 80 characters.",
                ),
            ],
        ),
        (
            "/config/entry/alpha",
            // The label of a later entry.
            entry_fields("gamma-label", "first").to_vec(),
            vec![(
                "field-label",
                "label.duplicate",
                "already uses the label gamma-label.",
            )],
        ),
        (
            "/config/entry/delta",
            entry_fields("alpha-label", "").to_vec(),
            vec![
                (
                    "field-label",
                    "label.duplicate",
                    "already uses the label alpha-label.",
                ),
                (
                    "field-route-0--copy",
                    "text.empty",
                    "copy must not be empty.",
                ),
            ],
        ),
        (
            "/config/input/scans",
            vec![
                ("path", "/nas/in"),
                ("queue", "gone"),
                ("ignore", "*.tmp\n[a"),
                ("quiet_period", "1"),
            ],
            vec![
                ("field-queue", "ref.queue", "The queue gone does not exist."),
                (
                    "field-ignore",
                    "glob.invalid",
                    "The pattern [a is not valid",
                ),
                (
                    "field-quiet-period",
                    "number.range",
                    "quiet_period must be between 5 and 86400.",
                ),
            ],
        ),
        (
            "/config/queue",
            vec![("id", "inbox"), ("label", "")],
            vec![
                (
                    "field-id",
                    "id.duplicate",
                    "Another queue already uses the id inbox.",
                ),
                ("field-label", "text.empty", "label must not be empty."),
            ],
        ),
        (
            "/config/settings",
            vec![("store.min_free_mb", "1"), ("snapshot.at", "25:00")],
            vec![
                ("field-store-min-free-mb", "number.range", "between 100 and"),
                ("field-snapshot-at", "time.invalid", "written HH:MM."),
            ],
        ),
    ];
    for (uri, typed, errors) in cases {
        let page = app.save(uri, &typed).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        let page = page.body;
        let title = match errors.len() {
            1 => "The configuration was not saved. Fix 1 error:".to_owned(),
            count => format!("The configuration was not saved. Fix {count} errors:"),
        };
        contains_all(&page, &[&title, "role=\"alert\" tabindex=\"-1\" autofocus"]);
        for (id, code, message) in errors {
            contains_all(
                field(&page, id),
                &[code, message, &format!("id=\"{id}-notes\"")],
            );
            contains_all(
                &page,
                &[
                    &format!("<a href=\"#{id}\">"),
                    &format!("{id}-notes\""),
                    "aria-invalid=\"true\"",
                ],
            );
        }
        for (name, value) in typed {
            if !matches!(name, "watches_subfolders" | "ignore" | "queue") && !name.contains('[') {
                let kept = format!("name=\"{name}\" value=\"{value}\"");
                contains_all(&page, &[&kept]);
            }
        }
        contains_all(&page, &["data-unsaved"]);
    }
    assert_eq!((app.toml(), app.number()), (before, number));
}

#[tokio::test]
async fn an_error_in_the_advanced_settings_opens_them() {
    let (app, _root) = App::furnished();
    let closed = "<details class=\"advanced\">";
    let open = "<details class=\"advanced\" open>";
    let page = app.get("/config/destination/new").await.body;
    contains_all(&page, &[closed]);
    let page = app.get("/config/destination/first").await.body;
    contains_all(&page, &[closed]);
    let typed = [("path", "/nas/a"), ("id", "a"), ("file_mode", "0444")];
    let page = app.save("/config/destination", &typed).await.body;
    contains_all(&page, &[open, "file_mode.invalid"]);
    for (name, value) in [
        ("watches_subfolders", "true"),
        ("on_name_taken", "refuse"),
        ("file_mode", "0664"),
        ("file_group", "100"),
        ("copy_timeout", "20"),
    ] {
        let path = app.config().destinations[0].path.clone();
        let typed = [("path", path.as_str()), (name, value)];
        let saved = app.save("/config/destination/first", &typed).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
        let page = app.get("/config/destination/first").await.body;
        assert!(page.contains(open), "{name}");
    }
}

#[tokio::test]
async fn an_error_in_another_object_names_it_and_leads_to_it() {
    let (app, root) = App::furnished();
    let first = format!("{}/first", root.path().to_str().unwrap());
    let before = app.toml();
    let typed = [("path", first.as_str()), ("queue", "inbox")];
    let page = app.save("/config/input/scans", &typed).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &[
            "Fix 1 error:",
            "<a href=\"/config/destination/first\">Destination First &#60;one&#62;: This creates a loop",
            &format!("value=\"{first}\""),
        ],
    );

    let typed = [("label", "Typed and not saved")];
    let page = app.save("/config/queue/inbox/remove", &typed).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &[
            "Fix 4 errors:",
            "<a href=\"/config/input/scans\">Input scans: The queue inbox does not exist.",
            "<a href=\"/config/entry/alpha\">Entry alpha-label: The queue inbox does not exist.",
            "value=\"Typed and not saved\"",
            "formaction=\"/config/queue/inbox/remove\"",
        ],
    );
    assert!(!page.body.contains("data-unsaved"), "{}", page.body);

    // A client that sends no field gets the stored ones back.
    let page = app.save("/config/destination/first/remove", &[]).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &[
            "<a href=\"/config/entry/beta\">Entry beta-label, step 1: The destination first does not exist.",
            "value=\"First &#60;one&#62;\"",
        ],
    );
    assert_eq!(app.toml(), before);
}

#[tokio::test]
async fn a_save_from_an_older_revision_is_refused_and_keeps_what_was_typed() {
    let (app, _root) = App::furnished();
    let saved = app
        .submit(
            "/config/queue/later",
            &[("label", "Tomorrow"), ("base_revision", "1")],
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK);
    let before = app.toml();

    for (uri, reload) in [
        ("/config/queue/inbox", "/config/queue/inbox"),
        ("/config/queue/inbox/remove", "/config/queue/inbox"),
        ("/config/queue", "/config/queue/new"),
        // Removed by the other save: what was typed stays all the same.
        ("/config/queue/gone", "/config/queue/gone"),
    ] {
        let fields = [("label", "Mine"), ("base_revision", "1")];
        let page = app.submit(uri, &fields).await;
        assert_eq!(page.status, StatusCode::CONFLICT, "{uri}");
        contains_all(
            &page.body,
            &[
                "(revision 1 → 2)",
                &format!("href=\"{reload}\">Reload<"),
                "value=\"Mine\"",
                // Saving once more does not pass over the newer revision.
                "name=\"base_revision\" value=\"1\"",
            ],
        );
    }
    let fields = [("direction", "down"), ("base_revision", "1")];
    let page = app.submit("/config/entry/alpha/move", &fields).await;
    assert_eq!(page.status, StatusCode::CONFLICT);
    let fields = [("snapshot.at", "04:00"), ("base_revision", "0")];
    let page = app.submit("/config/settings", &fields).await;
    assert_eq!(page.status, StatusCode::CONFLICT);
    contains_all(&page.body, &["(revision 0 → 2)", "value=\"04:00\""]);
    assert_eq!((app.toml(), app.number()), (before, 2));
}

#[tokio::test]
async fn a_form_that_names_no_revision_is_not_read() {
    let (app, _root) = App::furnished();
    for fields in [
        &[("label", "Mine")][..],
        &[("label", "Mine"), ("base_revision", "x")],
    ] {
        let page = app.submit("/config/queue/inbox", fields).await;
        assert_eq!(page.status, StatusCode::BAD_REQUEST);
        contains_all(&page.body, &["Nothing was saved."]);
    }
    let answer = app.post("/config/queue/inbox").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(app.number(), 1);
}

#[tokio::test]
async fn a_warning_is_saved_and_shows_under_its_field() {
    let (app, root) = App::furnished();
    let root = root.path().to_str().unwrap();
    let inside = format!("{root}/first/staging");
    std::fs::create_dir(&inside).unwrap();
    let first = format!("{root}/first");
    let cases: [(&str, Pairs, Pairs); 4] = [
        (
            "/config/destination/second",
            &[("path", "/nas/missing"), ("allow_delete", "true")],
            &[
                ("field-path", "This folder does not exist now."),
                (
                    "field-allow-delete",
                    "Pointsman will remove its unchanged copies",
                ),
            ],
        ),
        (
            "/config/destination/first",
            &[("path", &first), ("staging", &inside)],
            &[(
                "field-staging",
                "The staging folder lies inside the destination.",
            )],
        ),
        (
            "/config/input",
            &[
                ("id", "new-one"),
                ("path", "/nas/other"),
                ("queue", "later"),
            ],
            &[("field-path", "This folder does not exist now.")],
        ),
        (
            "/config/settings",
            &[("store.min_free_mb", "200"), ("snapshot.at", "03:00")],
            &[(
                "field-snapshot-enabled",
                "a lost data folder loses every document still waiting.",
            )],
        ),
    ];
    for (index, (uri, typed, warnings)) in cases.into_iter().enumerate() {
        let page = app.save(uri, typed).await;
        assert_eq!(page.status, StatusCode::OK, "{uri}: {}", page.body);
        let number = index + 2;
        contains_all(
            &page.body,
            &[
                &format!("Saved. Active revision is now {number}."),
                "data-object-form",
                // The next save starts from this one.
                &format!("name=\"base_revision\" value=\"{number}\""),
            ],
        );
        assert!(!page.body.contains("data-unsaved"));
        for (id, text) in warnings {
            contains_all(field(&page.body, id), &["note-warning", text]);
            contains_all(&page.body, &[&format!("<a href=\"#{id}\">")]);
        }
    }
    let config = app.config();
    assert!(config.destinations[1].allow_delete);
    assert!(!config.snapshot.enabled);

    // The new input is now one that exists: its form saves it, and adds no other.
    let typed = [("path", "/nas/other"), ("queue", "later"), ("label", "L")];
    let page = app.save("/config/input/new-one", &typed).await.body;
    contains_all(
        &page,
        &[
            "action=\"/config/input/new-one\"",
            // The folders of the other objects are named with them.
            "<a href=\"/config/destination/second\">Destination second: This folder does not exist now.",
        ],
    );
    assert_eq!(app.config().inputs.len(), 2);
}

#[tokio::test]
async fn the_delay_for_taking_a_file_is_saved_and_withdrawn() {
    let (app, root) = App::furnished();
    let first = format!("{}/first", root.path().to_str().unwrap());
    let mut typed = vec![
        ("path", first.as_str()),
        ("consumer", "takes"),
        ("expect_taken_within", "1440"),
    ];
    let uri = "/config/destination/first";
    let page = app.save(uri, &typed).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        field(&page.body, "field-expect-taken-within"),
        &["This delay needs a marker file", "or remove the delay."],
    );
    typed.push(("marker", ".mounted"));
    let page = app.save(uri, &typed).await;
    assert!(!page.body.contains("note-warning"), "{}", page.body);
    assert_eq!(app.config().destinations[0].expect_taken_within, Some(1440));
    let export = app.get("/config/export").await.body;
    contains_all(&export, &["\nexpect_taken_within = 1440\n"]);
    let page = app.get(uri).await.body;
    let shown = field(&page, "field-expect-taken-within");
    contains_all(shown, &["value=\"1440\""]);

    // It has no effect where files stay, and the form says so.
    typed[1].1 = "keeps";
    let page = app.save(uri, &typed).await.body;
    contains_all(
        field(&page, "field-expect-taken-within"),
        &["note-warning", "This delay has no effect"],
    );
    for wrong in ["0", "43201", "1.5", "-1"] {
        typed[2].1 = wrong;
        let page = app.save(uri, &typed).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{wrong}");
        contains_all(
            field(&page.body, "field-expect-taken-within"),
            &["expect_taken_within must be"],
        );
    }
    typed[2].1 = "";
    app.save(uri, &typed).await;
    assert_eq!(app.config().destinations[0].expect_taken_within, None);
}

#[tokio::test]
async fn the_choice_of_a_folder_is_set_in_the_form_of_a_destination() {
    let (app, root) = App::furnished();
    let first = format!("{}/first", root.path().to_str().unwrap());
    let uri = "/config/destination/first";
    let page = app.get(uri).await.body;
    assert!(!field(&page, "field-choose-folder").contains(" checked"));
    let mut typed = vec![
        ("path", first.as_str()),
        ("choose_folder", "true"),
        ("subfolder", "incoming"),
        ("exclude", "old*\r\n\r\narchive\r\n"),
    ];
    let page = app.save(uri, &typed).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    contains_all(&page.body, &["folder chosen each time<"]);
    let saved = app.config().destinations[0].clone();
    assert!(saved.choose_folder);
    assert_eq!(saved.subfolder.as_deref(), Some("incoming"));
    assert_eq!(saved.exclude, ["old*", "archive"]);
    let export = app.get("/config/export").await.body;
    contains_all(
        &export,
        &["\nchoose_folder = true\nsubfolder = \"incoming\"\nexclude = [\"old*\", \"archive\"]\n"],
    );
    let page = app.get(uri).await.body;
    contains_all(field(&page, "field-choose-folder"), &[" checked"]);
    contains_all(field(&page, "field-subfolder"), &["value=\"incoming\""]);
    contains_all(field(&page, "field-exclude"), &["old*\narchive</textarea>"]);

    for (index, wrong, at, message) in [
        (
            2,
            "a/b",
            "field-subfolder",
            "must be the name of one folder",
        ),
        (2, "..", "field-subfolder", "must be the name of one folder"),
        (2, ".x", "field-subfolder", "must be the name of one folder"),
        (3, "[a", "field-exclude", "The pattern [a is not valid"),
        (
            1,
            "",
            "field-subfolder",
            "Turn that choice on, or remove the subfolder",
        ),
        (
            1,
            "",
            "field-exclude",
            "Turn that choice on, or remove the patterns",
        ),
    ] {
        let mut typed = typed.clone();
        typed[index].1 = wrong;
        if index == 1 {
            typed.remove(1);
        }
        let page = app.save(uri, &typed).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{wrong}");
        contains_all(field(&page.body, at), &[message]);
        contains_all(&page.body, &["<details class=\"advanced\" open>"]);
    }

    // Nothing else goes where a person chooses a folder: seen from both forms.
    let (inner, outer) = (format!("{first}/inner"), root.path().to_str().unwrap());
    let overlap = "or one lies inside the other. A person chooses a folder in one of them";
    for (uri, typed, at) in [
        (
            "/config/destination/second",
            vec![("path", inner.as_str())],
            "field-path",
        ),
        (
            "/config/destination/second",
            vec![("path", "/elsewhere"), ("staging", inner.as_str())],
            "field-staging",
        ),
        (
            "/config/destination",
            vec![("id", "third"), ("path", outer)],
            "field-path",
        ),
    ] {
        let page = app.save(uri, &typed).await;
        assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        contains_all(field(&page.body, at), &[overlap]);
    }

    // The second one of a route is named at its step.
    let second = format!("{}/second", root.path().to_str().unwrap());
    let choosing = [("path", second.as_str()), ("choose_folder", "true")];
    app.save("/config/destination/second", &choosing).await;
    let mut entry = entry_fields("alpha-label", "first").to_vec();
    entry.push(("route[1].copy", "second"));
    let page = app.save("/config/entry/alpha", &entry).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &["A person chooses a folder in first and in second"],
    );

    typed.truncate(1);
    app.save(uri, &typed).await;
    let saved = app.config().destinations[0].clone();
    assert!(!saved.choose_folder && saved.subfolder.is_none() && saved.exclude.is_empty());
}

#[tokio::test]
async fn a_new_destination_opens_with_its_defaults() {
    let app = App::empty();
    let page = app.get("/config/destination/new").await.body;
    contains_all(
        field(&page, "field-consumer"),
        &["value=\"unknown\" checked> Not known"],
    );
    contains_all(
        field(&page, "field-on-name-taken"),
        &["value=\"suffix\" checked> Add a number"],
    );
    let allow_delete = field(&page, "field-allow-delete");
    assert!(!allow_delete.contains("checked"), "{allow_delete}");
    contains_all(field(&page, "field-copy-timeout"), &["placeholder=\"300\""]);
    let delay = field(&page, "field-expect-taken-within");
    contains_all(delay, &[" value=\"\""]);
    contains_all(&page, &["(minutes, optional)", "1440, which is one day."]);
    contains_all(&page, &["<details class=\"advanced\">", "data-proposed-id"]);
    assert!(!page.contains("formaction"), "nothing to remove");
}

#[tokio::test]
async fn the_id_of_an_object_comes_from_the_address_only() {
    let (app, _root) = App::furnished();
    let page = app.get("/config/queue/later").await.body;
    contains_all(&page, &["id=\"field-id\">later</span>"]);
    assert!(!page.contains("name=\"id\""), "{page}");
    let typed = [("id", "stolen"), ("label", "Tomorrow")];
    let page = app.save("/config/queue/later", &typed).await;
    assert_eq!(page.status, StatusCode::OK);
    let queue = &app.config().queues[1];
    assert_eq!(
        (queue.id.as_str(), queue.label.as_str()),
        ("later", "Tomorrow")
    );
}

#[tokio::test]
async fn an_object_of_id_new_has_its_own_form() {
    let app = App::empty();
    app.activate("schema = 1\n[[queue]]\nid = \"new\"\nlabel = \"Novelties\"\n");
    let page = app.get("/config").await.body;
    contains_all(&page, &["href=\"/config/queue/new?existing\">Novelties<"]);
    let own = app.get("/config/queue/new?existing").await.body;
    contains_all(
        &own,
        &["value=\"Novelties\"", "action=\"/config/queue/new\""],
    );
    let empty = app.get("/config/queue/new").await.body;
    contains_all(&empty, &["New queue", "action=\"/config/queue\""]);
    assert!(!empty.contains("value=\"Novelties\""));

    let page = app.save("/config/queue/new", &[("label", "News")]).await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(app.config().queues[0].label, "News");
    assert_eq!(app.config().queues.len(), 1);
}

/// The destinations of the steps shown.
fn steps(page: &str) -> Vec<String> {
    page.split("data-step")
        .skip(1)
        .map(|step| {
            let select = step.split("</select>").next().unwrap();
            let chosen = select.split("\" selected>").next().unwrap();
            chosen.rsplit("value=\"").next().unwrap().to_owned()
        })
        .collect()
}

#[tokio::test]
async fn the_steps_of_a_route_change_without_being_saved() {
    let (app, _root) = App::furnished();
    let before = app.toml();
    let two = [("route[0].copy", "first"), ("route[1].copy", "second")];
    for (change, expected, focused) in [
        ("add", &["first", "second", ""][..], 2),
        ("up-1", &["second", "first"], 0),
        ("down-0", &["second", "first"], 1),
        ("remove-0", &["second"], 0),
        ("up-0", &["first", "second"], 0),
        ("down-1", &["first", "second"], 1),
        ("remove-7", &["first", "second"], 0),
        ("nonsense", &["first", "second"], 0),
    ] {
        for uri in ["/config/entry", "/config/entry/alpha"] {
            let mut fields = vec![("step", change), ("label", "Typed"), ("id", "typed")];
            fields.extend(two);
            let page = app.save(uri, &fields).await;
            assert_eq!(page.status, StatusCode::OK);
            assert_eq!(steps(&page.body), expected, "{change}");
            contains_all(&page.body, &["value=\"Typed\"", "data-unsaved"]);
            let select = format!("name=\"route[{focused}].copy\" data-step autofocus");
            contains_all(&page.body, &[&select]);
        }
    }
    let one = [("step", "remove-0"), ("route[0].copy", "first")];
    let page = app.save("/config/entry/alpha", &one).await.body;
    assert_eq!(steps(&page), ["first"]);
    contains_all(
        &page,
        &["value=\"remove-0\" aria-label=\"Remove step 1\" disabled"],
    );
    assert_eq!(app.toml(), before);

    // The Enter key presses the first button of the form.
    let form = &page[position(&page, "data-object-form")..];
    let button = &form[position(form, "<button")..];
    let button = &button[..position(button, ">")];
    assert!(!button.contains("name=") && !button.contains("formaction"));

    // The numbers say the order, whatever the order of the fields.
    let mut fields = entry_fields("alpha-label", "first").to_vec();
    fields.insert(0, ("route[10].copy", "second"));
    app.save("/config/entry/alpha", &fields).await;
    contains_all(
        &app.toml(),
        &["  { copy = \"first\" },\n  { copy = \"second\" },\n  { release = true },\n"],
    );
}

#[tokio::test]
async fn an_entry_moves_inside_its_queue_only() {
    let (app, _root) = App::furnished();
    let order = |app: &App| -> Vec<String> {
        let entries = app.config().entries.into_iter();
        entries.map(|entry| entry.id).collect()
    };
    let page = app
        .save("/config/entry/gamma/move", &[("direction", "up")])
        .await;
    assert_eq!(page.status, StatusCode::OK);
    contains_all(&page.body, &["Saved. Active revision is now 2."]);
    assert_eq!(order(&app), ["gamma", "beta", "alpha", "delta"]);
    let list = &page.body[position(&page.body, "<section class=\"panel\" id=\"entry\">")..];
    assert!(position(list, "gamma-label") < position(list, "alpha-label"));
    app.add("a.pdf", b"x");
    let queue = app.get("/queues/inbox").await.body;
    assert!(position(&queue, "gamma-label") < position(&queue, "alpha-label"));

    for (id, direction) in [("gamma", "up"), ("delta", "down"), ("beta", "up")] {
        let uri = format!("/config/entry/{id}/move");
        let page = app.save(&uri, &[("direction", direction)]).await;
        assert_eq!(page.status, StatusCode::OK);
        assert_eq!(app.number(), 2, "{id}");
    }
    let page = app
        .save("/config/queue/later/move", &[("direction", "up")])
        .await;
    assert_eq!(page.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_move_in_no_known_direction_is_not_read() {
    let (app, _root) = App::furnished();
    let before = app.toml();
    for fields in [&[][..], &[("direction", "")], &[("direction", "Up")]] {
        let page = app.save("/config/entry/alpha/move", fields).await;
        assert_eq!(page.status, StatusCode::BAD_REQUEST, "{fields:?}");
        contains_all(&page.body, &["Nothing was saved."]);
    }
    assert_eq!((app.toml(), app.number()), (before, 1));
}

#[tokio::test]
async fn the_addresses_of_the_changes_lead_to_the_page() {
    let (app, _root) = App::furnished();
    for uri in [
        "/config/queue",
        "/config/queue/inbox/remove",
        "/config/entry/alpha/move",
    ] {
        let answer = app.get(uri).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{uri}");
        assert_eq!(answer.headers[LOCATION], "/config");
    }
    for uri in [
        "/config/unknown",
        "/config/unknown/inbox/remove",
        "/config/unknown/alpha/move",
    ] {
        assert_eq!(app.get(uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn an_import_that_completes_the_checklist_says_so() {
    let (furnished, _root) = App::furnished();
    let toml = furnished.toml();
    let app = App::empty();
    let page = app.confirm(&toml, "0").await.body;
    contains_all(
        &page,
        &[
            "Pointsman is ready. A document dropped into scans appears",
            "href=\"/queues/inbox\">Open Inbox<",
        ],
    );
    let page = app.confirm(&toml.replace("Later", "Last"), "1").await.body;
    assert!(!page.contains("Pointsman is ready."), "complete before");
}

#[tokio::test]
async fn an_entry_that_opens_a_queue_is_set_in_its_form() {
    let (app, _root) = App::furnished();
    let page = app.get("/config/entry/new").await.body;
    contains_all(
        &page,
        &[
            "value=\"route\" checked> Copy the document",
            "value=\"opens\"> Open another queue",
            "<select id=\"field-opens\" name=\"opens\"",
        ],
    );
    let opens = |label: &'static str, queue: &'static str, copy: &'static str| {
        let mut fields = entry_fields(label, copy).to_vec();
        fields.extend([("does", "opens"), ("opens", queue)]);
        fields
    };
    let before = app.toml();
    let route = |opens: &'static str| {
        let mut fields = entry_fields("Both", "first").to_vec();
        fields.extend([("does", "route"), ("opens", opens)]);
        fields
    };
    let cases = [
        // Both, whatever the choice, and without a script.
        (opens("Both", "later", "first"), "entry.both"),
        (route("later"), "entry.both"),
        // The queue that offers it, one that is gone, and none.
        (opens("Own", "inbox", ""), "entry.opens_own_queue"),
        (opens("Gone", "nowhere", ""), "ref.queue"),
        (opens("None", "", ""), "text.empty"),
    ];
    for (mut fields, code) in cases {
        fields.push(("id", "typed"));
        for uri in ["/config/entry", "/config/entry/alpha"] {
            let page = app.save(uri, &fields).await;
            assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY, "{code}");
            let code = format!("<span class=\"code\">{code}</span>");
            contains_all(field(&page.body, "field-opens"), &[&code]);
            contains_all(&page.body, &["href=\"#field-opens\""]);
        }
        assert_eq!(app.toml(), before);
    }
    // Neither: the route is the one that is missing.
    let mut neither = entry_fields("Neither", "").to_vec();
    neither.push(("id", "typed"));
    let page = app.save("/config/entry", &neither).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        field(&page.body, "field-route"),
        &["copy must not be empty. Enter or choose a value."],
    );

    // What the script sends, without any step, and what a browser without it does.
    let with_step = opens("It is later", "later", "");
    let mut without = with_step.clone();
    without.retain(|field| field.0 != "route[0].copy");
    for (id, fields) in [("sent", without), ("plain", with_step)] {
        let mut fields = fields;
        fields.push(("id", id));
        if id == "plain" {
            fields[0].1 = "It is later too";
        }
        let page = app.save("/config/entry", &fields).await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        let list = page.body.split("id=\"entry\"").nth(1).unwrap();
        contains_all(list, &["opens a queue", "Later"]);
        let config = app.config();
        let entry = config.entries.iter().find(|it| it.id == id).unwrap();
        assert_eq!(entry.opens.as_deref(), Some("later"));
        assert!(entry.route.is_empty());
        let page = app.get(&format!("/config/entry/{id}")).await.body;
        contains_all(
            &page,
            &[
                "value=\"opens\" checked",
                "<option value=\"later\" selected>Later",
                // For a person who changes the choice.
                "name=\"route[0].copy\"",
            ],
        );
    }
    // What was saved is read and written again as it is.
    let toml = app.toml();
    contains_all(&toml, &["opens = \"later\"\n"]);
    assert_eq!(crate::config::to_canonical_toml(&app.config()), toml);

    // Back to a route.
    let mut fields = entry_fields("It is later", "second").to_vec();
    fields.extend([("does", "route"), ("opens", "")]);
    let page = app.save("/config/entry/sent", &fields).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let config = app.config();
    let entry = config.entries.iter().find(|it| it.id == "sent").unwrap();
    assert_eq!((entry.opens.as_ref(), entry.route.len()), (None, 2));

    // The queue that an entry opens cannot be removed.
    let page = app.save("/config/queue/later/remove", &[]).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_removed_object_shows_nowhere() {
    let (app, _root) = App::furnished();
    app.add("a.pdf", b"x");
    let page = app.save("/config/entry/beta/remove", &[]).await;
    assert_eq!(page.status, StatusCode::OK);
    let page = app.save("/config/entry/gamma/remove", &[]).await.body;
    contains_all(&page, &["Saved. Active revision is now 3.", "alpha-label"]);
    assert!(!page.contains("gamma-label"));
    let queue = app.get("/queues/inbox").await.body;
    assert!(queue.contains("alpha-label") && !queue.contains("gamma-label"));

    let page = app.save("/config/queue/later/remove", &[]).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(!page.body.contains("Later"), "{}", page.body);
    let second = "[[queue]]\nid = \"extra\"\nlabel = \"Extra\"\n";
    app.activate(&(app.toml() + second));
    let overview = app.get("/").await.body;
    assert!(overview.contains("Extra") && !overview.contains("Later"));
}

#[tokio::test]
async fn a_queue_with_documents_and_an_unknown_object_are_not_removed() {
    let (app, _root) = App::furnished();
    app.activate("schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n");
    app.add("a.pdf", b"x");
    let page = app.save("/config/queue/inbox/remove", &[]).await;
    assert_eq!(page.status, StatusCode::UNPROCESSABLE_ENTITY);
    contains_all(
        &page.body,
        &[
            "The queue inbox cannot be removed or renamed: 1 document still needs it",
            "state.in_use",
            "data-object-form",
        ],
    );
    for uri in [
        "/config/queue/unknown",
        "/config/queue/unknown/remove",
        "/config/entry/unknown/move",
        "/config/unknown/inbox",
        "/config/unknown",
    ] {
        let fields = [("label", "L"), ("direction", "up")];
        let page = app.save(uri, &fields).await;
        assert_eq!(page.status, StatusCode::NOT_FOUND, "{uri}");
    }
    for uri in ["/config/queue/unknown", "/config/unknown/new"] {
        assert_eq!(app.get(uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
    assert_eq!(app.number(), 2);
}

#[tokio::test]
async fn a_saved_setting_is_live() {
    let (app, _root) = App::furnished();
    let path = app.config().inputs[0].path.clone();
    let typed = [
        ("path", path.as_str()),
        ("queue", "inbox"),
        ("quiet_period", "5"),
        ("ignore", "*.tmp\n\n@eaDir\n"),
    ];
    app.save("/config/input/scans", &typed).await;
    let input = &app.config().inputs[0];
    assert_eq!(input.quiet_period, 5);
    assert_eq!(input.ignore, ["*.tmp", "@eaDir"]);
    assert!(!input.check_complete, "a box that is not ticked");
    let page = app.get("/config/input/scans").await.body;
    contains_all(
        field(&page, "field-ignore"),
        &[">\n*.tmp\n@eaDir</textarea>"],
    );
}

#[tokio::test]
async fn no_form_edits_an_invalid_active_revision() {
    let (mut app, _root) = App::furnished();
    raw(app.folder.path())
        .execute(
            "UPDATE config_revisions SET toml = 'schema = 1\ntypo = 1'",
            [],
        )
        .unwrap();
    app.store = Arc::new(Store::open(app.folder.path()).unwrap());
    let page = app.get("/config").await.body;
    contains_all(
        &page,
        &[
            "Unknown key typo.",
            "action=\"/config/import\"",
            "key.unknown",
        ],
    );
    assert!(!page.contains("/config/destination/new"), "{page}");
    assert!(!page.contains("/config/settings"), "{page}");

    for uri in [
        "/config/queue/new",
        "/config/queue/inbox",
        "/config/settings",
    ] {
        let answer = app.get(uri).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{uri}");
        assert_eq!(answer.headers[LOCATION], "/config");
    }
    for uri in [
        "/config/queue",
        "/config/queue/inbox",
        "/config/queue/inbox/remove",
        "/config/entry/alpha/move",
        "/config/settings",
    ] {
        let answer = app.save(uri, &[("label", "L"), ("id", "l")]).await;
        assert_eq!(answer.status, StatusCode::SEE_OTHER, "{uri}");
        assert_eq!(answer.headers[LOCATION], "/config");
    }
    assert_eq!(app.number(), 1);
}

#[tokio::test]
async fn a_form_of_another_site_changes_nothing() {
    let (app, _root) = App::furnished();
    let fields = [("label", "Foreign"), ("id", "x"), ("base_revision", "1")];
    for uri in [
        "/config/queue",
        "/config/queue/inbox",
        "/config/queue/later/remove",
        "/config/entry/alpha/move",
        "/config/settings",
    ] {
        let request = form_request(uri).header("sec-fetch-site", "cross-site");
        let page = app.send(request.body(body(&fields)).unwrap()).await;
        assert_eq!(page.status, StatusCode::FORBIDDEN, "{uri}");
    }
    assert_eq!(app.number(), 1);
}

#[tokio::test]
async fn every_form_has_its_words_in_both_languages_and_runs_no_inline_code() {
    let (app, _root) = App::furnished();
    app.set_status("scans", InputStatus::default());
    for (uri, french) in [
        ("/config", "Dossiers d'entrée"),
        ("/config/destination/new", "Nouvelle destination"),
        (
            "/config/destination/first",
            "Ce que deviennent les fichiers",
        ),
        ("/config/queue/new", "Nouvelle file"),
        ("/config/queue/inbox", "Identifiant"),
        ("/config/input/new", "Vérifier que les fichiers PDF"),
        ("/config/input/scans", "Choisir…"),
        ("/config/entry/new", "Ajouter une copie"),
        ("/config/entry/alpha", "Étape 1 : copier vers"),
        ("/config/settings", "Écrire un instantané chaque nuit"),
    ] {
        let page = app.get_in(uri, "fr").await;
        assert_eq!(page.status, StatusCode::OK, "{uri}");
        let page = page.body.replace("&#39;", "'");
        contains_all(&page, &[french, "<html lang=\"fr\">"]);
        let page = app.get_in(uri, "de").await.body;
        contains_all(&page, &["<html lang=\"en\">"]);
        // Nothing is loaded from elsewhere, and nothing is sent elsewhere. The help of the
        // address of Pointsman may name an address: it is a text.
        for text in [
            "style=",
            "<style",
            "hx-on",
            "onclick",
            "=\"http://",
            "=\"https://",
            "=\"//",
            "url(",
        ] {
            assert!(!page.contains(text), "{uri}: {text}");
        }
        // Every control has a label, and every id that one refers to exists.
        for control in ["<input type=\"text\"", "<select", "<textarea"] {
            for tag in page.split(control).skip(1) {
                let id = tag.split("id=\"").nth(1).unwrap();
                let id = id.split('"').next().unwrap();
                contains_all(&page, &[&format!("<label for=\"{id}\">")]);
            }
        }
        for ids in page.split("aria-describedby=\"").skip(1) {
            for id in ids.split('"').next().unwrap().split(' ') {
                let found = page.matches(&format!(" id=\"{id}\"")).count();
                assert_eq!(found, 1, "{uri}: {id}");
            }
        }
    }
    let script = app.get("/assets/js/configurator.js").await;
    assert_eq!(script.status, StatusCode::OK);
}

#[tokio::test]
async fn the_lists_show_what_matters_of_each_object() {
    let (app, root) = App::furnished();
    let first = format!("{}/first", root.path().to_str().unwrap());
    let typed = [
        ("label", "First"),
        ("path", first.as_str()),
        ("consumer", "takes"),
        ("allow_delete", "true"),
    ];
    let page = app.save("/config/destination/first", &typed).await.body;
    contains_all(
        &page,
        &[
            "takes files<",
            "removes without asking<",
            "not known<",
            &first,
        ],
    );
    let unavailable = InputStatus {
        unavailable: Some(Unavailable::NotFound),
        ..InputStatus::default()
    };
    app.set_status("scans", unavailable);
    let page = app.get("/config").await.body;
    contains_all(
        &page,
        &["</span> Unavailable<", "→ Inbox", "Move alpha-label up"],
    );
    // Only between entries of one queue: the first, the last and the only one.
    assert_eq!(page.matches("\" disabled>").count(), 4, "{page}");
}

#[tokio::test]
async fn the_marker_place_is_shown() {
    let app = App::empty();
    let destination = |parent: &str| {
        format!(
            "schema = 1\n[[destination]]\nid = \"d\"\npath = \"/nas/share/in\"\n\
             marker = \".mounted\"\nmarker_in_parent = {parent}\n"
        )
    };
    for (parent, place) in [
        (
            "true",
            "Pointsman looks for <span class=\"mono\">/nas/share/.mounted</span>",
        ),
        (
            "false",
            "Pointsman looks for <span class=\"mono\">/nas/share/in/.mounted</span>",
        ),
    ] {
        app.activate(&destination(parent));
        let page = app.get("/config/destination/d").await.body;
        contains_all(field(&page, "field-marker-in-parent"), &[place]);
    }
    let page = app.get("/config/destination/new").await.body;
    contains_all(field(&page, "field-marker-in-parent"), &[" hidden>"]);
}

/// The address of every form, with each kind of object new and existing.
const FORMS: [&str; 9] = [
    "/config/destination/new",
    "/config/destination/first",
    "/config/queue/new",
    "/config/queue/inbox",
    "/config/input/new",
    "/config/input/scans",
    "/config/entry/new",
    "/config/entry/alpha",
    "/config/settings",
];

/// The id of each field, whether a person types it, and the paragraphs of its long help.
fn helps(page: &str) -> Vec<(&str, bool, Vec<&str>)> {
    let fields = page.split(" class=\"field\"").skip(1);
    let help = |field| {
        let id = between(field, " popovertarget=\"", "-more\"");
        let opens = format!("popovertarget=\"{id}-more\" aria-label=");
        assert_eq!(field.matches(&opens).count(), 1, "{field}");
        contains_all(field, &[&format!("id=\"{id}\"")]);
        // A button without this type sends the form.
        let buttons = field.matches("popovertarget=").count();
        assert_eq!(buttons, field.matches("<button type=\"button\"").count());
        let text = field.split(" popover role=").nth(1).unwrap();
        let text = text.split("</div>").next().unwrap();
        let paragraphs = text.split("<p").skip(2);
        // Without the words that introduce the text.
        let paragraphs = paragraphs.map(|it| between(it, ">", "</p>"));
        let paragraphs = paragraphs.map(|it| it.rsplit("</strong>").next().unwrap());
        let paragraphs = paragraphs.collect();
        let is_typed = ["<input type=\"text\"", "<textarea", "class=\"mono fixed\""]
            .iter()
            .any(|control| field.contains(control));
        (id, is_typed, paragraphs)
    };
    fields.map(help).collect()
}

fn between<'t>(text: &'t str, start: &str, end: &str) -> &'t str {
    let (_, text) = text.split_once(start).unwrap();
    text.split_once(end).unwrap().0
}

/// A new setting without its help fails here: the key of the help follows the one of
/// the label. A text missing in French shows as the English one.
#[tokio::test]
async fn every_setting_has_a_long_help_in_both_languages() {
    let (app, _root) = App::furnished();
    for uri in FORMS {
        let english = app.get_in(uri, "en").await.body;
        let french = app.get_in(uri, "fr").await.body;
        let (english, french) = (helps(&english), helps(&french));
        assert!(!english.is_empty() && english.len() == french.len());
        for ((id, is_typed, english), (_, _, french)) in english.iter().zip(&french) {
            let parts = if *is_typed { 4 } else { 3 };
            assert_eq!(english.len(), parts, "{uri}: {id}");
            assert_eq!(french.len(), parts, "{uri}: {id}");
            for (english, french) in english.iter().zip(french) {
                assert_ne!(english, french, "{uri}: {id} has no French text");
            }
        }
    }
}

#[tokio::test]
async fn a_help_stands_beside_the_label_and_the_short_help_stays() {
    let (app, _root) = App::furnished();
    let page = app.get("/config/destination/first").await.body;
    for text in [
        "<label for=\"field-path\">Folder</label>",
        "aria-label=\"Help: Folder\"",
        "id=\"field-path-help\">The folder that receives the copies.",
        "popovertarget=\"field-path-more\" popovertargetaction=\"hide\">Close<",
    ] {
        assert_eq!(page.matches(text).count(), 1, "{text}");
    }
    for label in page.split("<legend>").skip(1) {
        assert!(!label.split("</legend>").next().unwrap().contains("<button"));
    }
    for label in page.split("<label").skip(1) {
        assert!(!label.split("</label>").next().unwrap().contains("<button"));
    }
}

#[tokio::test]
async fn each_section_explains_its_objects_and_the_page_the_path_of_a_document() {
    let (furnished, _root) = App::furnished();
    for app in [App::empty(), furnished] {
        for (language, intros, path) in [
            (
                "en",
                [
                    "A destination is a folder",
                    "A queue holds",
                    "An input is a folder",
                    "An entry is a choice",
                ],
                ["Input", "Queue", "Entry", "Destination"],
            ),
            (
                "fr",
                [
                    "Une destination est un dossier",
                    "Une file contient",
                    "Un dossier d'entrée est",
                    "Une entrée est un choix",
                ],
                ["Dossier d'entrée", "File", "Entrée", "Destination"],
            ),
        ] {
            let page = app.get_in("/config", language).await.body;
            let page = page.replace("&#39;", "'");
            for (kind, intro) in ["destination", "queue", "input", "entry"]
                .iter()
                .zip(intros)
            {
                let section = between(&page, &format!("id=\"{kind}\">"), "</section>");
                contains_all(section, &[&format!("<p>{intro}")]);
            }
            let list = between(&page, "<ol class=\"path\"", "</ol>");
            let steps = list.split("<strong>").skip(1);
            let steps: Vec<_> = steps.map(|it| it.split('<').next().unwrap()).collect();
            assert_eq!(steps, path);
        }
    }
    let app = App::empty();
    let page = app.get("/config/queue/new").await.body;
    contains_all(&page, &["<p>A queue holds", "No queue yet."]);
}

#[tokio::test]
async fn a_complete_configuration_has_no_next_object() {
    let (app, _root) = App::furnished();
    let page = app.get("/config").await.body;
    assert!(!page.contains("class=\"checklist\""), "{page}");
    assert_eq!(next_object(&page), None);
}

#[tokio::test]
async fn the_form_of_a_destination_advises_for_three_situations() {
    let (app, _root) = App::furnished();
    for (uri, start) in [
        (
            "/config/destination/new",
            "<details class=\"situations\" open>",
        ),
        (
            "/config/destination/first",
            "<details class=\"situations\">",
        ),
    ] {
        for language in ["en", "fr"] {
            let page = app.get_in(uri, language).await.body;
            let advice = between(&page, start, "<form class=\"object-form\"");
            assert!(position(&page, start) < position(&page, "<form class=\"object-form\""));
            assert!(!advice.contains("<input") && !advice.contains("<button"));
            assert!(!advice.contains("Unknown localization"), "{advice}");
            let closed = advice.matches("<details>").count();
            assert_eq!((closed, advice.matches("<summary><h3>").count()), (3, 3));
            // Each advice names a field of the form, and a choice that it offers.
            let form = &page[position(&page, "data-object-form")..];
            for label in advice.split("<dt>").skip(1) {
                contains_all(form, &[label.split('<').next().unwrap()]);
            }
            for choice in advice.split("<strong>").skip(1) {
                let choice = choice.split(".</strong>").next().unwrap();
                contains_all(form, &[&format!("> {choice}</label>")]);
            }
            assert_eq!(advice.matches("<dt>").count(), 10);
            assert_eq!(advice.matches("<strong>").count(), 6);
            contains_all(
                field(&page, "field-consumer"),
                &["value=\"unknown\" checked"],
            );
        }
    }
    let page = app.get("/config/input/new").await.body;
    assert!(!page.contains("class=\"situations\""));
}
