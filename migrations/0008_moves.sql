-- The moves of a document by an entry that opens a queue, and the way back (spine AD-10). A
-- move that was not taken back is open; the latest open one that leads to the queue where the
-- document waits is its way back.
CREATE TABLE moves (
    id                   TEXT PRIMARY KEY,                   -- UUIDv7
    document_id          TEXT NOT NULL REFERENCES documents (id),
    from_queue_id        TEXT NOT NULL,                      -- configuration id, as all queues and entries here
    to_queue_id          TEXT NOT NULL CHECK (to_queue_id <> from_queue_id),
    entry_id             TEXT NOT NULL,
    entry_label          TEXT NOT NULL,                      -- as it was when the entry was chosen
    actor_kind           TEXT NOT NULL CHECK (actor_kind IN ('person', 'system', 'agent')),
    actor_id             TEXT NOT NULL,
    moved_at             TEXT NOT NULL,
    returned_at          TEXT,                               -- NULL until a person sends the document back
    returned_actor_kind  TEXT CHECK (returned_actor_kind IN ('person', 'system', 'agent')),
    returned_actor_id    TEXT,
    CHECK ((returned_at IS NULL) = (returned_actor_kind IS NULL)
       AND (returned_at IS NULL) = (returned_actor_id IS NULL))
) STRICT;

CREATE INDEX moves_document ON moves (document_id);
