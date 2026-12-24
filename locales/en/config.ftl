# ---- The /config page ----

configurator-active-revision = Active revision { $number } · saved { $time } · by { $actor }
configurator-invalid-active = The active configuration has errors. Pointsman takes no new file and routes nothing until they are fixed.
configurator-invalid-title =
    { $count ->
        [one] The active configuration has 1 error:
        [1000] The active configuration has 1,000 errors or more. The first 1,000 found:
       *[other] The active configuration has { $count } errors:
    }
configurator-invalid-help = Import a corrected file to replace it. You can export the active configuration and correct it.
configurator-cancel = Cancel
configurator-reload = Reload

export-title = Export
export-help = Downloads the active revision as a TOML file. Keep it as a readable backup.
export-active = Export the active configuration

import-title = Import
import-help = Checks a TOML file first. Nothing changes until you confirm.
import-file = Configuration file
import-check = Check file
import-no-file = Choose a configuration file first. Nothing was imported.
import-too-large = This file is larger than 1 MiB and was not checked. Shorten it, then import it again.
import-errors-title =
    { $count ->
        [one] The file has 1 error. Nothing was imported.
        [1000] The file has 1,000 errors or more. The first 1,000 found are listed. Nothing was imported.
       *[other] The file has { $count } errors. Nothing was imported.
    }
import-error-line = Line { $line }, { $key }: { $message }
import-error-file-line = Line { $line }: { $message }
import-warnings-title =
    { $count ->
        [one] 1 warning. You can still import this file.
       *[other] { $count } warnings. You can still import this file.
    }
import-valid = The file is valid.
import-count-inputs =
    { $count ->
        [one] 1 input
       *[other] { $count } inputs
    }
import-count-destinations =
    { $count ->
        [one] 1 destination
       *[other] { $count } destinations
    }
import-count-queues =
    { $count ->
        [one] 1 queue
       *[other] { $count } queues
    }
import-count-entries =
    { $count ->
        [one] 1 entry
       *[other] { $count } entries
    }
import-replace-warning = Importing replaces the whole active configuration.
import-replace = Replace the active configuration
import-no-change = No change from the active configuration.
import-done = Imported. Active revision is now { $number }.

# ---- What the purges will delete, before a configuration makes them delete earlier ----

purge-confirm-title = Deletions to confirm
purge-warning-on = This configuration turns on the nightly deletions. Each night, Pointsman deletes the originals kept for { $originals } days, the fingerprints kept for { $fingerprints } days and the journal events kept for { $journal } days.
purge-warning-shorter = This configuration shortens how long things are kept. Each night, Pointsman deletes the originals kept for { $originals } days, the fingerprints kept for { $fingerprints } days and the journal events kept for { $journal } days.
purge-warning-count =
    { $count ->
        [0] No original would be deleted the next night.
        [one] 1 original would be deleted the next night.
       *[other] { $count } originals would be deleted the next night.
    }
purge-warning-final = Nothing in Pointsman brings back what was deleted.
purge-confirm-unsaved = Nothing is saved yet.
purge-confirm = Save, and delete each night
import-replace-purge = Replace the active configuration, and delete each night
import-purge-unconfirmed = Nothing was imported. To confirm these deletions, run the command again with { $option }.

# ---- Findings: config-<code>. The English text is the one of contract.yaml. ----

config-toml-syntax = The file is not valid TOML: { $detail }. Correct this line, then import the file again.
config-toml-not-utf8 = The file is not UTF-8 text. Save it again with the encoding UTF-8.
config-schema-missing = The key schema is missing. Add the line schema = 1 at the top of the file.
config-schema-unsupported = Schema { $found } is not supported; this version reads schema { $supported }. Import a file written for schema { $supported }, or use a version of Pointsman that reads schema { $found }.
config-key-unknown = Unknown key { $key }. Correct its spelling, or remove it.
config-key-missing = The key { $key } is required. Add it with a value.
config-value-type =
    { $key } must be { $expected ->
        [string] a text between quotes
        [integer] a whole number
        [boolean] true or false
        [strings] a list of texts between quotes
        [table] a table
        [tables] a list of tables
       *[other] { $expected }
    }. Correct this value.
config-value-allowed = { $key } must be one of: { $allowed }. Choose one of them.
config-id-invalid = The id { $id } must use lowercase letters, digits and single hyphens, 1 to 48 characters. Choose another id, such as daily-mail.
config-id-duplicate = Another { $kind } already uses the id { $id }. Choose another id.
config-label-duplicate = Another entry of queue { $queue } already uses the label { $label }. Choose another label.
config-text-empty = { $key } must not be empty. Enter or choose a value.
config-text-too-long = { $key } is longer than { $max } characters. Shorten it.
config-text-multiline = { $key } must fit on one line. Remove the line breaks and other control characters.
config-number-range = { $key } must be between { $min } and { $max }. Choose a number in this range.
config-time-invalid = { $key } must be a time of day written HH:MM. Correct it, for example to 02:30.
config-file-mode-invalid = The file mode { $value } must be three or four octal digits that give the owner read and write. Correct it, for example to 0664.
config-ref-queue = The queue { $id } does not exist. Choose an existing queue, or add this one first.
config-ref-destination = The destination { $id } does not exist. Choose an existing destination, or add this one first.
config-path-not-absolute = The path { $path } must start with /. Write the whole path, such as /nas/documents/scans.
config-path-not-normal = The path { $path } must not contain ., .. or repeated or trailing /. Write the path without them.
config-path-inside-data = The path { $path } is inside Pointsman's data folder. Choose a folder outside it.
config-path-duplicate = The path { $path } is already used by { $kind } { $other }. Choose another folder.
config-path-loop = This creates a loop: { $path } and the input { $input } are the same folder, or one lies inside the other. Copies would come back as new documents. Choose two separate folders.
config-path-input-overlap = The input folder { $path } lies at or inside input { $other }. Choose a folder outside it.
config-path-choose-folder-overlap = { $path } and the destination { $other } are the same folder, or one lies inside the other. A person chooses a folder in one of them, so one file could count as two copies. Choose two separate folders.
config-staging-inside-watched-destination = The staging folder { $path } lies inside the destination, and the application there also watches subfolders: it would pick up unfinished copies. Use a folder next to the destination.
config-subfolder-invalid = The subfolder { $name } must be the name of one folder: no slash, no line break, and no dot at the start. Correct it, for example to incoming.
config-subfolder-needs-choose-folder = A subfolder is for a destination where a person chooses a folder. Turn that choice on, or remove the subfolder.
config-exclude-needs-choose-folder = These patterns are for a destination where a person chooses a folder. Turn that choice on, or remove the patterns.
config-marker-invalid = The marker { $marker } must be a relative path without . or .. . Correct it, for example to .mounted.
config-expect-taken-within-needs-marker = This delay needs a marker file: without one, Pointsman may take the empty folder of an unmounted share for copies that were taken. Set a marker file, or remove the delay.
config-retention-floor = This period must be at least { $min } days. Choose a longer one.
config-retention-fingerprints-shorter = The fingerprints must be kept longer than the originals, and { $days } days is not longer than { $originals } days. Keep the fingerprints longer, or the originals for less time.
config-retention-journal-shorter = The journal must be kept at least as long as the originals, and { $days } days is shorter than { $originals } days. Keep the journal longer, or the originals for less time.
config-glob-invalid = The pattern { $pattern } is not valid: { $detail }. Correct it, or remove it.
config-address-invalid = The address { $address } must start with http:// or https:// and name a host, without a space, a question mark or a hash. Correct it, for example to https://pointsman.example.org.
config-address-credentials = The address must not hold a user name or a password: every email shows it. Remove what stands before the @ sign.
config-host-invalid = The mail server { $host } must be a host name or an IP address alone, without a port, a slash or a space. Correct it, for example to mail.example.org.
config-email-invalid = { $key } must be one email address, and { $value } is not one. Correct it, for example to pointsman@example.org.
config-entry-both = An entry follows a route or opens a queue, never both. Remove its route, or the queue that it opens.
config-entry-neither = An entry must follow a route or open a queue. Add a route, or the queue that it opens.
config-entry-opens-own-queue = An entry cannot open the queue that offers it. Choose another queue.
config-route-action = Each route step must be exactly one of copy or release. Give each step one action: copy with a destination, or release = true.
config-route-no-copy = The route must copy to at least one destination. Add a copy step.
config-route-copy-repeated = The route copies to { $id } more than once. Keep one of these steps, or choose another destination.
config-route-choose-folder-repeated = A person chooses a folder in { $other } and in { $id }, and a route can ask for only one. Keep one of them, or turn the choice off for the other.
config-route-release-missing = The route must end with release. Add release as the last step.
config-route-release-position = Release must be the last step, and appear once. Move it to the end, and remove any other.
config-release-value = release must be true. Write release = true.
config-state-in-use =
    { $kind ->
        [queue] The queue
        [entry] The entry
        [destination] The destination
       *[other] { $kind }
    } { $id } cannot be removed or renamed: { $count ->
        [one] 1 document still needs it
       *[other] { $count } documents still need it
    } (queued, held, routing, or partly delivered there). Keep it until these documents are routed and no undo waits to end.
config-revision-stale = The configuration changed since this form was opened (revision { $base } → { $active }). Load the current revision, then make your change again.
config-path-missing-now = This folder does not exist now. Create it, mount its share, or correct the path. Until it exists, Pointsman takes no file from it and refuses routes that use it.
config-path-choose-folder-overlap-now = On the disk, this folder and the destination { $other } are the same folder, or one lies inside the other, through a link or a mount. A person chooses a folder in one of them, so one file could count as two copies. Choose two separate folders.
config-staging-other-mount = The staging folder is not under the same mount as the destination; routings to it will be refused. Mount one parent folder that holds both.
config-staging-inside-destination = The staging folder lies inside the destination. An application that also watches subfolders may pick up unfinished copies. Choose a folder next to the destination: it is safer.
config-allow-delete-not-takes = Files here may be someone's record. Pointsman will remove its unchanged copies after a failed routing, or when a routing is undone or a document discarded, without asking anyone. Turn this off if anybody relies on files here.
config-expect-taken-within-not-takes = This delay has no effect, because files here are not known to be taken away. Remove it, or say that the receiving application takes each file away.
