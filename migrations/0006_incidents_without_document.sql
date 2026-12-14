-- Incidents about Pointsman itself, such as a snapshot that failed, have no document: at
-- most one of each kind is open (spine AD-18).
CREATE UNIQUE INDEX incidents_one_open_without_document ON incidents (kind)
    WHERE closed_at IS NULL AND document_id IS NULL;
