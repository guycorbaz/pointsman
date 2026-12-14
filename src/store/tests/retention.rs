//! What is kept, and until when.

use super::*;

/// The end of every routing and discard of `aged`.
const END: &str = "2026-01-01T12:00:00.000Z";

fn end() -> Timestamp {
    END.parse().unwrap()
}

/// What the purges of the active revision decide by, at this time.
fn rule(store: &Store, now: Timestamp) -> Rule {
    let revision = store.active().unwrap().unwrap();
    Rule {
        revision: revision.number,
        retention: revision.retention().unwrap(),
        now,
        is_checked: true,
    }
}

/// A routed document `r` with its routing, and a discarded document `d`.
fn aged() -> (TempDir, Store) {
    let (folder, store) = open();
    store
        .activate_confirmed(
            "schema = 1\nstore.purge = true\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"",
            Source::Import,
            None,
            &local(),
        )
        .unwrap();
    let document = |id: &str, state: &str, number: u32| {
        format!(
            "INSERT INTO documents VALUES ('{id}', '{state}', NULL, NULL, 'inbox', 'scans', 'a',
                 1, '{number:064}', '/a', 1, 1, NULL, (SELECT id FROM config_revisions), '{END}',
                 '{END}');"
        )
    };
    raw(folder.path())
        .execute_batch(&format!(
            "{}{}
             INSERT INTO routings VALUES ('first', 'r', (SELECT id FROM config_revisions), 'inbox',
                 'a', 'A', 'failed', 'io_error', NULL, 'person', 'local',
                 '2025-01-01T12:00:00.000Z', '2025-01-01T12:00:00.000Z', NULL);
             INSERT INTO routings VALUES ('last', 'r', (SELECT id FROM config_revisions), 'inbox',
                 'a', 'A', 'done', NULL, NULL, 'person', 'local', '{END}', '{END}',
                 NULL);
             INSERT INTO steps (id, routing_id, position, action, destination_id, consumer, state)
                 VALUES ('step', 'last', 0, 'copy', 'one', 'takes', 'published');
             INSERT INTO discards (id, document_id, queue_id, actor_kind, actor_id, discarded_at)
                 VALUES ('discard', 'd', 'inbox', 'person', 'local', '{END}');
             INSERT INTO fingerprints VALUES ('{:064}', '{END}'), ('{:064}', '{END}');",
            document("r", "routed", 1),
            document("d", "discarded", 2),
            1,
            2,
        ))
        .unwrap();
    (folder, store)
}

fn days(number: i64) -> SignedDuration {
    SignedDuration::from_hours(24 * number)
}

#[test]
fn each_period_ends_to_the_millisecond() {
    let (folder, store) = aged();
    let moment = SignedDuration::from_millis(1);
    let before = rule(&store, end() + days(90) - moment);
    assert!(store.due_originals(&before).unwrap().is_empty());
    for id in ["r", "d"] {
        assert!(!store.expire_original(id, &before).unwrap());
        let (_, _, original) = store.original(id).unwrap().unwrap();
        assert_eq!(original, Original::Since(end()));
        assert_eq!(original.end(90), Some(end() + days(90)));
    }
    let over = rule(&store, end() + days(90));
    assert_eq!(store.due_originals(&over).unwrap(), ["d", "r"]);
    for id in ["r", "d"] {
        assert!(store.expire_original(id, &over).unwrap());
        assert!(!store.expire_original(id, &over).unwrap());
        assert_eq!(state(folder.path(), id), "expired");
    }

    let before = rule(&store, end() + days(365) - moment);
    assert_eq!(store.purge_fingerprints(&before).unwrap(), 0);
    let over = rule(&store, end() + days(365));
    assert_eq!(store.purge_fingerprints(&over).unwrap(), 2);
}

#[test]
fn the_history_of_a_document_ends_to_the_millisecond() {
    let (folder, store) = aged();
    let of_document = |id: &str, document: &str, at: &str| {
        let sql = "INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, document_id,
                       data) VALUES (?1, ?2, 'document.taken', 'system', 'intake', ?3, '{}')";
        raw(folder.path()).execute(sql, [id, at, document]).unwrap();
    };
    of_document("1", "r", "2020-01-01T00:00:00.000Z");
    of_document("2", "r", END);
    // The time of this one cannot be read.
    of_document("3", "d", "some day");
    let expired = rule(&store, end() + days(90));
    for id in ["r", "d"] {
        assert!(store.expire_original(id, &expired).unwrap());
    }
    let before = rule(&store, end() + days(365) - SignedDuration::from_millis(1));
    assert!(store.old_documents(&before).unwrap().is_empty());
    assert_eq!(store.forget_document("r", &before).unwrap(), 0);
    let over = rule(&store, end() + days(365));
    assert_eq!(store.old_documents(&over).unwrap(), ["r"]);

    // A file that nothing else leads to keeps its document.
    fs::create_dir_all(store.documents_folder()).unwrap();
    let file = store.documents_folder().join("r");
    fs::write(&file, b"x").unwrap();
    assert_eq!(store.forget_document("r", &over).unwrap(), 0);
    fs::remove_file(&file).unwrap();
    assert_eq!(store.forget_document("r", &over).unwrap(), 2);
    assert_eq!(store.forget_document("d", &over).unwrap(), 0);
    assert_eq!(count(folder.path(), "documents"), 1);
    assert_eq!(count(folder.path(), "routings"), 0);
}

#[test]
fn whatever_is_open_or_unclear_keeps_the_original() {
    for doubt in [
        "UPDATE documents SET state = 'queued'",
        "UPDATE documents SET state = 'held', held_reason = 'restored'",
        "UPDATE documents SET state = 'routing'",
        "UPDATE routings SET state = 'running', ended_at = NULL WHERE id = 'last'",
        "INSERT INTO undos (id, routing_id, document_id, queue_id, destinations, state, actor_kind,
             actor_id, started_at) VALUES ('u', 'last', 'r', 'inbox', '[]', 'running', 'person',
             'local', 'T')",
        "INSERT INTO undos (id, routing_id, document_id, queue_id, destinations, state, actor_kind,
             actor_id, started_at) VALUES ('u', 'last', 'r', 'inbox', '[]', 'incomplete', 'person',
             'local', 'T')",
        "UPDATE steps SET state = 'publishing'",
        "UPDATE steps SET state = 'uncertain'",
        "UPDATE steps SET state = 'removing'",
        // A time that is missing, that cannot be read, or that is still to come.
        "UPDATE routings SET ended_at = NULL",
        "UPDATE routings SET ended_at = 'yesterday' WHERE id = 'first'",
        "UPDATE documents SET state_changed_at = ''",
        "UPDATE documents SET state_changed_at = '2126-01-01T00:00:00.000Z'",
    ] {
        let (folder, store) = aged();
        raw(folder.path()).execute_batch(doubt).unwrap();
        let rule = rule(&store, end() + days(3650));
        let due = store.due_originals(&rule).unwrap();
        assert!(!due.contains(&"r".to_owned()), "{doubt}");
        assert!(!store.expire_original("r", &rule).unwrap(), "{doubt}");
    }
    for doubt in [
        "UPDATE discards SET discarded_at = ''",
        "DELETE FROM discards",
    ] {
        let (folder, store) = aged();
        raw(folder.path()).execute_batch(doubt).unwrap();
        let rule = rule(&store, end() + days(3650));
        assert_eq!(store.due_originals(&rule).unwrap(), ["r"], "{doubt}");
        assert!(!store.expire_original("d", &rule).unwrap(), "{doubt}");
    }
}

#[test]
fn a_routing_that_ended_while_the_clock_was_behind_counts_from_its_event() {
    let (folder, store) = aged();
    let now = Timestamp::now();
    let id = uuid::Uuid::new_v7(uuid::Timestamp::from_unix(
        uuid::NoContext,
        now.as_second() as u64,
        0,
    ));
    raw(folder.path())
        .execute(
            "INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, document_id, data)
             VALUES (?1, ?2, 'routing.done', 'system', 'executor', 'r', '{}')",
            [&id.to_string(), END],
        )
        .unwrap();
    let before = rule(&store, now + days(89));
    assert_eq!(store.due_originals(&before).unwrap(), ["d"]);
    let over = rule(&store, now + days(90));
    assert_eq!(store.due_originals(&over).unwrap(), ["d", "r"]);

    // The id comes later than now. It tells nothing to a clock that is right, and keeps the
    // original from one that may be behind.
    let mut early = rule(&store, now - days(1));
    assert_eq!(store.due_originals(&early).unwrap(), ["d", "r"]);
    early.is_checked = false;
    assert_eq!(store.due_originals(&early).unwrap(), ["d"]);
}

#[test]
fn the_history_of_a_document_also_waits_for_the_time_in_the_ids() {
    let (folder, store) = aged();
    let now = Timestamp::now();
    for id in ["r", "d"] {
        assert!(store.expire_original(id, &rule(&store, now)).unwrap());
    }
    raw(folder.path())
        .execute(
            "INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, document_id, data)
             VALUES (?1, ?2, 'copy.gone', 'system', 'jobs', 'r', '{}')",
            [&uuid::Uuid::now_v7().to_string(), END],
        )
        .unwrap();
    let before = rule(&store, now + days(364));
    assert_eq!(store.old_documents(&before).unwrap(), ["d"]);
    let over = rule(&store, now + days(366));
    assert_eq!(store.old_documents(&over).unwrap(), ["d", "r"]);
}

#[test]
fn only_a_clock_that_is_right_corrects_what_is_dated_later() {
    let (folder, store) = aged();
    raw(folder.path())
        .execute_batch(
            "UPDATE documents SET state_changed_at = '2126-01-01T00:00:00.000Z' WHERE id = 'r';
             UPDATE routings SET ended_at = '2126-01-01T00:00:00.000Z' WHERE id = 'last';
             UPDATE fingerprints SET last_at = '2126-01-01T00:00:00.000Z' WHERE fingerprint =
                 (SELECT fingerprint FROM documents WHERE id = 'r');",
        )
        .unwrap();
    let now = end() + days(10);
    let mut rule = rule(&store, now);
    rule.is_checked = false;
    assert_eq!(store.correct_future(&rule).unwrap(), Future::default());
    rule.is_checked = true;
    let found = Future {
        documents: 1,
        fingerprints: 1,
        events: 1,
    };
    raw(folder.path())
        .execute_batch("UPDATE journal_events SET at = '2126-01-01T00:00:00.000Z'")
        .unwrap();
    assert_eq!(store.correct_future(&rule).unwrap(), found);
    // Once: the next night they count from this one.
    rule.now = now + days(90) - SignedDuration::from_millis(1);
    let again = store.correct_future(&rule).unwrap();
    assert_eq!((again.documents, again.fingerprints), (0, 0));
    assert_eq!(store.due_originals(&rule).unwrap(), ["d"]);
    rule.now = now + days(90);
    assert_eq!(store.due_originals(&rule).unwrap(), ["d", "r"]);
    let times: Vec<_> = index(folder.path()).into_iter().map(|row| row.1).collect();
    assert_eq!(times, [stored_time(now), END.to_owned()]);
}

#[test]
fn another_active_revision_ends_every_purge() {
    let (_folder, store) = aged();
    let rule = rule(&store, end() + days(3650));
    store
        .activate_revision(&configuration(2048), Source::Import, None, &local())
        .unwrap();
    assert!(!store.expire_original("r", &rule).unwrap());
    assert_eq!(store.purge_fingerprints(&rule).unwrap(), 0);
    assert_eq!(store.forget_document("r", &rule).unwrap(), 0);
    assert_eq!(store.purge_events(&rule).unwrap(), 0);
}

#[test]
fn a_large_purge_goes_in_parts() {
    let (folder, store) = aged();
    let connection = raw(folder.path());
    let mut add = connection
        .prepare("INSERT INTO fingerprints VALUES (?1, ?2)")
        .unwrap();
    connection.execute_batch("BEGIN").unwrap();
    for number in 100..1000 {
        add.execute([&format!("{number:064}"), END]).unwrap();
    }
    connection.execute_batch("COMMIT").unwrap();
    let rule = rule(&store, end() + days(365));
    // The two others have their original.
    let parts = [(); 3].map(|()| store.purge_fingerprints(&rule).unwrap());
    assert_eq!(parts, [500, 400, 0]);
}

/// The fingerprints of the index, with their times.
fn index(folder: &Path) -> Vec<(String, String)> {
    raw(folder)
        .prepare("SELECT fingerprint, last_at FROM fingerprints ORDER BY fingerprint")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_database_of_each_version_gets_the_fingerprints_of_its_documents() {
    // The first version had no documents.
    for version in 2..=6 {
        let folder = tempfile::tempdir().unwrap();
        let mut connection = raw(folder.path());
        migrations::run_all(&mut connection, &migrations::MIGRATIONS[..version]).unwrap();
        let document = |id: &str, state: &str, number: u32, changed: &str| {
            let held = if state == "held" {
                "'restored'"
            } else {
                "NULL"
            };
            format!(
                "INSERT INTO documents VALUES ('{id}', '{state}', {held}, NULL, 'inbox', 'scans',
                     'a', 1, '{number:064}', '/a', 1, 1, NULL, 'c', '{changed}', '{changed}');"
            )
        };
        connection
            .execute_batch(&format!(
                "INSERT INTO config_revisions VALUES ('c', 1, 1, 'schema = 1', 'import', 'person',
                     'local', '{END}');{}",
                [
                    document("a", "routed", 1, "2026-01-01"),
                    document("b", "expired", 2, "2026-01-02"),
                    document("c", "queued", 3, "2026-01-03"),
                    document("d", "held", 3, "2026-01-03"),
                    document("e", "queued", 4, "2026-01-04"),
                    document("f", "queued", 5, "2026-01-05"),
                ]
                .concat()
            ))
            .unwrap();
        let mut expected = vec![(1, "2026-01-01"), (2, "2026-01-02")];
        if version >= 3 {
            // One was undone, the others did not end well.
            connection
                .execute_batch(
                    "INSERT INTO routings VALUES
                         ('1', 'a', 'c', 'inbox', 'a', 'A', 'done', NULL, NULL, 'person', 'local',
                             '2026-02-01', '2026-02-01'),
                         ('2', 'e', 'c', 'inbox', 'a', 'A', 'undone', NULL, NULL, 'person',
                             'local', '2026-02-04', '2026-02-04'),
                         ('3', 'c', 'c', 'inbox', 'a', 'A', 'failed', NULL, NULL, 'person',
                             'local', '2026-02-03', '2026-02-03')",
                )
                .unwrap();
            expected = vec![(1, "2026-02-01"), (2, "2026-01-02"), (4, "2026-02-04")];
        }
        if version >= 5 {
            connection
                .execute_batch(
                    "INSERT INTO discards (id, document_id, queue_id, actor_kind, actor_id,
                         discarded_at, returned_at, returned_actor_kind, returned_actor_id,
                         returned_queue_id)
                         VALUES ('1', 'f', 'inbox', 'person', 'local', '2026-02-05',
                             '2026-02-06', 'person', 'local', 'inbox')",
                )
                .unwrap();
            expected.push((5, "2026-02-05"));
        }
        drop(connection);
        let before = documents(folder.path());
        let store = Store::open(folder.path()).unwrap();
        assert_eq!(documents(folder.path()), before);
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(number, at)| (format!("{number:064}"), at.to_owned()))
            .collect();
        assert_eq!(index(folder.path()), expected, "{version}");
        let broken = raw(folder.path()).query_row("PRAGMA foreign_key_check", [], |_| Ok(()));
        assert!(broken.optional().unwrap().is_none());
        drop(store);
    }
}

fn documents(folder: &Path) -> Vec<String> {
    raw(folder)
        .prepare("SELECT id || state || fingerprint || state_changed_at FROM documents ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}
