# ---- The /config page ----

firstrun-title = Set up Pointsman
firstrun-import = No configuration yet. Import a configuration file to start.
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
import-too-large = This file is larger than 1 MiB and was not checked.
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

# ---- Findings: config-<code>. The English text is the one of contract.yaml. ----

config-toml-syntax = The file is not valid TOML: { $detail }.
config-toml-not-utf8 = The file is not UTF-8 text.
config-schema-missing = The key schema is missing.
config-schema-unsupported = Schema { $found } is not supported; this version reads schema { $supported }.
config-key-unknown = Unknown key { $key }.
config-key-missing = The key { $key } is required.
config-value-type =
    { $key } must be { $expected ->
        [string] a text between quotes
        [integer] a whole number
        [boolean] true or false
        [strings] a list of texts between quotes
        [table] a table
        [tables] a list of tables
       *[other] { $expected }
    }.
config-value-allowed = { $key } must be one of: { $allowed }.
config-id-invalid = The id { $id } must use lowercase letters, digits and single hyphens, 1 to 48 characters.
config-id-duplicate = Another { $kind } already uses the id { $id }.
config-label-duplicate = Another entry of queue { $queue } already uses the label { $label }.
config-text-empty = { $key } must not be empty.
config-text-too-long = { $key } is longer than { $max } characters.
config-text-multiline = { $key } must fit on one line.
config-number-range = { $key } must be between { $min } and { $max }.
config-time-invalid = { $key } must be a time of day written HH:MM.
config-file-mode-invalid = The file mode { $value } must be three or four octal digits that give the owner read and write.
config-ref-queue = The queue { $id } does not exist.
config-ref-destination = The destination { $id } does not exist.
config-path-not-absolute = The path { $path } must start with /.
config-path-not-normal = The path { $path } must not contain ., .. or repeated or trailing /.
config-path-inside-data = The path { $path } is inside Pointsman's data folder.
config-path-duplicate = The path { $path } is already used by { $kind } { $other }.
config-path-loop = This creates a loop: { $path } and the input { $input } are the same folder, or one lies inside the other, so copies would come back as new documents.
config-path-input-overlap = The input folder { $path } lies at or inside input { $other }.
config-staging-inside-watched-destination = The staging folder { $path } lies inside the destination, and the application there also watches subfolders: it would pick up unfinished copies. Use a folder next to the destination.
config-marker-invalid = The marker { $marker } must be a relative path without . or .. .
config-glob-invalid = The ignore pattern { $pattern } is not valid: { $detail }.
config-route-action = Each route step must be exactly one of copy or release.
config-route-no-copy = The route must copy to at least one destination.
config-route-copy-repeated = The route copies to { $id } more than once.
config-route-release-missing = The route must end with release.
config-route-release-position = Release must be the last step, and appear once.
config-release-value = release must be true.
config-state-in-use =
    { $kind ->
        [queue] The queue
       *[other] { $kind }
    } { $id } cannot be removed or renamed: { $count ->
        [one] 1 document still needs it
       *[other] { $count } documents still need it
    } (queued, held, routing, or partly delivered there).
config-revision-stale = The configuration changed since this form was opened (revision { $base } → { $active }).
config-path-missing-now = This folder does not exist now. Routes to it will be refused until it exists.
config-staging-other-mount = The staging folder is not under the same mount as the destination; routings to it will be refused. Mount one parent folder that holds both.
config-staging-inside-destination = The staging folder lies inside the destination. An application that also watches subfolders may pick up unfinished copies. A folder next to the destination is safer.
config-allow-delete-not-takes = Files here may be someone's record. Pointsman will remove its unchanged copies after a failed routing without asking anyone.
