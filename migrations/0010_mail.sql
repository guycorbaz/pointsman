-- The password of the mail server, kept out of the configuration: no revision and no export
-- holds it (spine AD-5). At most one row. It is text as typed: Pointsman has no key to encrypt
-- it with, and this file is as private as the data folder.
CREATE TABLE mail_password (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    password    TEXT NOT NULL,
    actor_kind  TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id    TEXT NOT NULL,
    set_at      TEXT NOT NULL
) STRICT;

-- The emails about incidents (spine AD-16). A row is written in the transaction that opens its
-- incident, and leaves when the incident closes before the mail server accepted the email. A
-- sent row stays, as the record of the sending, as long as its incident.
CREATE TABLE outbox (
    id            TEXT PRIMARY KEY,                          -- UUIDv7
    incident_id   TEXT NOT NULL UNIQUE REFERENCES incidents (id) ON DELETE CASCADE,
    kind          TEXT NOT NULL,                             -- the kind of the incident
    created_at    TEXT NOT NULL,
    sent_at       TEXT,                                      -- when the mail server accepted the email
    attempts      INTEGER NOT NULL DEFAULT 0,                -- how many times the sending failed
    last_failure  TEXT,                                      -- one of a closed list, never the text of the server
    failed_at     TEXT,
    CHECK ((last_failure IS NULL) = (failed_at IS NULL))
) STRICT;

CREATE INDEX outbox_waiting ON outbox (created_at) WHERE sent_at IS NULL;
