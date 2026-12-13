# Journal

The journal records every change Pointsman makes, in the table `journal_events` of its
database. An event is written in the same transaction as the change it reports, and never
changes.

| Column | Content |
| --- | --- |
| `id` | UUIDv7; the order of the ids is the order of the events |
| `at` | Time, UTC, RFC 3339 with milliseconds |
| `kind` | One of the kinds below |
| `actor_kind`, `actor_id` | Who acted, see below |
| `document_id`, `routing_id`, `revision_id` | What the event is about, when it applies |
| `data` | JSON object, described with each kind |

## Actors

| Actor | Meaning |
| --- | --- |
| `person:local` | Whoever uses the web page, as long as Pointsman has no login |
| `system:cli` | The command `pointsman config import -` |
| `system:intake` | The task that takes files from the inputs |
| `system:jobs` | The task that writes the nightly snapshot |
| `system:startup` | What Pointsman does at its start, before anything else |

## Kinds

### `revision.activated`

A configuration revision was stored and became the active one. Refers to `revision_id`.

| Key | Content |
| --- | --- |
| `number` | Number of the revision |
| `source` | `configurator` for a form of the web page, `import` for a file imported there, or `cli` |
| `schema` | Schema of the configuration |

### `document.taken`

A file became a document in a queue. Refers to `document_id` and to the `revision_id` that
was active.

| Key | Content |
| --- | --- |
| `input_id`, `queue_id` | Where the file was, and the queue the document entered |
| `original_name` | Name of the file |
| `size` | Size in bytes |
| `fingerprint` | SHA-256 of the content, in lowercase hexadecimal |
| `state` | `queued`, or `held` when the document waits for a person |
| `held_reason` | With `held`: `duplicate` |
| `duplicate_of` | With `held`: the latest document taken before with the same content |

### `document.held`

A document waits for a person before it can be routed. For a duplicate, it follows
`document.taken` in the same transaction. After a restore, there is one for each document
that was waiting to be routed, in the same transaction as `system.restored`. Refers to
`document_id`.

| Key | Content |
| --- | --- |
| `reason` | `duplicate`, or `restored` |
| `duplicate_of` | With `duplicate`: the latest document taken before with the same content |

### `document.source_kept`

The document was taken, but its file could not be deleted from the input, or came back and
could not be deleted again. Written once per document, even when later attempts fail too.
Refers to `document_id`.

| Key | Content |
| --- | --- |
| `input_id` | Input that still holds the file |
| `reason` | `permission_denied`, `read_only_filesystem`, `copy_unverified` (the stored copy cannot be read back, so the file is not deleted), or `other` |

### `document.source_reappeared`

A file that Pointsman had taken and deleted came back unchanged, and was deleted again. Its
only key is `input_id`, the input where it was found. Refers to `document_id`, the document
it was taken as. Written once per deletion.

### `input.unavailable`

The folder of an input can no longer be read. Written once, until it is available again.

| Key | Content |
| --- | --- |
| `input_id` | The input |
| `reason` | `not_found`, `permission_denied`, `not_a_directory` or `other` |

### `input.available`

The folder of an input can be read again. Its only key is `input_id`.

### `intake.paused`

No input takes files any more. Written once, until the same cause ends.

| Key | Content |
| --- | --- |
| `reason` | `low_space` or `config_invalid` (this version cannot use the active configuration) |
| `free_mb` | With `low_space`: free space on the data volume, in MiB |

### `intake.resumed`

The cause of a pause is gone. Its only key is `reason`, as above.

### `snapshot.written`

A snapshot is complete and in its place, see [Backup and restore](backup-and-restore.md).

| Key | Content |
| --- | --- |
| `documents` | Number of document files in it |
| `seconds` | How long it took |

### `snapshot.failed`

No snapshot was written; the last complete one is still there. Its only key is `reason`:
`low_space` (also when it was skipped because of `min_free_mb`), `io_error`,
`document_missing` (the stored file of a document is missing, or has another size) or
`other`.

### `system.restored`

Pointsman started on the data of a snapshot.

| Key | Content |
| --- | --- |
| `snapshot_at` | Time of the snapshot, written like `at` |
| `held` | Number of documents it now holds for that reason |
