-- The email about new documents (spine AD-16). One row, always there. At most one such email
-- is ever due, and it is written when it leaves: the row says what the email needs, and no row
-- of `outbox` stands for it.
CREATE TABLE arrivals (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    noted_at         TEXT,                                   -- end of the last intake cycle that took documents to announce; NULL when nothing is to announce
    sent_at          TEXT,                                   -- when the mail server accepted the last arrival email: the pause runs from here
    announced_after  TEXT,                                   -- id of the last event of the journal when documents were last announced, or dropped; NULL: none yet
    last_failure     TEXT,                                   -- one of a closed list, never the text of the server
    failed_at        TEXT,
    CHECK ((last_failure IS NULL) = (failed_at IS NULL))
) STRICT;

-- The documents that wait at the upgrade are not new. The ids of the events grow in the
-- order in which they are written, so the mark is the last one: a document is new when the
-- event that took it comes after the mark, and no clock can put it on the wrong side.
INSERT INTO arrivals (id, announced_after) VALUES (1, (SELECT MAX(id) FROM journal_events));
