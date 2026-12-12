use tempfile::TempDir;

use super::*;
use crate::auth::PersonActor;

pub const MINIMAL: &str = "schema = 1\n";

/// Changes the database behind the back of the store.
pub fn raw(folder: &Path) -> Connection {
    Connection::open(folder.join(DATABASE_FILE)).unwrap()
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
    assert_eq!(version(), 1);

    let store = Store::open(folder.path()).unwrap();
    store
        .activate_revision(MINIMAL, Source::Import, Some(0), &local())
        .unwrap();
    drop(store);
    let store = Store::open(folder.path()).unwrap();
    assert_eq!(version(), 1);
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
        .pragma_update(None, "user_version", 2)
        .unwrap();
    let error = Store::open(folder.path()).err().unwrap();
    assert!(
        matches!(
            error,
            Error::NewerDatabase {
                found: 2,
                supported: 1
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
