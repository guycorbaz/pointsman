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

-- Install-wide facts that are not configuration. Known keys:
--   restored_mark — written only into a snapshot copy (AD-42); its presence at start triggers the restore hold.
CREATE TABLE meta (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
) STRICT;
