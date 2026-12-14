-- The fingerprints of the documents that were routed or discarded. The index outlives the
-- documents: the same content is recognised after they left the history (spine AD-13). The
-- state `expired` of `documents`, an original that was deleted on purpose, is there since the
-- second migration.
CREATE TABLE fingerprints (
    fingerprint  TEXT PRIMARY KEY CHECK (length(fingerprint) = 64),  -- SHA-256, lowercase hex
    last_at      TEXT NOT NULL                                       -- the end of the last routing, or the last discard
) STRICT;

INSERT INTO fingerprints (fingerprint, last_at)
SELECT fingerprint, max(at) FROM (
    SELECT fingerprint, ended_at AS at FROM documents
        JOIN routings ON routings.document_id = documents.id
        WHERE routings.state IN ('done', 'undone') AND ended_at IS NOT NULL
    UNION ALL
    SELECT fingerprint, discarded_at FROM documents
        JOIN discards ON discards.document_id = documents.id
    UNION ALL
    SELECT fingerprint, state_changed_at FROM documents
        WHERE state IN ('routed', 'discarded', 'expired')
) GROUP BY fingerprint;
