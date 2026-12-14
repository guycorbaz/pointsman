-- The state `discarded`. SQLite cannot change a CHECK, so the table is built again, with every
-- row as it was. Foreign keys are off while the migrations run, and checked before the commit.
CREATE TABLE documents_new (
    id                 TEXT    PRIMARY KEY,                  -- UUIDv7; bytes at <data>/documents/<id>, never modified
    state              TEXT    NOT NULL CHECK (state IN ('queued', 'held', 'routing', 'routed', 'discarded', 'expired')),
    held_reason        TEXT,                                 -- duplicate | restored when state = 'held' (AD-40, AD-42)
    duplicate_of       TEXT    REFERENCES documents (id),    -- earlier document with the same fingerprint (WF-M1)
    queue_id           TEXT    NOT NULL,                     -- configuration id
    input_id           TEXT    NOT NULL,                     -- configuration id
    original_name      TEXT    NOT NULL,                     -- file name as found in the input
    size               INTEGER NOT NULL CHECK (size > 0),    -- zero-byte files are not taken (E02 ticket decision)
    fingerprint        TEXT    NOT NULL CHECK (length(fingerprint) = 64),  -- SHA-256, lowercase hex
    source_path        TEXT    NOT NULL,
    source_size        INTEGER NOT NULL,
    source_mtime_ns    INTEGER NOT NULL,                     -- nanoseconds since the Unix epoch
    source_deleted_at  TEXT,                                 -- NULL until intake deletes the source
    revision_id        TEXT    NOT NULL REFERENCES config_revisions (id),
    taken_at           TEXT    NOT NULL,
    state_changed_at   TEXT    NOT NULL,
    CHECK ((state = 'held') = (held_reason IS NOT NULL))
) STRICT;

INSERT INTO documents_new
    (id, state, held_reason, duplicate_of, queue_id, input_id, original_name, size, fingerprint,
     source_path, source_size, source_mtime_ns, source_deleted_at, revision_id, taken_at,
     state_changed_at)
SELECT id, state, held_reason, duplicate_of, queue_id, input_id, original_name, size, fingerprint,
     source_path, source_size, source_mtime_ns, source_deleted_at, revision_id, taken_at,
     state_changed_at
FROM documents ORDER BY rowid;

DROP TABLE documents;
ALTER TABLE documents_new RENAME TO documents;

CREATE INDEX documents_queue_state_taken ON documents (queue_id, state, taken_at);  -- queue view, oldest first, oldest age
CREATE INDEX documents_input_state       ON documents (input_id, state);            -- state check (spine AD-5)
CREATE INDEX documents_fingerprint       ON documents (fingerprint);                -- minimal duplicate guard (AD-40)
CREATE INDEX documents_source_pending    ON documents (source_path) WHERE source_deleted_at IS NULL;  -- crash recovery (AD-26)
CREATE INDEX documents_source_deleted    ON documents (source_path, source_deleted_at) WHERE source_deleted_at IS NOT NULL;  -- reappeared files (WF-I7)

-- Documents that a person took out of their queue, and their return (spine AD-10).
CREATE TABLE discards (
    id                   TEXT PRIMARY KEY,                   -- UUIDv7
    document_id          TEXT NOT NULL REFERENCES documents (id),
    queue_id             TEXT NOT NULL,                      -- the queue it left
    held_reason          TEXT,                               -- the hold it had, for its return; NULL without
    actor_kind           TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id             TEXT NOT NULL,
    discarded_at         TEXT NOT NULL,
    returned_at          TEXT,                               -- NULL while the document is discarded
    returned_actor_kind  TEXT CHECK (returned_actor_kind IN ('person', 'system', 'agent')),
    returned_actor_id    TEXT,
    returned_queue_id    TEXT,                               -- the queue it came back to
    CHECK ((returned_at IS NULL) = (returned_actor_kind IS NULL)
       AND (returned_at IS NULL) = (returned_actor_id IS NULL)
       AND (returned_at IS NULL) = (returned_queue_id IS NULL))
) STRICT;

CREATE UNIQUE INDEX discards_one_open_per_document ON discards (document_id) WHERE returned_at IS NULL;
CREATE INDEX discards_document  ON discards (document_id);
CREATE INDEX discards_discarded ON discards (discarded_at);  -- history, newest first
