-- E02 First switch — first database schema (AD-25).
-- Status: draft (2026-12-11). Three files, one per story, so two stories never edit the same file:
--   migrations/0001_config_and_journal.sql   (S1)
--   migrations/0002_documents_and_claims.sql (S2)
--   migrations/0003_routings_and_steps.sql   (S3)
-- The runner applies each file whose number is above PRAGMA user_version, in one transaction
-- per file, then sets user_version to that number. A released file is never edited (spine AD-8).
-- Every connection sets: PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;
--                         PRAGMA busy_timeout = 5000; PRAGMA synchronous = FULL.
-- Times: UTC RFC 3339 text with milliseconds and 'Z' (2026-12-11T08:32:00.123Z), so text order is time order.
-- Ids: UUIDv7 text from the single store generator, strictly increasing (AD-25).
-- CHECK lists only the closed sets the spine fixes (document states AD-10, routing states AD-11,
-- actor kinds AD-14). Open sets (step states, revision sources, journal kinds) are Rust enums.

-- ===================== 0001_config_and_journal.sql (S1) =====================

CREATE TABLE config_revisions (
    id          TEXT    PRIMARY KEY,                         -- UUIDv7
    number      INTEGER NOT NULL UNIQUE CHECK (number >= 1), -- shown to people; the highest number is the active revision
    schema      INTEGER NOT NULL,
    toml        TEXT    NOT NULL,                            -- canonical TOML (contract.yaml canonical_form)
    source      TEXT    NOT NULL,                            -- configurator | import | cli | conversion; E05 adds reactivation
    actor_kind  TEXT    NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id    TEXT    NOT NULL,
    created_at  TEXT    NOT NULL
) STRICT;

CREATE TABLE journal_events (
    id           TEXT PRIMARY KEY,                           -- UUIDv7; id order is event order
    at           TEXT NOT NULL,
    kind         TEXT NOT NULL,                              -- contract.yaml journal
    actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id     TEXT NOT NULL,
    document_id  TEXT,                                       -- no foreign key: the journal outlives rows and purges (spine AD-13)
    routing_id   TEXT,
    revision_id  TEXT,
    data         TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(data))
) STRICT;

CREATE INDEX journal_events_at          ON journal_events (at);
CREATE INDEX journal_events_kind_at     ON journal_events (kind, at);
CREATE INDEX journal_events_document_id ON journal_events (document_id) WHERE document_id IS NOT NULL;
CREATE INDEX journal_events_routing_id  ON journal_events (routing_id)  WHERE routing_id  IS NOT NULL;

-- =================== 0002_documents_and_claims.sql (S2) =====================

CREATE TABLE documents (
    id                 TEXT    PRIMARY KEY,                  -- UUIDv7; bytes at <data>/documents/<id>
    state              TEXT    NOT NULL CHECK (state IN ('queued', 'held', 'routing', 'routed', 'expired')),
    queue_id           TEXT    NOT NULL,                     -- configuration id
    input_id           TEXT    NOT NULL,                     -- configuration id
    original_name      TEXT    NOT NULL,                     -- file name as found in the input
    size               INTEGER NOT NULL CHECK (size >= 0),
    fingerprint        TEXT    NOT NULL CHECK (length(fingerprint) = 64),  -- SHA-256, lowercase hex
    source_path        TEXT    NOT NULL,
    source_size        INTEGER NOT NULL,
    source_mtime_ns    INTEGER NOT NULL,                     -- nanoseconds since the Unix epoch
    source_deleted_at  TEXT,                                 -- NULL until intake deletes the source
    revision_id        TEXT    NOT NULL REFERENCES config_revisions (id),
    taken_at           TEXT    NOT NULL,
    state_changed_at   TEXT    NOT NULL
) STRICT;

CREATE INDEX documents_queue_state_taken ON documents (queue_id, state, taken_at);  -- queue view, oldest first
CREATE INDEX documents_input_state       ON documents (input_id, state);            -- state check (AD-5)
CREATE INDEX documents_fingerprint       ON documents (fingerprint);                -- E03 duplicate guard
CREATE INDEX documents_source_pending    ON documents (source_path) WHERE source_deleted_at IS NULL;  -- crash recovery (AD-26)

CREATE TABLE claims (
    document_id  TEXT PRIMARY KEY REFERENCES documents (id) ON DELETE CASCADE,
    actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id     TEXT NOT NULL,
    taken_at     TEXT NOT NULL,
    expires_at   TEXT NOT NULL                               -- taken_at or last renewal + 5 min (spine AD-15)
) STRICT;

CREATE INDEX claims_expires_at ON claims (expires_at);

-- =================== 0003_routings_and_steps.sql (S3) =======================

CREATE TABLE routings (
    id           TEXT PRIMARY KEY,                           -- UUIDv7
    document_id  TEXT NOT NULL REFERENCES documents (id),
    revision_id  TEXT NOT NULL REFERENCES config_revisions (id),  -- the revision that ran it (spine AD-5)
    queue_id     TEXT NOT NULL,
    entry_id     TEXT NOT NULL,
    entry_label  TEXT NOT NULL,                              -- kept for history after the entry is removed (spine AD-6)
    state        TEXT NOT NULL CHECK (state IN ('running', 'done', 'failed', 'refused', 'incomplete', 'undone')),
    reason       TEXT,                                       -- code from contract.yaml routing_outcomes when refused, failed or incomplete
    reason_destination_id TEXT,                              -- destination the reason concerns, when any
    attempt_id   TEXT UNIQUE,                                -- UUID of the submitting form; a repeat returns this routing (AD-27)
    actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id     TEXT NOT NULL,
    started_at   TEXT NOT NULL,
    ended_at     TEXT
) STRICT;

CREATE INDEX routings_document_started ON routings (document_id, started_at);
CREATE INDEX routings_started          ON routings (started_at);                    -- history, newest first
CREATE UNIQUE INDEX routings_one_running_per_document ON routings (document_id) WHERE state = 'running';
CREATE INDEX routings_running          ON routings (state) WHERE state = 'running'; -- start-up recovery (AD-29)

CREATE TABLE steps (
    id                TEXT    PRIMARY KEY,                   -- UUIDv7; names the file .pointsman-<id>.part
    routing_id        TEXT    NOT NULL REFERENCES routings (id),
    position          INTEGER NOT NULL CHECK (position >= 0),-- 0-based index in the route
    action            TEXT    NOT NULL,                      -- copy | release; E04 adds actions
    destination_id    TEXT,                                  -- copy only
    destination_path  TEXT,                                  -- folder at routing time
    staging_path      TEXT,                                  -- folder of the .part file (destination_path when no staging)
    final_name        TEXT,                                  -- name given after the collision suffix
    state             TEXT    NOT NULL,                      -- planned | done | failed | removed | left
    reason            TEXT,
    already_present   INTEGER NOT NULL DEFAULT 0 CHECK (already_present IN (0, 1)),
    ended_at          TEXT,
    UNIQUE (routing_id, position)
) STRICT;
