-- The email about new documents (spine AD-16). One row, always there. At most one such email
-- is ever due, and it is written when it leaves: the row says what the email needs, and no row
-- of `outbox` stands for it.
CREATE TABLE arrivals (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    noted_at         TEXT,                                   -- end of the last intake cycle that took documents to announce; NULL when nothing is to announce
    sent_at          TEXT,                                   -- when the mail server accepted the last arrival email: the pause runs from here
    announced_until  TEXT NOT NULL,                          -- the documents taken up to this time are announced, or never will be
    last_failure     TEXT,                                   -- one of a closed list, never the text of the server
    failed_at        TEXT,
    CHECK ((last_failure IS NULL) = (failed_at IS NULL))
) STRICT;

-- The documents that wait at the upgrade are not new: the time of the migration, written as
-- Pointsman writes its times (UTC, three decimals).
INSERT INTO arrivals (id, announced_until) VALUES (1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));
