-- Undos of routings, written before anything happens (spine AD-11, AD-18).
CREATE TABLE undos (
    id            TEXT PRIMARY KEY,                          -- UUIDv7
    routing_id    TEXT NOT NULL REFERENCES routings (id),    -- the routing that is undone; its earlier copies go with it
    document_id   TEXT NOT NULL REFERENCES documents (id),
    queue_id      TEXT NOT NULL,                             -- where the document returns
    destinations  TEXT NOT NULL,                             -- JSON list of the configured destinations with a copy: no revision may drop them until the routing is undone
    state         TEXT NOT NULL CHECK (state IN ('running', 'done', 'incomplete')),
    reason        TEXT,                                      -- restarted | removal_failed | internal_error when incomplete
    reason_destination_id TEXT,                              -- destination the reason concerns, when any
    actor_kind    TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id      TEXT NOT NULL,
    started_at    TEXT NOT NULL,
    ended_at      TEXT
) STRICT;

CREATE INDEX undos_routing ON undos (routing_id);
CREATE UNIQUE INDEX undos_one_running_per_document ON undos (document_id) WHERE state = 'running';

-- What a person must look at (spine AD-18). Later stories add kinds, also some without a document.
CREATE TABLE incidents (
    id                 TEXT PRIMARY KEY,                     -- UUIDv7
    kind               TEXT NOT NULL,                        -- correction_needed | undo_incomplete
    document_id        TEXT REFERENCES documents (id),
    routing_id         TEXT REFERENCES routings (id),        -- the routing that left the copy, or whose undo did not end
    copy_id            TEXT REFERENCES copies (id),          -- when it is about a copy
    destination_id     TEXT,                                 -- when it is about a copy
    opened_at          TEXT NOT NULL,
    closed_at          TEXT,
    closed_actor_kind  TEXT CHECK (closed_actor_kind IN ('person', 'system', 'agent')),
    closed_actor_id    TEXT,
    answer             TEXT CHECK (answer IN ('removed_there', 'kept_there')),  -- NULL when Pointsman closed it
    CHECK ((closed_at IS NULL) = (closed_actor_id IS NULL) AND (closed_at IS NULL) = (closed_actor_kind IS NULL)),
    CHECK (answer IS NULL OR closed_at IS NOT NULL)
) STRICT;

CREATE INDEX incidents_copy ON incidents (copy_id) WHERE copy_id IS NOT NULL;
CREATE INDEX incidents_open ON incidents (opened_at) WHERE closed_at IS NULL;
CREATE UNIQUE INDEX incidents_one_open_per_copy ON incidents (kind, copy_id)
    WHERE closed_at IS NULL AND copy_id IS NOT NULL;
CREATE UNIQUE INDEX incidents_one_open_per_document ON incidents (kind, document_id)
    WHERE closed_at IS NULL AND copy_id IS NULL AND document_id IS NOT NULL;
