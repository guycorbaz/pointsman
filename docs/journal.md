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

## Kinds

### `revision.activated`

A configuration revision was stored and became the active one. Refers to `revision_id`.

| Key | Content |
| --- | --- |
| `number` | Number of the revision |
| `source` | `import` from the web page, or `cli` |
| `schema` | Schema of the configuration |
