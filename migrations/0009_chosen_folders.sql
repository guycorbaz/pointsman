-- A destination may hold folders, one of which a person chooses for each document (spine AD-11,
-- AD-35). The place of a copy is then its destination and this folder together.
-- `destination_path` stays the folder of the file itself: the chosen one, or its subfolder.
ALTER TABLE steps  ADD COLUMN base_path TEXT;      -- the folder of the destination at routing time; NULL without a chosen folder
ALTER TABLE steps  ADD COLUMN chosen_folder TEXT CHECK ((chosen_folder IS NULL) = (base_path IS NULL) AND chosen_folder <> '');
ALTER TABLE copies ADD COLUMN base_path TEXT;
ALTER TABLE copies ADD COLUMN chosen_folder TEXT CHECK ((chosen_folder IS NULL) = (base_path IS NULL) AND chosen_folder <> '');

-- The folder chosen at `reason_destination_id`. Not always the one of a step: the copy of an
-- earlier choice may be what could not be removed.
ALTER TABLE routings ADD COLUMN reason_chosen_folder TEXT;
ALTER TABLE undos    ADD COLUMN reason_chosen_folder TEXT;

-- A document may have a copy in each of two folders of a destination, and never two in one.
DROP INDEX copies_one_present_per_destination;
CREATE UNIQUE INDEX copies_one_present_per_place
    ON copies (document_id, destination_id, coalesce(chosen_folder, '')) WHERE state = 'present';
