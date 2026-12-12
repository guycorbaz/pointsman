CREATE TABLE documents (
    id                 TEXT    PRIMARY KEY,                  -- UUIDv7; bytes at <data>/documents/<id>, never modified
    state              TEXT    NOT NULL CHECK (state IN ('queued', 'held', 'routing', 'routed', 'expired')),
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

CREATE INDEX documents_queue_state_taken ON documents (queue_id, state, taken_at);  -- queue view, oldest first, oldest age
CREATE INDEX documents_input_state       ON documents (input_id, state);            -- state check (spine AD-5)
CREATE INDEX documents_fingerprint       ON documents (fingerprint);                -- minimal duplicate guard (AD-40)
CREATE INDEX documents_source_pending    ON documents (source_path) WHERE source_deleted_at IS NULL;  -- crash recovery (AD-26)
CREATE INDEX documents_source_deleted    ON documents (source_path, source_deleted_at) WHERE source_deleted_at IS NOT NULL;  -- reappeared files (WF-I7)

CREATE TABLE claims (
    document_id  TEXT PRIMARY KEY REFERENCES documents (id) ON DELETE CASCADE,
    actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id     TEXT NOT NULL,
    taken_at     TEXT NOT NULL,                              -- start of the triage time of this document (AD-39)
    expires_at   TEXT NOT NULL                               -- taken_at or last renewal + 5 min (spine AD-15)
) STRICT;

CREATE INDEX claims_expires_at ON claims (expires_at);

-- Triage time without identity (spine AD-39): one counter per day and whole second.
-- No actor, no document, no row order (WITHOUT ROWID, keyed by value): a sample cannot be tied to a routing.
CREATE TABLE triage_time_counts (
    day      TEXT    NOT NULL,                               -- YYYY-MM-DD, UTC
    seconds  INTEGER NOT NULL CHECK (seconds BETWEEN 0 AND 3600),  -- capped at 3600
    count    INTEGER NOT NULL CHECK (count >= 1),
    PRIMARY KEY (day, seconds)
) STRICT, WITHOUT ROWID;
