---
title: "Pointsman v1 — Architecture Spine"
template: arch-spine
version: 1.0.0
status: final
created: "2026-12-11"
updated: "2026-12-11"
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/tickets.toml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - Kesh repository (~/devel/kesh): Cargo.toml, Dockerfile, rust-toolchain.toml
  - crates.io API and static.rust-lang.org, read 2026-12-11 (versions in Stack)
---

# Pointsman v1 — Architecture Spine

## Table of Contents

- [Context and inherited invariants](#context-and-inherited-invariants) — what this spine obeys
- [Coupling radar](#coupling-radar) — cross-epic signals from the saved notes
- [Design paradigm and boundaries](#design-paradigm-and-boundaries) — one process, modules, dependency direction
- [Invariants and decisions](#invariants-and-decisions) — AD-1 to AD-20: stack, configuration, intake, store, queues, journal
- [Consistency conventions](#consistency-conventions) — names, IDs, times, errors
- [Stack](#stack) — pinned versions
- [Structural seed and operations](#structural-seed-and-operations) — container, volumes, backups, scaffold, ERD
- [Contract index](#contract-index) — where shared contracts live
- [Capability map](#capability-map) — epic to module and AD
- [Explicitly deferred decisions](#explicitly-deferred-decisions) — what waits for an epic
- [Open questions](#open-questions) — to verify on the NAS or ask

## Context and inherited invariants

Spine for the [Pointsman v1 initiative](../initiative-pointsman-v1.md) and its [PRD](../prd-pointsman/prd-pointsman.md). No parent `arch-enterprise`. Greenfield: the repository holds no code yet. The [Kesh](https://github.com/guycorbaz/kesh) project is a reference for the release pipeline (build on tag, smoke test, push), not a convention to ratify.

Stakes: launch. Pointsman runs in a household and must also run in an SME (initiative Notes, 2026-12-11). One developer builds it.

OKR bounds every AD is checked against:

| OKR | Passable | Good | What it asks of the architecture |
| --- | --- | --- | --- |
| Routed through Pointsman (OKR-1) | 80 % | 95 % | Triage fast enough to beat copying by hand: median ≤ 30 s per document (counter-metric) |
| Found missing (OKR-2) | ≤ 1 / month | 0 over 3 months | No lost copy, no silent half route |
| Correct routing (OKR-3) | ≤ 5 / 100 | ≤ 2 / 100 | Undo and re-route recorded in the journal |
| Failures surface (OKR-4) | < 24 h | < 1 h | Incident to email without a person watching |
| Set up by someone else (OKR-5) | outside person, helped | outside person, alone | One image, one Compose file, one configuration, no extra service |

Inherited invariants, by handle: all or nothing (INV-1), verified release (INV-2), no silent double routing (INV-3), when in doubt nothing (INV-4), destination check (INV-5), only the configured subfolder (INV-6), stable files only (INV-7), actor recorded (INV-8), no hidden half route (INV-9), retained originals (INV-10), configuration only (INV-11), no secrets shipped (INV-12), data stays inside (INV-13), content-free alerts (INV-14).

Shared nouns are used verbatim from the PRD [Shared nouns and seams](../prd-pointsman/prd-pointsman.md#shared-nouns-and-seams): Input, Document, Internal store, Fingerprint, Fingerprint index, Queue, Entry, Route, Destination, Option list, Retained original, Actor, Journal, Incident. This spine adds four technical names: **Routing** (one execution of a route on one document), **Step** (one action of a routing), **Claim** (a person's lease on a document in a queue), **Outbox** (alerts waiting to be sent).

## Coupling radar

Cross-cutting signals swept from the PRD Epic map saved notes and the initiative Notes:

| Signal | Source | Epics that touch it | Settled by |
| --- | --- | --- | --- |
| Configuration format set by E02 and edited in the web configurator from E02; every later epic adds settings and validation | E02, E05 notes; initiative decision on linear build | E02–E07 | AD-5, AD-6, AD-20 |
| Queue model with nested queues, Held state, undo | PRD state diagram; E03, E04 | E02, E03, E04, E05 | AD-10, AD-15 |
| Journal records the actor; implicit actor until E06; agent actor in v2 | INV-8; initiative assumption | E02, E03, E06, (E08) | AD-14 |
| Incidents from E03 feed emails in E06 | E03 description; E06 | E03, E06 | AD-12, AD-16 |
| Retention, fingerprint index and journal rotate separately | PRD scope; fiche | E03, E05 | AD-13 |
| Two triagers see different documents | E06 note | E02, E06 | AD-15 |
| Self-contained page, no external resource | E01-REQ-13; INV-13 | E01–E07 | AD-2, AD-3 |
| UI in English and French | CAP-10 | E01–E06 | AD-4 |
| Undo removes copies it can and states which destination consumed the file | E03 note | E02, E03 | AD-11, AD-18 |
| Option list subfolder created when missing, never the option folder | E04 note; INV-6 | E04 | AD-11 |
| An entry is removable only when its queues are empty; history stays readable | E05 note | E02, E05 | AD-6, AD-13 |
| Store, index and configuration in the NAS backups | E07 note | E01, E07 | AD-5, AD-17 |

## Design paradigm and boundaries

**Paradigm: a modular monolith.** One Rust binary, one process, one container. Inside the process, long-lived tokio tasks do the background work; SQLite holds every record; the file system holds document bytes. No message broker, no second container, no external database.

Modules (one crate, modules under `src/`):

| Module | Owns | May call |
| --- | --- | --- |
| `config` | Configuration types, validation, TOML import and export; the live configuration snapshot | — |
| `store` | The SQLite database, migrations, configuration revisions, document files in the internal store, every state transition | `config` (types) |
| `intake` | Polling inputs, stability check, moving files into the internal store | `store`, `config` |
| `routing` | The route executor, destination checks, copy and verify, undo | `store`, `config` |
| `queues` | Queue views, claims, option lists read from the file system | `store`, `config` |
| `alerts` | The outbox, the mailer, the digest | `store`, `config` |
| `auth` | Actors, users, sessions, roles (E06) | `store` |
| `i18n` | Fluent bundles and the lookup helper | — |
| `web` | axum router, handlers, askama templates, embedded assets | every module above except `store` directly |
| `jobs` | Scheduler for retention purge, journal rotation, digest | `store`, `alerts` |

```mermaid
flowchart TD
    web --> queues
    web --> routing
    web --> auth
    web --> config
    web --> i18n
    jobs --> alerts
    jobs --> store
    intake --> store
    queues --> store
    routing --> store
    alerts --> store
    auth --> store
    intake --> config
    queues --> config
    routing --> config
    alerts --> config
    store --> config
```

Core entity ownership: `store` is the only module that reads or writes SQLite and the document files. Every other module goes through `store` functions.

Telemetry hooks for the OKRs, all read from the journal (no external telemetry, INV-13):

| Measure | Signal |
| --- | --- |
| OKR-1 routed documents per month | `routing.done` events |
| OKR-3 undo and re-route | `routing.undone` events, and a `routing.done` on a document that already had one |
| OKR-4 failure to email | `incident.opened` time against the outbox `sent_at` of its email |
| Triage time counter-metric | `claim.taken` time to `routing.started` time, per document |

## Invariants and decisions

### AD-1 — One binary, one container, no extra service

- **Binds:** all
- **Prevents:** a second container (database, broker, front-end server) that an outside installer must also run, breaking OKR-5.
- **Rule:** Pointsman ships as one binary in one image. The image runs no other process.
- **Why:** an SME installs one image and one Compose file (OKR-5); the load is 10 to 30 documents per week.

### AD-2 — Server-rendered HTML with htmx, no JavaScript build

- **Binds:** E01, E02, E04, E05, E06
- **Prevents:** a single-page application and a Node toolchain arriving mid-initiative; two rendering styles side by side.
- **Rule:** axum serves HTML rendered by askama templates. htmx, vendored into the binary, swaps page fragments. The repository holds no `package.json`.
- **Rule:** custom JavaScript stays in small files under `assets/js/`, embedded into the binary, with no bundler.
- **Why:** one developer; askama checks templates at compile time; the queue, preview, history and configurator screens are forms and lists. Kesh's Svelte front end costs a second build chain Pointsman does not need.

### AD-3 — Nothing leaves the network except the alert email

- **Binds:** all
- **Prevents:** a page loading a font, script or style from a CDN; an update check; remote logging (INV-13).
- **Rule:** the binary embeds every asset with rust-embed. Every response carries `Content-Security-Policy: default-src 'self'`.
- **Rule:** the only outbound connection Pointsman opens is to the configured SMTP server.

### AD-4 — Every UI string through Fluent from E01

- **Binds:** E01–E07
- **Prevents:** hard-coded English strings that E06 must hunt down to add French.
- **Rule:** templates and handlers take every user-facing string from Fluent files `locales/en/*.ftl` and `locales/fr/*.ftl`, embedded in the binary.
- **Rule:** a CI test fails when a key exists in one language and not the other.
- **Rule:** names and descriptions written in the configuration (entries, queues, destinations) show as written; Pointsman does not translate them.
- **Why:** Fluent handles French plurals; Kesh already uses it, so the knowledge carries over.

### AD-5 — The configuration lives in SQLite as whole revisions (OQ-3)

- **Binds:** E02–E07
- **Prevents:** two sources of truth (a file edited by hand while the web UI saves elsewhere); a schema migration each time an epic adds a setting; a routing that cannot say which configuration ran it.
- **Rule:** the database holds the configuration as a list of revisions. Each revision is one whole configuration, stored as canonical TOML text, with its actor and time.
- **Rule:** Pointsman never changes a stored revision. Each save from the configurator, and each import, adds a new revision; one revision is active.
- **Rule:** one function, `store::activate_revision`, adds and activates every revision: import, configurator save, reactivation and schema conversion all call it.
- **Rule:** `activate_revision` runs the pure validation of `config`, then a state check, then adds the revision, in one transaction. IF either check fails, THEN Pointsman adds nothing and shows each error with its field or line.
- **Rule:** the state check refuses a revision that removes an input, queue, entry or destination still referenced by a document in `queued`, `held` or `routing`.
- **Rule:** WHEN `activate_revision` commits, Pointsman swaps the live configuration snapshot at once, without a restart. The next intake scan, the next page and the next routing use the new revision.
- **Rule:** a routing already running finishes with the revision it started with. Every routing records the revision that ran it.
- **Rule:** no configuration setting needs a restart. Settings that cannot change while the process runs (the listening port) are environment variables of the container, not configuration.
- **Rule:** IF a revision shortens `retention_days`, `fingerprint_days` or the journal retention, THEN the configurator asks for confirmation before saving; the next purge deletes for good.
- **Rule:** the administrator can make an earlier revision active again; Pointsman converts it to the current schema and adds it as a new revision.
- **Rule:** `config` holds one conversion function per schema step (`1 → 2`, `2 → 3`), applied in a chain. A new optional key with a default does not change `schema`; a renamed, removed or restructured key does, and adds a conversion.
- **Rule:** WHEN a new Pointsman version changes the configuration schema, Pointsman converts the active revision into a new revision at start, with actor `system`. Older revisions stay readable as text.
- **Rule:** IF the active revision is invalid at start, THEN Pointsman starts, routes nothing, and shows the errors to the administrator.
- **Rule:** the configuration holds no secret and no user. The SMTP password lives in a separate database table, entered in the web UI (E06), and never appears in a revision or an export. Users live in the database (AD-14).
- **Why:** the web UI is the normal way to configure (E05, OKR-5). Whole revisions keep the history, allow a rollback, tie each routing to its configuration, and let an epic add a setting without a migration. Comments give way to `description` fields.

### AD-20 — A web configurator from E02; TOML is the exchange format

- **Binds:** E02, E05, E06, E07
- **Prevents:** a configuration that needs a shell or a hand-written file to change; a configurator built in one block at E05 for settings three epics already fixed; an install that cannot be repaired when the UI does not start.
- **Rule:** the web UI is the way to configure Pointsman. From E02, a configurator page edits every setting E02 introduces: inputs, destinations, queues, entries and their routes. Each save adds a revision (AD-5).
- **Rule:** each later epic adds its own settings to the configurator in the change that introduces them (AD-6).
- **Rule:** from E02, the same page imports a TOML file as a new revision and exports the active revision as TOML.
- **Rule:** E05 completes the configurator: dry run of a route on a queued document, revision history and rollback, the rules for removing an entry.
- **Rule:** WHEN the database holds no revision, the web UI shows only the configurator, open on an empty configuration.
- **Rule:** import and configurator save use the same validation code.
- **Rule:** the command `pointsman config import -` (through `docker exec`) exists for repair only. The documentation presents it as a last resort.
- **Rule (E06):** only the administrator role may import, export or save a configuration.
- **Why:** an outside installer configures from the browser (OKR-5). An exported file serves as a readable backup, as the example in the repository (`examples/pointsman.toml`, placeholders only, INV-12) and as the documentation's reference.

### AD-6 — Configuration shape: named objects referenced by id

- **Binds:** E02–E07
- **Prevents:** entries that repeat destination paths; two epics adding the same setting under different names; typos ignored silently.
- **Rule:** a configuration declares arrays of tables, each item with a stable `id` (lowercase ASCII, `-` between words): `[[input]]`, `[[destination]]`, `[[queue]]`, `[[entry]]`, `[[option_list]]`. Settings for the whole install sit in `[store]`, `[journal]`, `[smtp]`, `[alerts]`.
- **Rule:** an input names the queue its documents enter. An entry names the queue it shows in and either a route (an ordered list of actions referring to destinations by `id`) or a queue it opens. A route never holds a condition.
- **Rule:** a configuration starts with `schema = 1`. Every table rejects unknown keys.
- **Rule:** the journal stores the `id` and the label of an entry at routing time, so the history stays readable after the entry is removed.
- **Rule:** an epic that adds a setting adds it to the schema, to the validation, to the configurator, to `examples/pointsman.toml` and to `docs/configuration.md` in the same change.

Sketch of the exchange format, not a contract (E02 owns the exact keys):

```toml
schema = 1

[[input]]
id = "a-traiter"
path = "/inputs/a_traiter"

[[destination]]
id = "kesh-famille"
path = "/dest/kesh-famille"

[[destination]]
id = "paperless"
path = "/dest/paperless"

[[queue]]
id = "inbox"
label = "À traiter"

[[entry]]
id = "compta-famille"
queue = "inbox"
label = "Comptabilité famille"
description = "Facture ou ticket du ménage : Kesh famille et Paperless"
route = [
  { copy = "kesh-famille" },
  { copy = "paperless" },
  { release = true },
]
```

### AD-7 — Intake by polling and a quiet period (OQ-4)

- **Binds:** E02, E03, (E09)
- **Prevents:** a half-written scan taken (INV-7); a file still changing when a consumer reads its copy; an install limited to one input folder.
- **Rule:** the configuration declares one or more inputs (`[[input]]`). The `intake` task lists each input every `scan_interval` seconds. It never uses inotify.
- **Rule:** `intake` takes a file only when its size and modification time are unchanged for `quiet_period` seconds across at least two scans.
- **Rule:** `intake` skips names starting with `.` or `~$`, and names matching the input's configured `ignore` patterns. Pointsman ships no default pattern beyond those two (INV-11).
- **Rule:** `intake` copies the file into the internal store and hashes the copy. It then checks the source size and modification time again. IF either changed, THEN `intake` discards the copy and waits for the next quiet period.
- **Rule:** `intake` deletes the source only after the copy is fsynced and its document row is committed. The row records the source path, size and modification time.
- **Rule:** IF a source file matches a document row by path, size, modification time and fingerprint, THEN `intake` deletes the source and creates no document. This covers a crash between the commit and the deletion.
- **Rule:** IF the fingerprint of a new document is in the fingerprint index, or belongs to a document not yet `expired`, THEN `intake` sets the new document to `held` (INV-3).
- **Rule:** `scan_interval` and `quiet_period` are settings of each input. Defaults: `scan_interval = 10`, `quiet_period = 60` (seconds).
- **Why:** inputs are local folders on the NAS, bind-mounted into the container. A 60 s quiet period gives a wide margin against a file still being written; at 10–30 documents a week, the minute costs nothing to triage time. With a quiet period of a minute, inotify would gain nothing, and polling works the same on any mount another installer uses. A file that reappears after its deletion (Synology Drive, risk R1) matches a live document or the index, and is held (INV-3).

### AD-8 — SQLite is the single record

- **Binds:** E02–E06
- **Prevents:** queue state in folders, journal in log files and index in a JSON file drifting apart after a crash.
- **Rule:** one SQLite database, `/data/pointsman.db`, in WAL mode, holds the configuration revisions, documents, queues membership, routings, steps, the journal, the fingerprint index, incidents, users, sessions, claims and the outbox.
- **Rule:** only the `store` module opens the database. One connection writes; writes run on a blocking thread, never on the async runtime.
- **Rule:** migrations are numbered SQL files in `migrations/`, applied at start, never edited after release.
- **Why:** transactions give INV-1 and INV-9 their footing; one file is one backup line (E07).

### AD-9 — Document identity and the internal store layout

- **Binds:** E02–E06
- **Prevents:** two documents with the same content overwriting each other; file names used as keys.
- **Rule:** each document gets a UUIDv7 at intake. Its bytes live at `/data/documents/<uuid>`. The original file name lives in the database.
- **Rule:** the fingerprint is the SHA-256 of the original bytes, stored as lowercase hex.
- **Rule:** intake writes to `/data/tmp/` and renames into `/data/documents/`; both are on the same volume.
- **Rule:** `/data` sits outside every synchronized folder (PRD Internal store).

### AD-10 — Queues are rows, states change in one place

- **Binds:** E02–E05
- **Prevents:** a queue implemented as a folder; two epics changing a document's state by different paths and forgetting the journal.
- **Rule:** a document row holds `queue_id` and `state`. States are the PRD's: `queued`, `held`, `routing`, `routed`, `expired`.
- **Rule:** an entry that opens a queue changes `queue_id`; the state stays `queued`.
- **Rule:** every state change goes through one `store` function. That function writes the journal event in the same transaction.

```mermaid
stateDiagram-v2
    [*] --> queued: intake
    queued --> held: fingerprint in index or on a live document
    held --> queued: person confirms
    queued --> queued: entry opens a queue
    queued --> routing: actor chooses an entry
    routing --> routed: every step verified
    routing --> queued: step failed, destination missing, or restart (incident)
    routed --> queued: undo
    routed --> expired: retention over
    expired --> [*]
```

### AD-11 — One executor, write-ahead routing, copy then verify then rename

- **Binds:** E02–E05
- **Prevents:** two routings racing on the same destination; a copy reported done but never verified (INV-2); a consumer taking a partial file.
- **Rule:** one `routing` task runs one routing at a time, from a channel.
- **Rule:** before the first copy, the executor writes the routing and its planned steps with state `running`.
- **Rule:** before the first copy, the executor checks that every destination folder exists and is writable. A destination may name a marker file that must also exist. IF a check fails, THEN the executor refuses the routing with state `refused` and opens an incident (INV-5).
- **Rule:** for each copy, the executor writes `.pointsman-<uuid>.part` in the destination, fsyncs it, reads it back, compares its SHA-256 with the fingerprint, then renames it to the final name.
- **Rule:** IF the final name exists with the same fingerprint, THEN the executor counts the step as done. IF it exists with other content, THEN the executor adds ` (2)`, ` (3)` and so on before the extension. The executor never overwrites.
- **Rule:** IF a step fails, THEN the executor deletes the copies this routing made whose fingerprint still matches, sets the routing to `failed`, returns the document to its queue and opens an incident (INV-1).
- **Rule:** the incident lists each copy the executor could not delete, because a consuming destination (such as a Paperless consume folder) already took it.
- **Rule:** WHEN every step is verified, the executor sets the routing to `done` and adds or refreshes the fingerprint in the fingerprint index.
- **Rule:** routing states are `running`, `done`, `failed`, `refused`, `incomplete` and `undone`; no epic adds another without amending this AD.
- **Rule:** the executor creates only the option list's configured subfolder, inside an existing option folder (INV-6).
- **Why:** with 30 documents a week, one executor costs nothing and removes every race.

### AD-12 — Restart reports, never resumes (INV-9)

- **Binds:** E02, E03, E06
- **Prevents:** a half route resumed silently, or forgotten.
- **Rule:** at start, `store` finds every routing in `running`. For each, it marks the routing `incomplete`, lists the steps done, returns the document to its queue and opens an incident.
- **Rule:** the executor does not delete the finished copies an incomplete routing left; the incident lists them for a person to judge.
- **Rule:** at start, the executor deletes the `.pointsman-<uuid>.part` files of every incomplete routing.
- **Note:** the PRD Epic map says E03 "resumes" routes; the initiative follows INV-9 until the PRD is corrected. This AD follows INV-9.

### AD-13 — Three records, three retentions

- **Binds:** E02, E03, E05
- **Prevents:** a journal purge that empties the fingerprint index; a retention purge that breaks the history.
- **Rule:** retained originals (`[store] retention_days`, default 30), the journal (`[journal] retention_days`) and the fingerprint index (`[store] fingerprint_days`, default 365) each have their own setting and their own purge in `jobs`.
- **Rule:** the index holds one row per fingerprint with the time of its last `done` routing. The index purge removes only rows whose last routing is older than `fingerprint_days`. No other purge touches the index.
- **Rule:** the retention purge deletes the file and sets the document to `expired`; the row stays as long as the journal references it.
- [ASSUMPTION: the journal default is 365 days; the PRD names no default.]

### AD-14 — Every mutation carries an Actor

- **Binds:** E02–E06, (E08)
- **Prevents:** E06 retrofitting the actor into every handler; journal rows without an actor (INV-8).
- **Rule:** every handler that changes state takes an `Actor` extractor. Every `store` mutation takes an `Actor` argument.
- **Rule:** until E06, the extractor returns one implicit actor, `local`. E06 replaces the extractor with a session lookup; handlers do not change.
- **Rule:** an `Actor` is a kind (`person`, `system`, later `agent`) and an id. `system` covers start-up work, purges and schema conversion. The journal stores both.
- **Rule (E06):** WHEN no user exists, the web UI shows only a page that creates the first administrator.
- **Rule (E06):** passwords are hashed with Argon2id; sessions live in the database; the session cookie is `HttpOnly` and `SameSite=Strict`.

### AD-15 — Claims keep two triagers apart

- **Binds:** E02, E04, E06
- **Prevents:** two people routing the same document at once.
- **Rule:** opening a document in a queue view takes a claim for that actor, with a lease of five minutes renewed while the page stays open. The journal records `claim.taken`.
- **Rule:** the queue view offers the oldest unclaimed document first. Choosing an entry checks the claim in the same transaction as the move to `routing`.
- **Why:** E02 has one actor, so claims cost nothing then; E06 gets "two triagers see different documents" without changing the model.

### AD-16 — Alerts through an outbox, content-free by type (INV-14)

- **Binds:** E03, E06
- **Prevents:** an alert email that names a document; an email lost when SMTP is down.
- **Rule:** opening an incident writes an outbox row in the same transaction. The `alerts` task sends pending rows and retries every minute.
- **Rule:** the mail builder takes only a struct of kinds and counts. That struct has no field that can hold a name, path or content.
- **Rule:** the mailer sends one email per incident and one digest per configured period; it never sends one per scan cycle.
- **Check:** retry every minute keeps incident-to-email under 15 minutes while SMTP answers, inside OKR-4 Good (< 1 h).

### AD-17 — Container contract

- **Binds:** E01, E02, E07
- **Prevents:** a container that cannot write to the shared folders (the Paperless UID 1034 lesson); state written inside the image; copies written into an empty folder Docker created.
- **Rule:** the image runs as a non-root user. The Compose file sets `user: "<uid>:<gid>"` to the NAS account that owns the shares.
- **Rule:** two mount kinds: `/data` (database, configuration revisions and internal store), and a few parent folders (the NAS shared folders in use), mounted under `/nas/`. Inputs and destinations are paths below them, set in the web UI, so adding a destination changes no Compose file. Pointsman mounts no network share itself.
- **Rule:** the Compose file declares each bind mount with `create_host_path: false`, so a missing shared folder stops the start instead of becoming an empty folder that passes the INV-5 check.
- **Rule:** the binary listens on one port, set by the environment variable `POINTSMAN_PORT` (default 8080), and serves `/health` for the smoke test. The Docker healthcheck runs `pointsman healthcheck`, so the image needs no `curl`.
- **Rule:** the image is `linux/amd64` only.

### AD-18 — Undo removes only what still matches

- **Binds:** E03
- **Prevents:** undo deleting a file another tool or person changed.
- **Rule:** undo deletes a copy only when the file still exists at the recorded path and its SHA-256 equals the fingerprint. Otherwise undo reports the destination as consumed or changed.
- **Rule:** undo returns the document to the queue it was routed from, from its retained original.

### AD-19 — Rust toolchain and edition pinned

- **Binds:** all
- **Prevents:** CI and the developer building with different compilers.
- **Rule:** `rust-toolchain.toml` pins Rust 1.100.1; `Cargo.toml` uses edition 2024. Upgrades are deliberate pull requests.

## Consistency conventions

| Concern | Convention |
| --- | --- |
| Shared nouns | PRD nouns verbatim in code, UI keys and docs (`Document`, `Queue`, `Entry`, `Route`, `Routing`, `Step`, `Incident`) |
| Configuration ids | Lowercase ASCII, words joined by `-`; stable once used in the journal |
| Database names | `snake_case` tables in the plural (`documents`, `routings`, `steps`, `journal_events`, `fingerprints`) |
| Record ids | UUIDv7, text form |
| Times | Stored as UTC RFC 3339 text; shown in the container's `TZ` |
| Fingerprint | SHA-256, lowercase hex |
| Journal event kinds | `noun.verb_past`, for example `document.taken`, `routing.started`, `routing.done`, `routing.undone`, `incident.opened` |
| Errors | One `Error` enum per module (`thiserror`); handlers map it to an HTML error fragment with a Fluent key, never a raw message |
| Logs | `tracing` to stdout only; no remote sink (INV-13) |
| Fluent keys | `<screen>-<element>`, for example `queue-empty`, `routing-refused-missing-destination` |
| URLs | Plain paths, no API version: `/queues/{id}`, `/documents/{id}`, `/history`, `/incidents`, `/config` |
| File writes outside `/data` | Only the executor writes into destinations, and only by AD-11 |

## Stack

Versions read from crates.io, GitHub and static.rust-lang.org on 2026-12-11.

| Name | Version | Role |
| --- | --- | --- |
| Rust | 1.100.1, edition 2024 | Toolchain |
| tokio | 1.54.1 | Async runtime |
| axum | 0.8.9 | HTTP server and router |
| tower-http | 0.7.1 | Headers (CSP), compression, tracing |
| askama | 0.16.1 | Compile-time HTML templates |
| htmx | 4.0.2 | Fragment swaps, vendored |
| rust-embed | 8.14.0 | Assets, templates' static files and locales inside the binary |
| fluent-templates | 0.15.1 | Fluent lookup with embedded bundles |
| rusqlite | 0.44.0, feature `bundled` | SQLite, no system library |
| toml | 1.2.3 | Configuration exchange format, import and export |
| serde | 1.0.230 | Configuration and form types |
| arc-swap | 1.9.5 | Live configuration snapshot |
| sha2 | 0.11.3 | Fingerprints |
| uuid | 1.29.3, feature `v7` | Record ids |
| jiff | 1.1.1 | Times and time zones |
| globset | 0.4.22 | Ignore and exclusion patterns (E04) |
| lettre | 0.11.26, rustls | SMTP (E06) |
| argon2 | 0.6.0 | Password hashing (E06) |
| tracing | 0.1.44 | Logs |

Choices with a trade-off carry an AD: axum and askama with htmx (AD-2), Fluent (AD-4), configuration in SQLite with TOML exchange (AD-5, AD-20), SQLite through rusqlite (AD-8). Rejected: a Svelte or Leptos front end (second build chain, or a young framework for one developer); `rust-i18n` (weaker plural rules); `sqlx` (async gains nothing at this load; compile-time checks need a database at build time).

## Structural seed and operations

**Environments.** Developer machine (`cargo run` against local folders), CI on GitHub Actions, the NAS. No staging: tags `0.x` are pre-releases until E07.

**Deployment.** One image `gcorbaz/pointsman:<version>` on Docker Hub; one Compose file in the repository. Build stage `rust:1.100-trixie`; runtime stage `debian:trixie-slim` with `ca-certificates` only; the binary links dynamically against the glibc of both. [ASSUMPTION: trixie as base; E01 story 1 confirms the tags.]

**Operational envelope.**

| Concern | Rail |
| --- | --- |
| Load | 10–30 documents per week, peaks during archive campaigns; two concurrent triagers |
| Triage time | Server-rendered page on the LAN; target page response < 300 ms so the 30 s median depends on the person, not the tool |
| Backups | The NAS backs up `/data` (E07 install guide); it holds the configuration too. SQLite in WAL: the guide names `pointsman.db`, `-wal` and `-shm` together, or a nightly `VACUUM INTO` copy written by `jobs` [ASSUMPTION: nightly copy in `/data/backup/`] |
| Recovery | Restart is safe by AD-12; losing `/data` loses pending documents (PRD risk) |
| Metered cost | None; no paid service. SMTP belongs to the installer |
| Pre-ship gates | CI: format, clippy with warnings as errors, tests, secret scan, image build; release: smoke test on `/` and `/health`, image secret scan (E01). From E02 and E03, CI also runs fault tests: a copy that fails, a destination removed before routing, a process stopped mid-routing, a file still growing in an input (INV-1, INV-2, INV-5, INV-7, INV-9) |
| Network | LAN only; outbound SMTP only (AD-3) |

**Directory scaffold.**

```
pointsman/
├── Cargo.toml
├── rust-toolchain.toml
├── Dockerfile
├── compose.yaml
├── examples/pointsman.toml
├── migrations/            numbered SQL
├── locales/en/, locales/fr/
├── templates/             askama
├── assets/                css, htmx, small js
├── docs/configuration.md
└── src/
    ├── main.rs
    ├── config/  store/  intake/  routing/  queues/
    ├── alerts/  auth/  i18n/  jobs/  web/
```

**Core entities.**

```mermaid
erDiagram
    DOCUMENT ||--o{ ROUTING : "is routed by"
    ROUTING ||--|{ STEP : "runs"
    ROUTING ||--o| INCIDENT : "may open"
    DOCUMENT ||--o| CLAIM : "may be claimed by"
    DOCUMENT }o--o| FINGERPRINT : "matches when routed"
    JOURNAL_EVENT }o--o| DOCUMENT : "concerns"
    JOURNAL_EVENT }o--o| ROUTING : "concerns"
    INCIDENT ||--o{ OUTBOX : "is announced by"
    USER ||--o{ SESSION : "holds"
    USER ||--o{ CLAIM : "takes"
    CONFIG_REVISION ||--o{ ROUTING : "ran"
```

## Contract index

| Contract | Status | Owning epic | Canonical path |
| --- | --- | --- | --- |
| Configuration schema and TOML exchange format | Sketched here (AD-5, AD-6, AD-20); exact keys open | E02, extended by E03–E06 | `docs/configuration.md`, `examples/pointsman.toml` |
| Database schema | Not started | E02, extended by E03, E06 | `migrations/` |
| Journal event kinds | Convention only | E02, extended by E03, E06 | `docs/journal.md` |
| Fluent keys | Convention only | E01 | `locales/` |
| Compose file and volumes | AD-17 | E01, documented by E07 | `compose.yaml` |

## Capability map

| Epic | Capabilities | Modules | Governing ADs |
| --- | --- | --- | --- |
| E01 Pipeline and skeleton | CAP-13 | `web`, `i18n`, CI, Dockerfile | AD-1, AD-2, AD-3, AD-4, AD-17, AD-19 |
| E02 First switch | CAP-1, 2, 5, 6, 7 | `config`, `store`, `intake`, `routing`, `queues`, `web` | AD-5–AD-12, AD-14, AD-15, AD-20 |
| E03 Safe routing | CAP-2, 3, 4 | `store`, `routing`, `jobs` | AD-10–AD-13, AD-16, AD-18 |
| E04 Dynamic queues | CAP-5, 6 | `queues`, `routing` | AD-6, AD-10, AD-11, AD-15 |
| E05 Configuration (completes the configurator) | CAP-7 | `config`, `store`, `web` | AD-5, AD-6, AD-20 |
| E06 Users and alerts | CAP-6, 8, 9, 10 | `auth`, `alerts`, `i18n`, `web` | AD-4, AD-14, AD-15, AD-16, AD-20 |
| E07 Install for others | CAP-13 | docs, `compose.yaml` | AD-1, AD-17, AD-20 |

## Explicitly deferred decisions

| Decision | Owner | Trigger to revisit |
| --- | --- | --- |
| Exact configuration keys and validation messages | E02 `arch-epic` or story | E02 refinement |
| Table columns and indexes | E02 (then E03, E06) | First migration |
| Per-user or per-group rights on inputs, queues and destinations | Administrator with John; then E06 | Before E06 starts; AD-14 leaves room: rights would be a check on the `Actor` in `queues` and `routing` |
| Digest schedule syntax and SMTP settings other than the password (AD-5) | E06 | E06 refinement |
| Translated labels for configured entries (`label.fr`) | E06 | An SME install asks for two languages |
| Route action that copies into an option list folder and its `input` subfolder | E04 | E04 refinement |
| Reading of the OKR measures and the triage time from the journal (a page or an export) | Administrator with Sofia; then the owning epic | Before the first monthly reading after E06 |
| Preview of Office files | After v2 | PRD "later" list |
| Agent actor and MCP keys | v2 (E08) | v2 initiative |

## Open questions

- Does Paperless ignore `.pointsman-*.part` files in its consume folder, and does Kesh's import ignore them? Owner: Winston, in the panoramix trials (J2); needed by E02. If not, AD-11 stages copies in a configured folder beside the destination.
- Does iPad Safari show a whole PDF in the preview frame, or only page one? Owner: administrator, at E02; fallback is a link opening the PDF in a new tab.
- Does the container's deletion of a file in `A_traiter` reach the workstations through Synology Drive (risk R1)? Owner: administrator, in J2. AD-7 and INV-3 keep a reappearing file from being routed twice, but not from cluttering the queue.
- Upstream texts still describe the old configuration: the PRD ("configuration volume", "hand-edited configuration file"), the initiative ("in the container volume"), the E02 ticket and the E05 done-when ("without opening the configuration file"). Owner: Sofia, with John for the PRD; before E02 is refined. AD-5 and AD-20 prevail meanwhile.
- The configurator starts in E02 (administrator, 2026-12-11): the E02 ticket gains the configurator screens for its own settings, the E05 ticket keeps dry run, revision history and removal rules. Owner: Sofia; before E02 is refined.
