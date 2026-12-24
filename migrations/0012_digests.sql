-- The digest (spine AD-16). One row, always there. At most one digest is ever due, and it is
-- written when it leaves: the row says which digest time was last handled, and no row of
-- `outbox` stands for it.
CREATE TABLE digests (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    handled_at    TEXT NOT NULL,                          -- the last digest time that was handled: a digest left for it, or none was to send. A moment of the schedule, or the moment from which the schedule counts
    last_failure  TEXT,                                   -- one of a closed list, never the text of the server
    failed_at     TEXT,
    CHECK ((last_failure IS NULL) = (failed_at IS NULL))
) STRICT;

-- No digest for a time before the upgrade. In the format of the stored times: UTC, with
-- exactly three decimals.
INSERT INTO digests (id, handled_at) VALUES (1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));
