use std::cell::Cell;
use std::collections::HashMap;

use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::claims::LEASE;
use super::documents::EARLIER_DOCUMENTS;
use super::*;
use crate::auth::PersonActor;
use crate::files::hex;

mod retention;

thread_local! {
    /// How far the clock is from the real time, for the tests of a thread.
    static SHIFT: Cell<SignedDuration> = const { Cell::new(SignedDuration::ZERO) };
}

pub fn shift_clock(by: SignedDuration) {
    SHIFT.set(by);
}

pub fn clock() -> Timestamp {
    Timestamp::now() + SHIFT.get()
}

/// An id of this time.
pub fn candidate() -> uuid::Uuid {
    if SHIFT.get().is_zero() {
        return uuid::Uuid::now_v7();
    }
    let now = clock();
    let seconds = now.as_second().max(0).unsigned_abs();
    let nanoseconds = now.subsec_nanosecond().unsigned_abs();
    uuid::Uuid::new_v7(uuid::Timestamp::from_unix(
        uuid::NoContext,
        seconds,
        nanoseconds,
    ))
}

pub const MINIMAL: &str = "schema = 1\n";

/// Changes the database behind the back of the store.
pub fn raw(folder: &Path) -> Connection {
    Connection::open(folder.join(DATABASE_FILE)).unwrap()
}

/// Every routing, the latest first.
pub fn routings(store: &Store) -> Vec<Routing> {
    let history = store.history(None, 100).unwrap().into_iter();
    let routing = |item| match item {
        HistoryItem::Routing(routing) => Some(routing),
        HistoryItem::Discard(_) => None,
    };
    history.filter_map(routing).collect()
}

/// A valid configuration that differs from the others by `min_free_mb`.
pub fn configuration(min_free_mb: u32) -> String {
    format!("schema = 1\nstore.min_free_mb = {min_free_mb}\n")
}

fn local() -> ConfigActor {
    PersonActor::local().into()
}

fn open() -> (TempDir, Store) {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(folder.path()).unwrap();
    (folder, store)
}

fn count(folder: &Path, table: &str) -> i64 {
    raw(folder)
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn an_empty_database_is_migrated_once_and_holds_no_revision() {
    let (folder, store) = open();
    assert!(store.active().unwrap().is_none());
    drop(store);
    let version = || -> i64 {
        raw(folder.path())
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(version(), 12);

    let store = Store::open(folder.path()).unwrap();
    store
        .activate_revision(MINIMAL, Source::Import, Some(0), &local())
        .unwrap();
    drop(store);
    let store = Store::open(folder.path()).unwrap();
    assert_eq!(version(), 12);
    assert_eq!(store.active().unwrap().unwrap().number, 1);
}

#[test]
fn every_connection_setting_is_on() {
    let (_folder, store) = open();
    let database = store.database();
    let setting = |name: &str| -> String {
        database
            .connection
            .query_row(&format!("PRAGMA {name}"), [], |row| {
                row.get::<_, rusqlite::types::Value>(0)
            })
            .map(|value| format!("{value:?}"))
            .unwrap()
    };
    assert_eq!(setting("journal_mode"), "Text(\"wal\")");
    assert_eq!(setting("foreign_keys"), "Integer(1)");
    assert_eq!(setting("busy_timeout"), "Integer(5000)");
    assert_eq!(setting("synchronous"), "Integer(2)");
}

#[test]
fn a_database_of_a_newer_version_is_left_alone() {
    let (folder, store) = open();
    drop(store);
    raw(folder.path())
        .pragma_update(None, "user_version", 13)
        .unwrap();
    let error = Store::open(folder.path()).err().unwrap();
    assert!(
        matches!(
            error,
            Error::NewerDatabase {
                found: 13,
                supported: 12
            }
        ),
        "{error}"
    );
}

#[test]
fn a_missing_folder_is_not_created_and_its_path_is_not_named() {
    let parent = tempfile::tempdir().unwrap();
    let folder = parent.path().join("secret-name");
    let error = Store::open(&folder).err().unwrap();
    assert!(matches!(error, Error::NoFolder));
    assert!(!folder.exists());

    fs::write(&folder, "").unwrap();
    let error = Store::open(&folder).err().unwrap();
    assert!(!error.to_string().contains("secret-name"), "{error}");
}

#[test]
fn a_revision_is_stored_with_its_journal_event() {
    let (folder, store) = open();
    let added = store.activate_revision(MINIMAL, Source::Import, Some(0), &local());
    assert_eq!(added.unwrap(), Activation::Added { number: 1 });

    let connection = raw(folder.path());
    let (revision_id, toml, source, schema, created_at): (String, String, String, i64, String) =
        connection
            .query_row(
                "SELECT id, toml, source, schema, created_at FROM config_revisions
                 WHERE number = 1 AND actor_kind = 'person' AND actor_id = 'local'",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .unwrap();
    assert!(toml.contains("[snapshot]"), "canonical: {toml}");
    assert_eq!((source.as_str(), schema), ("import", 1));
    assert_eq!(created_at.len(), "2026-12-11T08:32:00.123Z".len());
    assert!(created_at.ends_with('Z'));

    let (event_id, data, at): (String, String, String) = connection
        .query_row(
            "SELECT id, data, at FROM journal_events
             WHERE kind = 'revision.activated' AND actor_kind = 'person'
               AND actor_id = 'local' AND revision_id = ?1",
            [&revision_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let data: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert_eq!(data, json!({"number": 1, "source": "import", "schema": 1}));
    assert!(event_id > revision_id);
    assert_eq!(at, created_at);
}

#[test]
fn a_revision_without_its_event_is_not_stored() {
    let (folder, store) = open();
    raw(folder.path())
        .execute_batch("DROP TABLE journal_events; CREATE TABLE journal_events (id TEXT) STRICT;")
        .unwrap();
    let result = store.activate_revision(MINIMAL, Source::Import, Some(0), &local());
    assert!(matches!(result, Err(ActivationError::Store(_))));
    assert_eq!(count(folder.path(), "config_revisions"), 0);
    assert!(store.active().unwrap().is_none());
}

#[test]
fn an_equal_configuration_adds_nothing() {
    let (folder, store) = open();
    let activate = |text: &str, base| store.activate_revision(text, Source::Import, base, &local());
    activate(MINIMAL, Some(0)).unwrap();
    let again = activate("# comment\nschema = 1\n[store]\n", Some(1)).unwrap();
    assert_eq!(again, Activation::Unchanged { number: 1 });
    let exported = store.active().unwrap().unwrap().toml.clone();
    let again = activate(&exported, Some(1)).unwrap();
    assert_eq!(again, Activation::Unchanged { number: 1 });
    assert_eq!(count(folder.path(), "config_revisions"), 1);
    assert_eq!(count(folder.path(), "journal_events"), 1);
}

#[test]
fn a_stale_or_invalid_configuration_adds_nothing() {
    let (folder, store) = open();
    let activate = |text: &str, base| store.activate_revision(text, Source::Import, base, &local());
    activate(&configuration(200), Some(0)).unwrap();

    // Even when the text is that of the newer revision.
    for text in [configuration(300), configuration(200)] {
        let Err(ActivationError::Refused(findings)) = activate(&text, Some(0)) else {
            panic!("accepted");
        };
        assert_eq!(findings[0].code, Code::RevisionStale);
        let expected = [("base", "0".to_owned()), ("active", "1".to_owned())];
        assert_eq!(findings[0].args, expected);
    }
    let Err(ActivationError::Refused(findings)) = activate(&configuration(1), Some(1)) else {
        panic!("accepted");
    };
    assert_eq!(findings[0].code, Code::NumberRange);

    assert_eq!(count(folder.path(), "config_revisions"), 1);
    assert_eq!(count(folder.path(), "journal_events"), 1);
    assert_eq!(store.active().unwrap().unwrap().number, 1);
}

#[test]
fn a_revision_of_another_process_is_used_at_once() {
    let (folder, server) = open();
    server
        .activate_revision(&configuration(200), Source::Import, Some(0), &local())
        .unwrap();
    let command = Store::open(folder.path()).unwrap();
    command
        .activate_revision(&configuration(300), Source::Cli, None, &ConfigActor::cli())
        .unwrap();

    let active = server.active().unwrap().unwrap();
    assert_eq!((active.number, active.actor_id.as_str()), (2, "cli"));
    assert_eq!(active.config.as_ref().unwrap().store.min_free_mb, 300);
}

#[test]
fn ids_increase_across_processes() {
    let (folder, store) = open();
    for number in 0..20 {
        let other = Store::open(folder.path()).unwrap();
        let store = if number % 2 == 0 { &store } else { &other };
        store
            .activate_revision(&configuration(100 + number), Source::Cli, None, &local())
            .unwrap();
    }
    let ordered: bool = raw(folder.path())
        .query_row(
            "SELECT NOT EXISTS (
                 SELECT 1 FROM config_revisions a JOIN config_revisions b ON b.number > a.number
                 WHERE b.id <= a.id)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(ordered);
}

#[test]
fn an_invalid_stored_revision_is_loaded_with_its_errors() {
    let (folder, store) = open();
    store
        .activate_revision(MINIMAL, Source::Import, Some(0), &local())
        .unwrap();
    drop(store);
    raw(folder.path())
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();

    let store = Store::open(folder.path()).unwrap();
    let active = store.active().unwrap().unwrap();
    let errors = active.config.as_ref().unwrap_err();
    assert_eq!(errors[0].code, Code::SchemaUnsupported);

    let repaired = store.activate_revision(MINIMAL, Source::Import, Some(1), &local());
    assert_eq!(repaired.unwrap(), Activation::Added { number: 2 });
    assert!(store.active().unwrap().unwrap().config.is_ok());
}

#[test]
fn a_path_inside_the_data_folder_is_refused_under_each_of_its_names() {
    let parent = tempfile::tempdir().unwrap();
    let parent = parent.path().canonicalize().unwrap();
    let (real, link) = (parent.join("real"), parent.join("link"));
    fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let store = Store::open(&link).unwrap();
    for folder in [real, link] {
        let text = format!(
            "schema = 1\n[[destination]]\nid = \"a\"\npath = \"{}/documents\"\n",
            folder.display()
        );
        let findings = config::parse_toml(&text, store.data_folders()).unwrap_err();
        assert_eq!(findings[0].code, Code::PathInsideData);
    }
}

#[test]
fn a_database_of_version_0_2_0_keeps_its_revision() {
    let folder = tempfile::tempdir().unwrap();
    raw(folder.path())
        .execute_batch(&format!(
            "{}
             INSERT INTO config_revisions VALUES
                 ('0197a000-0000-7000-8000-000000000001', 1, 1, 'schema = 1', 'import',
                  'person', 'local', '2026-12-12T08:00:00.000Z');
             INSERT INTO journal_events
                 (id, at, kind, actor_kind, actor_id, revision_id, data) VALUES
                 ('0197a000-0000-7000-8000-000000000002', '2026-12-12T08:00:00.000Z',
                  'revision.activated', 'person', 'local',
                  '0197a000-0000-7000-8000-000000000001', '{{}}');
             PRAGMA user_version = 1;",
            include_str!("../../migrations/0001_config_and_journal.sql")
        ))
        .unwrap();

    let store = Store::open(folder.path()).unwrap();
    let active = store.active().unwrap().unwrap();
    assert_eq!(active.number, 1);
    assert_eq!(active.id, "0197a000-0000-7000-8000-000000000001");
    assert_eq!(count(folder.path(), "journal_events"), 1);
    assert_eq!(count(folder.path(), "documents"), 0);
    assert_eq!(count(folder.path(), "claims"), 0);
}

#[test]
fn a_database_of_version_0_5_0_keeps_its_routings_and_offers_their_undo() {
    let folder = tempfile::tempdir().unwrap();
    let routing = |number: u32, document: u32, state: &str| {
        format!(
            "INSERT INTO routings VALUES ('r{number}', 'd{document}', 'c', 'inbox', 'both', 'Both',
                 '{state}', NULL, NULL, 'person', 'local', '2026-12-12T08:00:0{number}.000Z', NULL);
             INSERT INTO steps (id, routing_id, position, action, destination_id, consumer, state)
                 VALUES ('s{number}', 'r{number}', 0, 'copy', 'one', 'takes', 'published');
             INSERT INTO copies VALUES ('k{number}', 'd{document}', 'r{number}', 's{number}', 'one',
                 '/one', 'a.pdf', 0, 'left', '2026-12-12T08:00:00.000Z', '2026-12-12T08:00:00.000Z');"
        )
    };
    let document = |number: u32, state: &str| {
        format!(
            "INSERT INTO documents VALUES ('d{number}', '{state}', NULL, NULL, 'inbox', 'scans',
                 'a.pdf', 1, '{number:064}', '/a', 1, 1, NULL, 'c', '2026-12-12T08:00:00.000Z',
                 '2026-12-12T08:00:00.000Z');"
        )
    };
    let data = [
        document(1, "routed"),
        document(2, "queued"),
        routing(1, 1, "failed"),
        routing(2, 1, "done"),
        routing(3, 2, "incomplete"),
    ];
    raw(folder.path())
        .execute_batch(&format!(
            "{}{}{}
             INSERT INTO config_revisions VALUES ('c', 1, 1, 'schema = 1', 'import',
                  'person', 'local', '2026-12-12T08:00:00.000Z');
             {}
             PRAGMA user_version = 3;",
            include_str!("../../migrations/0001_config_and_journal.sql"),
            include_str!("../../migrations/0002_documents_and_claims.sql"),
            include_str!("../../migrations/0003_routings_steps_copies.sql"),
            data.concat(),
        ))
        .unwrap();

    let store = Store::open(folder.path()).unwrap();
    let routings = routings(&store);
    let offered: Vec<_> = routings
        .iter()
        .map(|routing| (routing.id.as_str(), routing.can_undo, routing.undo))
        .collect();
    assert_eq!(
        offered,
        [("r3", false, None), ("r2", true, None), ("r1", false, None)]
    );
    assert!(store.undoable("r2").unwrap().is_some());
    assert!(store.undoable("r1").unwrap().is_none());
    assert_eq!(store.copies("d1").unwrap().len(), 2);
    assert!(store.open_incidents().unwrap().is_empty());
}

/// Every row of every table as the earlier versions had them, and the indexes of `documents`.
fn all_rows(folder: &Path) -> Vec<String> {
    let database = raw(folder);
    let list = |query: &str| -> Vec<String> {
        let mut statement = database.prepare(query).unwrap();
        let columns = statement.column_count();
        let row = |row: &rusqlite::Row| {
            let values: Result<Vec<_>, _> = (0..columns)
                .map(|column| row.get::<_, rusqlite::types::Value>(column))
                .collect();
            Ok(format!("{:?}", values?))
        };
        let rows = statement.query_map([], row).unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    let mut all = list(
        "SELECT name, sql FROM sqlite_schema
         WHERE type = 'index' AND tbl_name = 'documents' ORDER BY name",
    );
    for table in [
        "config_revisions",
        "documents",
        "claims",
        "routings",
        "steps",
        "copies",
        "undos",
        "incidents",
        "journal_events",
    ] {
        let columns = list(&format!(
            "SELECT group_concat(name, ', ') FROM pragma_table_info('{table}')
             WHERE name NOT IN ('base_path', 'chosen_folder', 'reason_chosen_folder')"
        ));
        let columns = columns[0].split('"').nth(1).unwrap();
        let rows = list(&format!("SELECT {columns} FROM {table} ORDER BY rowid"));
        assert!(!rows.is_empty(), "{table}");
        all.extend(rows);
    }
    all
}

/// A database as version 0.7.0 left it, with documents in every state, and rows in every
/// table that refers to them.
fn database_0_7_0() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let at = "'2026-12-12T08:00:00.000Z'";
    let document = |id: &str, state: &str, reason: &str, earlier: &str| {
        format!(
            "INSERT INTO documents VALUES ('{id}', '{state}', {reason}, {earlier}, 'inbox', 'scans',
                 'a.pdf', 1, '{:064}', '/a', 1, 1, {at}, 'c', {at}, {at});",
            1
        )
    };
    raw(folder.path())
        .execute_batch(&format!(
            "{}{}{}{}
             INSERT INTO config_revisions VALUES ('c', 1, 1, 'schema = 1', 'import', 'person',
                 'local', {at});
             {}
             INSERT INTO claims VALUES ('d2', 'person', 'local', {at}, {at});
             INSERT INTO routings VALUES ('r', 'd4', 'c', 'inbox', 'both', 'Both', 'done', NULL,
                 NULL, 'person', 'local', {at}, {at});
             INSERT INTO steps (id, routing_id, position, action, destination_id, consumer, state)
                 VALUES ('s', 'r', 0, 'copy', 'one', 'takes', 'published');
             INSERT INTO copies VALUES ('k', 'd4', 'r', 's', 'one', '/one', 'a.pdf', 0, 'left',
                 {at}, {at});
             INSERT INTO undos (id, routing_id, document_id, queue_id, destinations, state,
                 actor_kind, actor_id, started_at)
                 VALUES ('u', 'r', 'd4', 'inbox', '[]', 'running', 'person', 'local', {at});
             INSERT INTO incidents (id, document_id, routing_id, copy_id, kind, opened_at)
                 VALUES ('i', 'd4', 'r', 'k', 'correction_needed', {at});
             INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, document_id, data)
                 VALUES ('0197a000-0000-7000-8000-000000000001', {at}, 'document.taken', 'system',
                     'intake', 'd1', '{{}}');
             PRAGMA user_version = 4;",
            include_str!("../../migrations/0001_config_and_journal.sql"),
            include_str!("../../migrations/0002_documents_and_claims.sql"),
            include_str!("../../migrations/0003_routings_steps_copies.sql"),
            include_str!("../../migrations/0004_undos_incidents.sql"),
            [
                document("d1", "queued", "NULL", "NULL"),
                document("d2", "held", "'duplicate'", "'d1'"),
                document("d3", "held", "'restored'", "NULL"),
                document("d4", "routed", "NULL", "'d2'"),
                document("d5", "routing", "NULL", "NULL"),
                document("d6", "expired", "NULL", "NULL"),
            ]
            .concat(),
        ))
        .unwrap();
    folder
}

#[test]
fn a_database_of_version_0_8_0_keeps_its_incidents_and_gets_none() {
    let folder = database_0_7_0();
    let mut connection = raw(folder.path());
    // As `Store::open` does: the fifth builds a table again.
    connection
        .pragma_update(None, "foreign_keys", false)
        .unwrap();
    migrations::run_all(&mut connection, &migrations::MIGRATIONS[..5]).unwrap();
    // What failed before has no incident.
    connection
        .execute_batch(
            "INSERT INTO routings VALUES ('f', 'd1', 'c', 'inbox', 'both', 'Both', 'failed',
                 'io_error', 'one', 'person', 'local', 'T', 'T');
             INSERT INTO incidents (id, document_id, routing_id, kind, opened_at)
                 VALUES ('j', 'd4', 'r', 'undo_incomplete', 'T');",
        )
        .unwrap();
    drop(connection);
    let before = all_rows(folder.path());
    let store = Store::open(folder.path()).unwrap();
    assert_eq!(all_rows(folder.path()), before);
    let open = store.open_incidents().unwrap().into_iter();
    let kinds: Vec<_> = open.map(|incident| incident.kind).collect();
    let expected = [IncidentKind::CorrectionNeeded, IncidentKind::UndoIncomplete];
    assert_eq!(kinds, expected);

    // At most one of each kind without document.
    let open = |id: &str, kind: &str| {
        raw(folder.path()).execute(
            "INSERT INTO incidents (id, kind, opened_at) VALUES (?1, ?2, 'T')",
            [id, kind],
        )
    };
    open("k", "snapshot_failed").unwrap();
    assert!(open("l", "snapshot_failed").is_err());
    let close = "UPDATE incidents SET closed_at = 'T', closed_actor_kind = 'system',
             closed_actor_id = 'jobs' WHERE id = 'k'";
    raw(folder.path()).execute(close, []).unwrap();
    open("l", "snapshot_failed").unwrap();
}

/// The incidents that were open before the emails existed send none, whatever is set later.
#[test]
fn a_database_of_version_0_9_0_keeps_every_row_and_sends_no_email_for_what_was_open() {
    let folder = database_0_7_0();
    let mut connection = raw(folder.path());
    connection
        .pragma_update(None, "foreign_keys", false)
        .unwrap();
    migrations::run_all(&mut connection, &migrations::MIGRATIONS[..9]).unwrap();
    connection
        .execute_batch(
            "INSERT INTO incidents (id, kind, opened_at) VALUES ('n', 'snapshot_failed', 'T');
             INSERT INTO incidents (id, document_id, routing_id, kind, opened_at)
                 VALUES ('j', 'd4', 'r', 'undo_incomplete', 'T');",
        )
        .unwrap();
    drop(connection);
    let before = all_rows(folder.path());
    let store = Store::open(folder.path()).unwrap();
    assert_eq!(all_rows(folder.path()), before);
    let count = |sql: &str| -> i64 {
        let database = raw(folder.path());
        database.pragma_update(None, "foreign_keys", true).unwrap();
        database.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(count("SELECT COUNT(*) FROM outbox"), 0);
    assert_eq!(count("SELECT COUNT(*) FROM mail_password"), 0);
    assert!(!store.has_mail_password().unwrap());
    assert_eq!(store.mail_backlog().unwrap(), None);
    // Its configuration has no mail server, and stays as it was written.
    let active = store.active().unwrap().unwrap();
    assert_eq!(active.toml, "schema = 1");
    assert_eq!(active.config.as_ref().unwrap().smtp, None);

    // A mail server now, with every kind chosen: what is open stays without email.
    let text = "schema = 1\n[smtp]\nhost = \"mail.example.org\"\n\
                sender = \"pointsman@example.org\"\nrecipient = \"admin@example.org\"\n\
                [alerts]\nkinds = [\"snapshot_failed\", \"undo_incomplete\", \
                \"correction_needed\"]\n";
    store
        .activate_revision(text, Source::Import, None, &local())
        .unwrap();
    let failed = SnapshotOutcome::Failed(SnapshotFailure::IoError);
    store.record_snapshot(failed, Timestamp::now()).unwrap();
    assert_eq!(store.open_incidents().unwrap().len(), 3);
    assert_eq!(count("SELECT COUNT(*) FROM outbox"), 0);

    // The next incident has its email, which goes with the incident when it is deleted.
    let written = SnapshotOutcome::Written {
        documents: 0,
        seconds: 1,
    };
    store.record_snapshot(written, Timestamp::now()).unwrap();
    store.record_snapshot(failed, Timestamp::now()).unwrap();
    assert_eq!(
        count("SELECT COUNT(*) FROM outbox WHERE kind = 'snapshot_failed'"),
        1
    );
    assert_eq!(
        count("SELECT COUNT(*) FROM outbox WHERE incident_id = 'n'"),
        0
    );
    let database = raw(folder.path());
    database.pragma_update(None, "foreign_keys", true).unwrap();
    let deleted = database
        .execute("DELETE FROM incidents WHERE kind = 'snapshot_failed'", [])
        .unwrap();
    assert_eq!(deleted, 2);
    assert_eq!(count("SELECT COUNT(*) FROM outbox"), 0);
}

/// No digest leaves for a digest time before the upgrade.
#[test]
fn the_upgrade_handles_every_digest_time_before_it() {
    let (folder, store, _waiting) = with_documents(2);
    drop(store);
    // As the version before left it: no table of the digests yet.
    let database = raw(folder.path());
    database.execute_batch("DROP TABLE digests").unwrap();
    database.pragma_update(None, "user_version", 11).unwrap();
    drop(database);

    let before = Timestamp::now();
    let store = Store::open(folder.path()).unwrap();
    type State = (String, Option<String>, Option<String>);
    let (handled_at, last_failure, failed_at): State = raw(folder.path())
        .query_row(
            "SELECT handled_at, last_failure, failed_at FROM digests",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((last_failure, failed_at), (None, None));
    // In the format of the stored times, which the later marks are compared with.
    let handled: Timestamp = handled_at.parse().unwrap();
    assert_eq!(stored_time(handled), handled_at);
    let second = SignedDuration::from_secs(1);
    assert!(handled > before - second && handled <= Timestamp::now());
    assert_eq!(store.mail_backlog().unwrap(), None);
    // Only a digest time after the upgrade is due.
    assert!(!store.is_digest_due(before - second).unwrap());
    assert!(!store.is_digest_due(handled).unwrap());
    assert!(store.is_digest_due(handled + second).unwrap());
}

/// The email about new documents tells of what arrives after the upgrade only.
#[test]
fn the_documents_that_waited_before_the_upgrade_are_never_announced() {
    let (folder, store, _waiting) = with_documents(2);
    drop(store);
    // As the version before left it: no table of the arrivals yet.
    let database = raw(folder.path());
    let dropped = "DROP TABLE arrivals; DROP TABLE digests";
    database.execute_batch(dropped).unwrap();
    database.pragma_update(None, "user_version", 10).unwrap();
    drop(database);

    let store = Store::open(folder.path()).unwrap();
    type State = (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let (noted_at, sent_at, announced_after, last_failure): State = raw(folder.path())
        .query_row(
            "SELECT noted_at, sent_at, announced_after, last_failure FROM arrivals",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!((noted_at, sent_at, last_failure), (None, None, None));
    // The mark is the last document of before: none is past it.
    assert!(announced_after.is_some());
    assert_eq!(
        count_where(
            folder.path(),
            "documents, arrivals, journal_events AS taken
             WHERE taken.document_id = documents.id AND taken.id > announced_after"
        ),
        0
    );

    // Nothing is due, whatever notes an arrival: none of the two documents is new.
    assert_eq!(store.due_arrival(Some(60)).unwrap(), None);
    store.note_arrival(true).unwrap();
    assert_eq!(store.due_arrival(Some(60)).unwrap(), None);
    assert!(!store.is_arrival_noted().unwrap());
    // A document that arrives now is new, and the email counts the three that wait.
    add_document(&store, "scan.pdf", b"x");
    store.note_arrival(true).unwrap();
    let due = store.due_arrival(Some(60)).unwrap().unwrap();
    assert_eq!(due.waiting, 3);
    // Asking changes nothing: the email is due until it left.
    assert!(store.is_arrival_noted().unwrap());
}

fn count_where(folder: &Path, from: &str) -> i64 {
    raw(folder)
        .query_row(&format!("SELECT COUNT(*) FROM {from}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn a_database_of_version_0_7_0_keeps_every_row() {
    let folder = database_0_7_0();
    let before = all_rows(folder.path());
    let store = Store::open(folder.path()).unwrap();
    assert_eq!(all_rows(folder.path()), before);
    let database = raw(folder.path());
    let broken = database.query_row("PRAGMA foreign_key_check", [], |_| Ok(()));
    assert!(broken.optional().unwrap().is_none());
    // The references still lead to the table of this name.
    let references: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE sql LIKE '%documents_new%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(references, 0);
    let missing = database.execute(
        "INSERT INTO claims VALUES ('missing', 'person', 'local', '', '')",
        [],
    );
    assert!(missing.is_err());

    let person = PersonActor::local();
    for id in ["d1", "d2", "d3"] {
        let discarded = store.discard_document(id, &HashMap::new(), &[], &person);
        assert!(discarded.unwrap().is_some(), "{id}");
    }
    for id in ["d4", "d5", "d6"] {
        let discarded = store.discard_document(id, &HashMap::new(), &[], &person);
        assert!(discarded.unwrap().is_none(), "{id}");
    }
}

#[test]
fn a_database_of_an_earlier_version_keeps_its_rows_and_moves_its_documents() {
    // 0.8.0 had five migrations, and the last state without moves seven.
    for version in [5, 7] {
        let folder = database_0_7_0();
        let mut connection = raw(folder.path());
        connection
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        migrations::run_all(&mut connection, &migrations::MIGRATIONS[..version]).unwrap();
        drop(connection);
        let before = all_rows(folder.path());
        let store = Store::open(folder.path()).unwrap();
        assert_eq!(all_rows(folder.path()), before);
        assert_eq!(count(folder.path(), "moves"), 0);

        let text = "schema = 1
[[queue]]
id = \"inbox\"
label = \"Inbox\"
[[queue]]
id = \"mail\"
label = \"Mail\"
[[entry]]
id = \"open-mail\"
queue = \"inbox\"
label = \"It is mail\"
description = \"Opens the mail\"
opens = \"mail\"";
        // As it is, it would leave out the destination of an undo that runs.
        raw(folder.path())
            .execute("UPDATE undos SET state = 'done', ended_at = 'T'", [])
            .unwrap();
        store
            .activate_revision(text, Source::Import, None, &local())
            .unwrap();
        let revision = store.active().unwrap().unwrap();
        let active = (revision.number, revision.config.as_ref().unwrap());
        let person = PersonActor::local();
        for (id, expected) in [
            ("d1", Moving::Done),
            ("d2", Moving::Done),
            ("d3", Moving::Done),
            ("d4", Moving::OutOfDate),
            ("d5", Moving::OutOfDate),
            ("d6", Moving::OutOfDate),
        ] {
            let moving = store.move_document(id, "open-mail", active, &person);
            assert_eq!(moving.unwrap(), expected, "{id}");
        }
        assert_eq!(count(folder.path(), "moves"), 3);
        let broken = raw(folder.path()).query_row("PRAGMA foreign_key_check", [], |_| Ok(()));
        assert!(broken.optional().unwrap().is_none());
    }
}

/// With a copy in every state, of documents that are routed and one that still waits.
#[test]
fn the_copies_of_an_earlier_version_keep_their_place() {
    const CONFIG: &str = "schema = 1
[[destination]]
id = \"one\"
path = \"/one\"
[[queue]]
id = \"inbox\"
label = \"Inbox\"
[[entry]]
id = \"a\"
queue = \"inbox\"
label = \"A\"
description = \"To one\"
route = [{ copy = \"one\" }, { release = true }]";
    for version in [5, 7, 8] {
        let folder = database_0_7_0();
        let mut connection = raw(folder.path());
        connection
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        migrations::run_all(&mut connection, &migrations::MIGRATIONS[..version]).unwrap();
        for (number, state) in ["present", "gone", "changed", "left", "removed"]
            .iter()
            .enumerate()
        {
            connection
                .execute_batch(&format!(
                    "INSERT INTO routings VALUES ('r{number}', 'd1', 'c', 'inbox', 'a', 'A',
                         'failed', 'io_error', 'one', 'person', 'local', 'T{number}', 'T');
                     INSERT INTO steps (id, routing_id, position, action, destination_id,
                         destination_path, consumer, final_name, state)
                         VALUES ('s{number}', 'r{number}', 0, 'copy', 'one', '/one', 'takes',
                         'a.pdf', 'published');
                     INSERT INTO copies VALUES ('k{number}', 'd1', 'r{number}', 's{number}',
                         'one', '/one', 'a.pdf', 0, '{state}', 'T{number}', 'T{number}');"
                ))
                .unwrap();
        }
        let close = "UPDATE undos SET state = 'done', ended_at = 'T'";
        connection.execute_batch(close).unwrap();
        drop(connection);
        let before = all_rows(folder.path());
        let store = Store::open(folder.path()).unwrap();
        assert_eq!(all_rows(folder.path()), before);
        for (table, column) in [
            ("steps", "chosen_folder"),
            ("steps", "base_path"),
            ("copies", "chosen_folder"),
            ("copies", "base_path"),
            ("routings", "reason_chosen_folder"),
            ("undos", "reason_chosen_folder"),
        ] {
            let query = format!("SELECT COUNT(*) FROM {table} WHERE {column} IS NOT NULL");
            let filled: i64 = raw(folder.path())
                .query_row(&query, [], |row| row.get(0))
                .unwrap();
            assert_eq!(filled, 0, "{table}.{column}");
        }
        let copies = store.copies("d1").unwrap();
        assert!(copies.iter().all(|copy| copy.spot().folder.is_none()));
        assert!(store.recent_folders("one").unwrap().is_empty());

        // The copy that it has counts, so nothing is delivered twice.
        let activated = store.activate_revision(CONFIG, Source::Import, None, &local());
        activated.unwrap();
        let active = store.active().unwrap().unwrap();
        let person = PersonActor::local();
        let choice = crate::store::Choice {
            routing_id: "new",
            document_id: "d1",
            entry_id: "a",
            decisions: &Default::default(),
            person: &person,
            chosen_at: Timestamp::now(),
            unconfirmed: &[],
            apart: &Default::default(),
        };
        let config = active.config.as_ref().unwrap();
        let begun = store.begin_routing(&choice, active.number, config).unwrap();
        let Beginning::Begun(begun) = begun else {
            panic!("not begun");
        };
        assert_eq!(begun.steps[0].state, StepState::Skipped);
    }
}

#[test]
fn a_document_has_one_present_copy_in_each_folder() {
    let folder = database_0_7_0();
    let _store = Store::open(folder.path()).unwrap();
    let database = raw(folder.path());
    let add = |id: &str, chosen: &str| {
        database.execute_batch(&format!(
            "INSERT INTO steps (id, routing_id, position, action, destination_id, state)
                 VALUES ('s{id}', 'r', {id}, 'copy', 'two', 'published');
             INSERT INTO copies VALUES ('k{id}', 'd4', 'r', 's{id}', 'two', '/two', 'a.pdf', 0,
                 'present', 'T', 'T', {chosen});"
        ))
    };
    add("1", "NULL, NULL").unwrap();
    assert!(add("2", "NULL, NULL").is_err());
    add("3", "'/two', 'a'").unwrap();
    add("4", "'/two', 'b'").unwrap();
    assert!(add("5", "'/two', 'a'").is_err());
    // Neither an empty name, nor one without the other.
    for chosen in ["'/two', ''", "'/two', NULL", "NULL, 'c'"] {
        assert!(add("6", chosen).is_err(), "{chosen}");
    }
}

#[test]
fn a_migration_that_fails_leaves_the_database_as_it_was() {
    let folder = database_0_7_0();
    raw(folder.path())
        .execute_batch(
            "PRAGMA foreign_keys = OFF;
             UPDATE documents SET duplicate_of = 'missing' WHERE id = 'd2'",
        )
        .unwrap();
    let before = all_rows(folder.path());
    let unchanged = || {
        let version: i64 = raw(folder.path())
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 4);
        assert_eq!(all_rows(folder.path()), before);
        assert!(
            raw(folder.path())
                .prepare("SELECT * FROM discards")
                .is_err()
        );
    };
    let error = Store::open(folder.path()).err().unwrap();
    assert!(
        matches!(error, Error::Migration { version: 5, .. }),
        "{error}"
    );
    unchanged();

    let mut migrations = migrations::MIGRATIONS.to_vec();
    let broken = format!("{}; SELECT * FROM nothing;", migrations[4]);
    migrations[4] = &broken;
    let mut connection = raw(folder.path());
    let error = migrations::run_all(&mut connection, &migrations);
    assert!(matches!(error, Err(Error::Migration { version: 5, .. })));
    drop(connection);
    unchanged();
}

#[test]
fn an_earlier_document_that_is_discarded_is_named_last() {
    let (_folder, store, ids) = with_documents(1);
    let person = PersonActor::local();
    let discard = |id: &str| {
        let discarded = store.discard_document(id, &HashMap::new(), &[], &person);
        discarded.unwrap().unwrap()
    };
    let named = |id: &str| match store.find_document(id).unwrap() {
        Some(Place::InQueue(Document {
            hold: Some(Hold::Duplicate(duplicate)),
            ..
        })) => (duplicate.earlier_id, duplicate.earlier_discard_id),
        other => panic!("{other:?}"),
    };
    let second = add_duplicate(&store, "copy.pdf", b"x", &ids[0]);
    discard(&second);
    // The latest one is discarded, and the one before it is not.
    let third = add_duplicate(&store, "copy.pdf", b"x", &ids[0]);
    assert_eq!(named(&third), (ids[0].clone(), None));
    let first_discard = discard(&ids[0]);
    let expected = (ids[0].clone(), Some(first_discard.clone()));
    assert_eq!(named(&third), expected);

    // Once another one is routed, it counts more.
    let last = add_duplicate(&store, "copy.pdf", b"x", &ids[0]);
    assert_eq!(named(&last), (third.clone(), None));
    let discarded = discard(&third);
    assert_eq!(named(&last), (third, Some(discarded)));
    let returned = store.return_document(&first_discard, "inbox", 1, &person);
    assert_eq!(returned.unwrap(), Return::Done);
    leave_queue(store.data_folder(), &ids[0]);
    assert_eq!(named(&last), (ids[0].clone(), None));
}

#[test]
fn a_discarded_document_counts_nowhere_and_keeps_no_queue() {
    let (folder, store, ids) = with_documents(2);
    let person = PersonActor::local();
    assert!(store.claim(&ids[0], person.actor()).unwrap());
    for id in &ids {
        let discarded = store.discard_document(id, &HashMap::new(), &[], &person);
        let discard_id = discarded.unwrap().unwrap();
        let queue_id = "inbox".to_owned();
        let place = Place::Discarded {
            queue_id,
            discard_id,
        };
        assert_eq!(store.find_document(id).unwrap(), Some(place));
        // Twice changes nothing.
        let again = store.discard_document(id, &HashMap::new(), &[], &person);
        assert_eq!(again.unwrap(), None);
    }
    assert!(store.waiting().unwrap().is_empty());
    assert!(store.documents("inbox").unwrap().is_empty());
    assert_eq!(count(folder.path(), "claims"), 0);
    store
        .activate_revision(MINIMAL, Source::Import, None, &local())
        .unwrap();
}

#[test]
fn the_history_has_routings_and_discards_in_one_order() {
    let (folder, store, ids) = with_documents(3);
    let person = PersonActor::local();
    for id in &ids {
        store
            .discard_document(id, &HashMap::new(), &[], &person)
            .unwrap();
    }
    let revision = store.active().unwrap().unwrap().id.clone();
    let mut data = String::new();
    for number in 1..=3 {
        data += &format!(
            "INSERT INTO routings VALUES ('r{number}', '{}', '{revision}', 'inbox', 'both', 'Both',
                 'failed', NULL, NULL, 'person', 'local', '2026-12-12T08:0{number}:00.000Z', NULL, NULL);
             UPDATE discards SET discarded_at = '2026-12-12T08:0{number}:00.000Z',
                 id = '{}{number}' WHERE document_id = '{}';",
            ids[number - 1],
            if number == 2 { "a" } else { "z" },
            ids[number - 1],
        );
    }
    raw(folder.path()).execute_batch(&data).unwrap();
    // At the same time, the id decides.
    let order = ["z3", "r3", "r2", "a2", "z1", "r1"];
    let listed = |before: Option<&str>, limit| -> Vec<String> {
        let items = store.history(before, limit).unwrap().into_iter();
        items.map(|item| item.id().to_owned()).collect()
    };
    assert_eq!(listed(None, 10), order);
    for (place, id) in order.iter().enumerate() {
        assert_eq!(listed(Some(id), 10), order[place + 1..]);
        assert_eq!(listed(None, place), order[..place]);
    }
    assert_eq!(listed(Some("r2"), 1), ["a2"]);
    assert!(listed(Some("unknown"), 10).is_empty());
}

const WITH_QUEUE: &str = "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";

/// A store with the queue `inbox` and this many documents in it, oldest first.
fn with_documents(number: usize) -> (TempDir, Store, Vec<String>) {
    let (folder, store) = open();
    store
        .activate_revision(WITH_QUEUE, Source::Import, None, &local())
        .unwrap();
    let ids = (0..number).map(|_| add_document(&store, "scan.pdf", b"x"));
    let ids = ids.collect();
    (folder, store, ids)
}

/// Adds a document to the queue `inbox` of the active revision, with its file and a
/// fingerprint of its own, whatever the content.
pub fn add_document(store: &Store, name: &str, content: &[u8]) -> String {
    let id = store.new_document_id().unwrap();
    let fingerprint = format!("{:0>64}", id.replace('-', ""));
    take(store, &id, name, content, &fingerprint);
    id
}

/// Adds a document whose fingerprint is the one of its content, as intake does.
pub fn add_file(store: &Store, name: &str, content: &[u8]) -> String {
    let id = store.new_document_id().unwrap();
    let mut hash = Sha256::new();
    hash.update(content);
    take(store, &id, name, content, &hex(&hash));
    id
}

/// Adds a document as `add_document` does, with the fingerprint of another one.
pub fn add_duplicate(store: &Store, name: &str, content: &[u8], of: &str) -> String {
    let id = store.new_document_id().unwrap();
    let fingerprint: String = raw(store.data_folder())
        .query_row(
            "SELECT fingerprint FROM documents WHERE id = ?1",
            [of],
            |row| row.get(0),
        )
        .unwrap();
    take(store, &id, name, content, &fingerprint);
    id
}

fn take(store: &Store, id: &str, name: &str, content: &[u8], fingerprint: &str) {
    fs::create_dir_all(store.documents_folder()).unwrap();
    fs::write(store.documents_folder().join(id), content).unwrap();
    let document = NewDocument {
        id,
        revision: store.active().unwrap().unwrap().number,
        input_id: "scans",
        queue_id: "inbox",
        original_name: name,
        source_path: "/nas/scans/file",
        source: SourceVersion {
            size: content.len() as u64,
            modified_ns: 1,
        },
        fingerprint,
    };
    assert_eq!(store.take_document(&document).unwrap(), Taking::Taken);
}

fn state(folder: &Path, id: &str) -> String {
    raw(folder)
        .query_row("SELECT state FROM documents WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn a_duplicate_is_held_in_its_place_in_the_queue() {
    let (folder, store, ids) = with_documents(1);
    let second = add_duplicate(&store, "copy.pdf", b"x", &ids[0]);
    let third = add_duplicate(&store, "copy.pdf", b"x", &ids[0]);
    let last = add_document(&store, "other.pdf", b"y");

    let documents = store.documents("inbox").unwrap();
    let held = |earlier: &String, name: &str| {
        Some(Hold::Duplicate(Duplicate {
            earlier_id: earlier.clone(),
            earlier_name: name.to_owned(),
            earlier_queue_id: Some("inbox".to_owned()),
            earlier_discard_id: None,
        }))
    };
    let listed: Vec<_> = documents
        .iter()
        .map(|document| (&document.id, document.hold.clone()))
        .collect();
    // The third one names the latest before it.
    let expected = [
        (&ids[0], None),
        (&second, held(&ids[0], "scan.pdf")),
        (&third, held(&second, "copy.pdf")),
        (&last, None),
    ];
    assert_eq!(listed, expected);
    let waiting = &store.waiting().unwrap()["inbox"];
    assert_eq!((waiting.count, waiting.held), (4, 2));

    // Claimed, skipped and opened like the others, and still held.
    let person = PersonActor::local();
    for (current, next) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        let current = &documents[current];
        assert!(store.claim(&current.id, person.actor()).unwrap());
        let found = store.skip(current, "inbox", person.actor()).unwrap();
        assert_eq!(found.as_ref(), Some(&documents[next].id));
    }
    leave_queue(folder.path(), &ids[0]);
    let opened = store.open_oldest("inbox", person.actor()).unwrap().unwrap();
    assert_eq!(opened.id, second);
    let Some(Hold::Duplicate(duplicate)) = opened.hold else {
        panic!("not held as a duplicate");
    };
    assert_eq!(duplicate.earlier_queue_id, None);
    drop(store);
    Store::open(folder.path()).unwrap();
    for id in [&second, &third] {
        assert_eq!(state(folder.path(), id), "held");
    }
}

#[test]
fn a_held_document_without_its_second_event_is_not_stored() {
    let (folder, store, ids) = with_documents(1);
    raw(folder.path())
        .execute_batch(
            "CREATE TRIGGER broken BEFORE INSERT ON journal_events WHEN NEW.kind = 'document.held'
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    let events = count(folder.path(), "journal_events");
    let id = store.new_document_id().unwrap();
    let fingerprint = format!("{:0>64}", ids[0].replace('-', ""));
    let result = store.take_document(&NewDocument {
        id: &id,
        revision: 1,
        input_id: "scans",
        queue_id: "inbox",
        original_name: "a",
        source_path: "/nas/a",
        source: SourceVersion {
            size: 1,
            modified_ns: 1,
        },
        fingerprint: &fingerprint,
    });
    assert!(result.is_err());
    assert_eq!(count(folder.path(), "documents"), 1);
    assert_eq!(count(folder.path(), "journal_events"), events);
}

#[test]
fn looking_for_the_earlier_documents_of_a_source_reads_no_whole_table() {
    let (folder, store, _) = with_documents(1);
    let source = SourceVersion {
        size: 1,
        modified_ns: 1,
    };
    let path = "/nas/scans/file";
    let since = Some(Timestamp::now());
    assert_eq!(
        store.earlier_documents(path, source, since).unwrap().len(),
        1
    );
    let plan: Vec<String> = raw(folder.path())
        .prepare(&format!("EXPLAIN QUERY PLAN {EARLIER_DOCUMENTS}"))
        .unwrap()
        .query_map(params![path, 1, 1, "2026"], |row| row.get("detail"))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for index in ["documents_source_pending", "documents_source_deleted"] {
        assert!(plan.iter().any(|step| step.contains(index)), "{plan:?}");
    }
}

#[test]
fn a_document_without_its_event_is_not_stored() {
    let (folder, store, _) = with_documents(0);
    raw(folder.path())
        .execute_batch(
            "CREATE TRIGGER broken BEFORE INSERT ON journal_events
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    let id = store.new_document_id().unwrap();
    let result = store.take_document(&NewDocument {
        id: &id,
        revision: 1,
        input_id: "scans",
        queue_id: "inbox",
        original_name: "a",
        source_path: "/nas/a",
        source: SourceVersion {
            size: 1,
            modified_ns: 1,
        },
        fingerprint: &"0".repeat(64),
    });
    assert!(result.is_err());
    assert_eq!(count(folder.path(), "documents"), 0);
}

#[test]
fn a_queue_that_holds_documents_cannot_be_removed_or_renamed() {
    let (folder, store, ids) = with_documents(2);
    for text in [MINIMAL.to_owned(), WITH_QUEUE.replace("inbox", "other")] {
        for (source, base) in [(Source::Import, Some(1)), (Source::Cli, None)] {
            let refused = store.activate_revision(&text, source, base, &local());
            let Err(ActivationError::Refused(findings)) = refused else {
                panic!("accepted");
            };
            assert_eq!(findings.len(), 1);
            assert_eq!(findings[0].code, Code::StateInUse);
            let args = [("kind", "queue"), ("id", "inbox"), ("count", "2")];
            assert_eq!(
                findings[0].args,
                args.map(|(name, value)| (name, value.to_owned()))
            );
        }
    }
    assert_eq!(count(folder.path(), "config_revisions"), 1);

    let relabelled = WITH_QUEUE.replace("Inbox", "Mail");
    store
        .activate_revision(&relabelled, Source::Import, None, &local())
        .unwrap();
    for id in &ids {
        leave_queue(folder.path(), id);
    }
    store
        .activate_revision(MINIMAL, Source::Import, None, &local())
        .unwrap();
}

/// What a routing will do to a document.
pub fn leave_queue(folder: &Path, id: &str) {
    raw(folder)
        .execute("UPDATE documents SET state = 'routed' WHERE id = ?1", [id])
        .unwrap();
}

/// Lets somebody else claim a document.
fn claim_for_other(folder: &Path, id: &str, expires_at: Timestamp) {
    raw(folder)
        .execute(
            "INSERT INTO claims VALUES (?1, 'person', 'other', ?2, ?2)",
            [id, &stored_time(expires_at)],
        )
        .unwrap();
}

fn claim_times(folder: &Path, id: &str) -> Option<(Timestamp, Timestamp)> {
    raw(folder)
        .query_row(
            "SELECT taken_at, expires_at FROM claims WHERE document_id = ?1",
            [id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
        .unwrap()
        .map(|(taken, expires)| (taken.parse().unwrap(), expires.parse().unwrap()))
}

#[test]
fn a_claim_lasts_five_minutes_from_its_last_renewal() {
    let (folder, store, ids) = with_documents(1);
    let person = PersonActor::local();
    let id = &ids[0];
    let start: Timestamp = "2026-12-12T08:00:00Z".parse().unwrap();
    let minutes = |count: u64| Duration::from_secs(60 * count);
    let claim = |at| store.claim_at(id, person.actor(), at).unwrap();

    assert!(claim(start));
    assert_eq!(
        claim_times(folder.path(), id),
        Some((start, start + minutes(5)))
    );
    let renewed = start + minutes(4);
    assert!(claim(renewed));
    assert_eq!(
        claim_times(folder.path(), id),
        Some((start, renewed + minutes(5)))
    );
    // Left, and opened again later: the triage of the document starts again.
    let reopened = start + minutes(30);
    assert!(claim(reopened));
    assert_eq!(
        claim_times(folder.path(), id),
        Some((reopened, reopened + minutes(5)))
    );
}

#[test]
fn the_oldest_document_that_nobody_else_holds_is_opened() {
    let (folder, store, ids) = with_documents(3);
    let person = PersonActor::local();
    let now = Timestamp::now();
    let open = |at| {
        let document = store.open_oldest_at("inbox", person.actor(), at).unwrap();
        document.map(|document| document.id)
    };
    assert_eq!(open(now).as_ref(), Some(&ids[0]));
    assert_eq!(open(now).as_ref(), Some(&ids[0]), "held by the same person");
    assert!(claim_times(folder.path(), &ids[0]).is_some());
    assert_eq!(store.open_oldest("empty", person.actor()).unwrap(), None);

    raw(folder.path())
        .execute("DELETE FROM claims", [])
        .unwrap();
    claim_for_other(folder.path(), &ids[0], now + LEASE);
    assert_eq!(open(now).as_ref(), Some(&ids[1]));
    assert!(!store.claim_at(&ids[0], person.actor(), now).unwrap());
    assert_eq!(open(now + LEASE).as_ref(), Some(&ids[0]), "expired");
}

#[test]
fn skipping_releases_the_claim_and_wraps_to_the_oldest() {
    let (folder, store, ids) = with_documents(4);
    let person = PersonActor::local();
    let now = Timestamp::now();
    claim_for_other(folder.path(), &ids[1], now + LEASE);
    let documents = store.documents("inbox").unwrap();
    for (current, next) in [(0, 2), (2, 3), (3, 0)] {
        assert!(store.claim(&ids[current], person.actor()).unwrap());
        let found = store
            .skip(&documents[current], "inbox", person.actor())
            .unwrap();
        assert_eq!(found.as_ref(), Some(&ids[next]));
        assert_eq!(claim_times(folder.path(), &ids[current]), None);
    }
    // Somebody else's claim stays.
    store.skip(&documents[1], "inbox", person.actor()).unwrap();
    assert!(claim_times(folder.path(), &ids[1]).is_some());

    for id in &ids[1..] {
        leave_queue(folder.path(), id);
    }
    let found = store.skip(&documents[0], "inbox", person.actor()).unwrap();
    assert_eq!(found.as_ref(), Some(&ids[0]), "the only one");
    leave_queue(folder.path(), &ids[0]);
    assert_eq!(
        store.skip(&documents[0], "inbox", person.actor()).unwrap(),
        None
    );
}

#[test]
fn only_the_documents_in_a_queue_are_counted_and_listed() {
    let (folder, store, ids) = with_documents(3);
    leave_queue(folder.path(), &ids[0]);
    let waiting = &store.waiting().unwrap()["inbox"];
    assert_eq!(waiting.count, 2);
    let documents = store.documents("inbox").unwrap();
    let listed: Vec<_> = documents.iter().map(|document| &document.id).collect();
    assert_eq!(listed, [&ids[1], &ids[2]]);
    assert_eq!(waiting.oldest, documents[0].taken_at.parse().ok());

    let find = |id: &str| store.find_document(id).unwrap();
    assert_eq!(find(&ids[0]), Some(Place::Left("inbox".to_owned())));
    assert_eq!(find(&ids[1]), Some(Place::InQueue(documents[0].clone())));
    assert_eq!(find("unknown"), None);
}
