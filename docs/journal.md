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

## Kinds

### `revision.activated`

A configuration revision was stored and became the active one. Refers to `revision_id`.

| Key | Content |
| --- | --- |
| `number` | Number of the revision |
| `source` | `import` from the web page, or `cli` |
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
| `state` | `queued` |

### `document.source_kept`

The document was taken, but its file could not be deleted from the input. Written once per
document, even when later attempts fail too. Refers to `document_id`.

| Key | Content |
| --- | --- |
| `input_id` | Input that still holds the file |
| `reason` | `permission_denied`, `read_only_filesystem`, `copy_unverified` (the stored copy cannot be read back, so the file is not deleted), or `other` |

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
