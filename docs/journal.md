# Journal

The journal records every change Pointsman makes, in the table `journal_events` of its
database. An event is written in the same transaction as the change it reports, and never
changes. While the [nightly deletions](configuration.md#how-long-things-are-kept) are on, events
past their period are deleted. Those about a document go together, with the document. Pointsman
keeps the few that it still reads: the first event, the last state of each input and of each
pause, the last good and the last failed snapshot, and what an open incident or a document
held after a restore needs.

| Column | Content |
| --- | --- |
| `id` | UUIDv7; the order of the ids is the order of the events |
| `at` | Time, UTC, RFC 3339 with milliseconds |
| `kind` | One of the kinds below |
| `actor_kind`, `actor_id` | Who acted, see below |
| `document_id`, `routing_id`, `revision_id` | What the event is about, when it applies |
| `data` | JSON object, described with each kind |

**A copy in a folder that a person chose** is told with that folder. Wherever the keys below name
a `destination_id`, the same object then also has `chosen_folder`, the name of the folder.
`routing.started`, `routing.failed` and `routing.incomplete` have lists of ids too. They name the
folder in `chosen`, an object with `destination_id` and `folder`. Without such a choice, these keys
are absent.

## Actors

| Actor | Meaning |
| --- | --- |
| `person:local` | Whoever uses the web page, as long as Pointsman has no login |
| `system:cli` | The command `pointsman config import`, with or without `--confirm-purge` |
| `system:intake` | The task that takes files from the inputs |
| `system:jobs` | The task that writes the nightly snapshot, then deletes what was kept long enough |
| `system:watch` | The task that looks at the copies to be taken and at the running routing |
| `system:startup` | What Pointsman does at its start, before anything else |
| `system:alerts` | The task that sends the emails |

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
| `duplicate_of` | With `held`: the latest document taken before with the same content; a discarded one only when there is no other. `null` when that document has left the history |

### `document.held`

A document waits for a person before it can be routed. For a duplicate, it follows
`document.taken` in the same transaction. After a restore, there is one for each document
that was waiting to be routed, in the same transaction as `system.restored`. Refers to
`document_id`.

| Key | Content |
| --- | --- |
| `reason` | `duplicate`, or `restored` |
| `duplicate_of` | With `duplicate`: as in `document.taken` |

A document that returns after a discard and is held says so in `document.returned`, without
another event of this kind.

### `document.confirmed`

A person released a held document by choosing an entry for it. It precedes `routing.started`
in the same transaction. Refers to `document_id`. Its only key is `reason`, the reason of the
hold: `duplicate` or `restored`.

### `document.discarded`

A person took a waiting document out of its queue. Its original stays until its period is
over. Refers to `document_id`.

| Key | Content |
| --- | --- |
| `discard_id` | The discard |
| `queue_id` | The queue that the document left |
| `held_reason` | `duplicate` or `restored` when the document was held; `null` otherwise |
| `copies` | What became of each copy of the document, written as in `routing.undone`; empty when there was none |
| `unconfirmed` | As in `routing.started` |

A copy that Pointsman removed earlier while the document waited, such as in a discard that
did not end, is told here too.

### `document.returned`

A person returned a discarded document to a queue. Refers to `document_id`.

| Key | Content |
| --- | --- |
| `discard_id` | The discard that was taken back |
| `queue_id` | The queue where the document is now: the one it left, or the one of its input when that one no longer exists |
| `state` | `queued` or `held` |
| `held_reason` | With `held`: the reason it had before, `restored` when Pointsman came back from a snapshot after the discard, or `duplicate` when another document with the same content was routed meanwhile; `null` otherwise |
| `duplicate_of` | With `duplicate`: the other document; `null` otherwise |

### `document.moved`

A person chose an entry that opens another queue. Nothing was copied; the state of the
document, its hold and its copies are as before. Refers to `document_id`.

| Key | Content |
| --- | --- |
| `move_id` | The move |
| `from_queue_id`, `to_queue_id` | The queue that the document left, and the one where it is now |
| `entry_id`, `entry_label` | The choice |

### `document.sent_back`

A person sent a moved document back to the queue it came from. Refers to `document_id`. It has
the same keys as `document.moved`: `move_id`, `entry_id` and `entry_label` are those of the
move that was taken back, and the document went from `from_queue_id` to `to_queue_id`.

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

### `routing.started`

A person chose an entry, and nothing is copied yet. Refers to `document_id`, `routing_id` and
the `revision_id` whose route applies.

| Key | Content |
| --- | --- |
| `queue_id`, `entry_id`, `entry_label` | Where the document was, and the choice |
| `skipped` | Destinations that already received their copy from an earlier routing |
| `unconfirmed` | Only when a person went on without knowing whether earlier copies arrived: their places, as objects with `destination_id` and `chosen_folder` |

A routing ends with exactly one of the four events that follow. Each refers to `document_id`
and `routing_id`.

### `routing.done`

Every copy is delivered and verified; the document is routed. This does not say that the
receiving applications accepted it. Its only key is `copies`, a list with one object per
destination:

| Key | Content |
| --- | --- |
| `destination_id`, `final_name` | Where the copy went |
| `already_present` | `true` when the same file was there before Pointsman |
| `delivered_earlier` | `true` when an earlier routing delivered it. Nothing says that it is still there |

### `routing.refused`

A destination was not ready, and nothing was copied. The document is back in its queue. Its
only key is `reasons`, a list of objects with `destination_id` and `code`: `missing`,
`marker_missing`, `not_a_directory`, `not_writable` or `staging_unusable`; and, where a person
chooses a folder, `folder_missing` (the chosen name is no folder that can be chosen now),
`subfolder_unusable` (a file or a link has the name of the `subfolder`) or `not_readable`.

### `routing.failed`

A step failed. The document is back in its queue, partly delivered when a copy stayed.

| Key | Content |
| --- | --- |
| `failed_step` | Place of the step in the route, from 0; `null` when no step of the route failed, but a check of a destination or the removal of an earlier copy |
| `destination_id` | The destination concerned; `null` for `source_unreadable` |
| `code` | `io_error`, `verify_mismatch`, `timeout`, `name_taken`, `name_exhausted`, `publish_unsupported` or `source_unreadable` |
| `phase` | `stage` until every copy is verified, then `publish` |
| `final_name` | With a name that caused the failure: that name |
| `removed` | Destinations whose copy was removed again |
| `kept` | Copies that stayed, as objects with `destination_id`, `final_name` and `why`: `not_allowed`, `missing`, `changed`, `io_error`, or `unchecked`: a folder did not tell whether the file is also another copy |
| `uncertain` | Destinations that may or may not have received their copy |

### `routing.incomplete`

Pointsman stopped during the routing, and found it at its next start. The document is back in
its queue; nothing is resumed.

| Key | Content |
| --- | --- |
| `copies` | Copies that were finished, as objects with `destination_id`, `final_name` and `state`: `present`, `gone` or `changed` |
| `parts_removed` | Number of temporary files deleted |
| `probed` | Number of steps that were looked up at their destination, because the stop left open how they ended |
| `uncertain` | Destinations that may or may not have received their copy |

### `routing.settled`

Pointsman found out what had become of a step that an earlier routing left open. Refers to
`document_id` and to the `routing_id` of that routing.

| Key | Content |
| --- | --- |
| `destination_id`, `final_name` | The copy in question |
| `state` | `not_published`, `present`, `gone`, `changed` or `removed` |

### `routing.undone`

A person undid the routing: the document is back in a queue. Refers to `document_id` and to
the `routing_id` that was undone. Written once, when the undo ends.

| Key | Content |
| --- | --- |
| `undo_id` | The undo |
| `queue_id` | The queue where the document returned |
| `copies` | What became of each copy of the document, as objects with `copy_id`, `destination_id`, `final_name` and `outcome`: `removed`, `left`, `gone`, `changed` or `already_present` (the same file was there before Pointsman) |

A copy that an earlier undo of the same routing removed before it stopped is told here too.

### `routing.undo_incomplete`

An undo began and did not end. The document stays routed, and a person can start the undo
again. Refers to `document_id` and to the `routing_id` that was to be undone.

| Key | Content |
| --- | --- |
| `undo_id` | The undo |
| `code` | `restarted` (Pointsman stopped meanwhile), `removal_failed` or `internal_error` |
| `destination_id` | With `removal_failed`: where the copy may still be; `null` otherwise |

### `copy.removed`

Pointsman deleted its own unchanged copy. This event and the next three refer to
`document_id` and to the `routing_id` that delivered the copy.

| Key | Content |
| --- | --- |
| `copy_id`, `destination_id`, `final_name` | The copy |
| `confirmed_by_person` | `true` when a person asked for it, `false` after a failed routing, or in an undo or a discard where `allow_delete` is on |

When another document that waits, or that was discarded, had found this same file at its
destination (`already_present`), its copy went with the file: it gets the same event, with `confirmed_by_person` `false`, and its next
routing makes the copy again.

### `copy.left`

A person routed the document with an entry that leaves out this copy, undid its routing or
discarded the document, and the copy stayed. Its keys are `copy_id`, `destination_id` and `final_name`.
When a later `routing.done` names the copy with `delivered_earlier`, it is wanted there again.

### `copy.gone`

A delivered copy is no longer at its path: it was taken, moved or deleted. It still counts as
delivered. Its keys are `copy_id`, `destination_id` and `consumer`, what the destination was
said to do with its files.

### `copy.changed`

Another content is at the path of a delivered copy. Pointsman never deletes it, and the copy
still counts as delivered. Its keys are `copy_id` and `destination_id`.

### `incident.opened`

Something needs a person. Refers to `document_id` and to the `routing_id` it comes from,
except for `snapshot_failed` and `purge_failed`, which refer to nothing. While an incident is open, the same
problem opens no other one.

| Key | Content |
| --- | --- |
| `incident_id` | The incident |
| `kind` | `correction_needed`: a copy stays downstream, or was taken or changed there, after an undo, a discard or a routing with another entry. `undo_incomplete`: an undo did not end. `route_not_completed`: a routing was refused, failed or was cut short. `routing_overdue`: a routing runs longer than its deadlines allow. `copy_not_taken`: a copy is still there after the delay of its destination. `snapshot_failed`: a snapshot failed or was skipped. `purge_failed`: a nightly deletion failed |
| `copy_id`, `destination_id` | The copy in question, for `correction_needed` and `copy_not_taken`; `null` otherwise |

### `incident.resolved`

An incident was closed. Its keys are those of `incident.opened`, and `answer`.

| Key | Content |
| --- | --- |
| `answer` | What a person said of the copy: `removed_there` (it no longer counts as delivered, only for `correction_needed`) or `kept_there`. `null` when Pointsman closed the incident by itself |

Pointsman closes an incident in the transaction of what ends it: it removed the copy, or a
new routing counts on it (`correction_needed`); the undo ended (`undo_incomplete`); the
document was routed or discarded (`route_not_completed`); the routing ended
(`routing_overdue`); the copy is no longer `present`, its document was discarded, or a new
configuration gives it more time or no delay (`copy_not_taken`); a snapshot was written, or
snapshots were turned off (`snapshot_failed`); a night of deletions had no failure, or they
were turned off (`purge_failed`).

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

### `purge.done`

A nightly deletion ended. Written for each of the three kinds that had something to delete;
also when it failed on the way, with what it did.

| Key | Content |
| --- | --- |
| `kind` | `originals`, `fingerprints` or `journal` |
| `removed` | How many files, fingerprints or events were deleted |

### `alert.sent`

The mail server accepted an email. The key `email` tells which one.

For the email about an incident, the event refers to the `document_id` and the `routing_id`
of the incident, when it has them.

| Key | Content |
| --- | --- |
| `email` | `incident` |
| `incident_id` | The incident that the email is about |
| `kind` | Kind of the incident, as in `incident.opened` |

For the email about new documents, the event refers to no document.

| Key | Content |
| --- | --- |
| `email` | `arrival` |
| `count` | How many documents waited when the email left: the number that it told |

For the digest, the event refers to no document either. It holds the numbers that the digest
told.

| Key | Content |
| --- | --- |
| `email` | `digest` |
| `waiting` | How many documents waited when the digest left, the held ones included |
| `held` | How many of them were held |
| `not_taken` | The files present in the inputs but not taken: a table from the reason to the number of files. The reasons are `waiting`, `low_space`, `possibly_incomplete`, `zero_byte`, `subfolder`, `ignored`, `unreadable_name` and `unreadable`; a reason without file is absent |
| `incidents` | The open incidents: a table from the kind, as in `incident.opened`, to the number of incidents; a kind without incident is absent |

An attempt that fails writes no event: every page tells that emails wait. A test email and a
change of the password of the mail server write none either. The event holds no address.

### `system.restored`

Pointsman started on the data of a snapshot.

| Key | Content |
| --- | --- |
| `snapshot_at` | Time of the snapshot, written like `at` |
| `held` | Number of documents it now holds for that reason |
