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
    position          INTEGER NOT NULL CHECK (position >= 0),-- 0-based index in the route (stage order)
    publish_rank      INTEGER,                               -- publish order: takes first, then keeps/unknown (spine AD-11)
    action            TEXT    NOT NULL,                      -- copy | release; E04 adds actions
    destination_id    TEXT,                                  -- copy only
    destination_path  TEXT,                                  -- folder at routing time
    staging_path      TEXT,                                  -- folder of the .part files (destination_path when no staging), also of a copy being deleted; NULL once they are known to be gone
    consumer          TEXT,                                  -- takes | keeps | unknown at routing time
    final_name        TEXT,                                  -- written BEFORE the publish (write-ahead, WF-B2)
    state             TEXT    NOT NULL,                      -- planned | staged | publishing | published | already_present
                                                             -- | skipped (delivered earlier) | failed | uncertain | not_published
                                                             -- | removing (its copy is being deleted, written before) | done (release)
    reason            TEXT,
    ended_at          TEXT,
    UNIQUE (routing_id, position)
) STRICT;

CREATE INDEX steps_publishing ON steps (routing_id) WHERE state IN ('publishing', 'uncertain');  -- recovery probe (AD-29)

-- Copies Pointsman placed in, or found already present at, a destination (spine AD-35).
CREATE TABLE copies (
    id                TEXT    PRIMARY KEY,                   -- UUIDv7
    document_id       TEXT    NOT NULL REFERENCES documents (id),
    routing_id        TEXT    NOT NULL REFERENCES routings (id),   -- routing that published or found it
    step_id           TEXT    NOT NULL REFERENCES steps (id),
    destination_id    TEXT    NOT NULL,
    destination_path  TEXT    NOT NULL,
    final_name        TEXT    NOT NULL,
    already_present   INTEGER NOT NULL DEFAULT 0 CHECK (already_present IN (0, 1)),  -- never Pointsman's to delete (WF-I2)
    state             TEXT    NOT NULL CHECK (state IN ('present', 'removed', 'gone', 'changed', 'left')),
    published_at      TEXT    NOT NULL,
    state_changed_at  TEXT    NOT NULL
) STRICT;

CREATE UNIQUE INDEX copies_one_present_per_destination ON copies (document_id, destination_id) WHERE state = 'present';
CREATE INDEX copies_document_state    ON copies (document_id, state);     -- partially delivered, re-route skip
CREATE INDEX copies_destination_state ON copies (destination_id, state);  -- state check (spine AD-5), E03 "not taken" check
