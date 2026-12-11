---
title: "E02: First switch — Epic Technical Design"
template: arch-epic
version: 1.1.0
status: draft
created: "2026-12-11"
updated: "2026-12-11"
epic: E02
parent: _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
sources:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/prd-epic-first-switch/prd-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md
  - Kesh repository (~/devel/kesh, commit 890ac04fe): crates/kesh-api/src/inbox_import.rs
  - crates.io API, read 2026-12-11 (rustix, serde_json, tempfile)
companions:
  - contract.yaml
  - migration-0001.sql
  - pointsman.example.toml
---

# E02: First switch — Epic Technical Design

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine) — ticket, PRD, UX, binding ADs and invariants
- [Codebase grounding](#codebase-grounding) — greenfield; what E01 leaves; the Kesh finding
- [Story seam contracts](#story-seam-contracts) — the four stories, what each gives the next, web routes
- [Data schema and migrations](#data-schema-and-migrations) — tables, indexes, three migration files
- [Component and state flows](#component-and-state-flows) — intake, routing, restart, configuration save
- [Invariants and decisions](#invariants-and-decisions) — AD-21 to AD-33
- [Stack](#stack) — three added crates
- [Spine impact and deferred](#spine-impact-and-deferred) — Contract index rows, extension points for E03–E06
- [Open questions](#open-questions) — unsettled, with owners
- [Points to agree with John and Sally](#points-to-agree-with-john-and-sally) — disagreements and dependencies
- [Assumptions](#assumptions) — inferences not yet confirmed

## Context and inherited spine

Epic ticket: [E02: First switch](../epic-first-switch.md). Epic PRD (John, draft 1.2.0): [prd-epic-first-switch](../prd-epic-first-switch/prd-epic-first-switch.md), E02-REQ-01 to E02-REQ-76 (frozen). UX (Sally, draft): [DESIGN.md](../ux-epic-first-switch/DESIGN.md), [EXPERIENCE.md](../ux-epic-first-switch/EXPERIENCE.md). Parent: [architecture spine](../../../arch-spine-pointsman/arch-spine-pointsman.md).

Owns intake (CAP-1), route execution (CAP-2), queues without nesting (CAP-5), the triage UI (CAP-6) and the configurator with TOML exchange (CAP-7). Moves routed through Pointsman (OKR-1): Passable 80 %, Good 95 %, read after E06; counter-metric median triage time ≤ 30 s.

Binding invariants: all or nothing (INV-1), verified release (INV-2), when in doubt nothing (INV-4), destination check (INV-5), stable files only (INV-7), actor recorded (INV-8), configuration only (INV-11), no secrets shipped (INV-12, for the example file), data stays inside (INV-13). This design also realizes no hidden half route (INV-9) through AD-12 and AD-29; the ticket does not list INV-9 yet (see Points to agree with John).

Inherited read-only, by handle: one binary (AD-1), htmx without a JavaScript build (AD-2), nothing leaves the network (AD-3), Fluent everywhere (AD-4), configuration as whole revisions (AD-5), web configurator from E02 (AD-20), named objects by id (AD-6), intake by polling (AD-7), SQLite single record (AD-8), document identity and store layout (AD-9), queues as rows (AD-10), one executor with write-ahead (AD-11), restart reports (AD-12), actor on every mutation (AD-14), claims (AD-15), container contract (AD-17), toolchain (AD-19). Local decisions start at AD-21: the spine ends at AD-20 and no sibling `arch-epic` exists.

## Codebase grounding

Greenfield: the repository holds no Cargo project. E01 comes first and leaves, per its [ticket](../../epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md): the crate with `src/main.rs`, an axum router serving `/` and `/health`, Fluent bundles with the CI completeness check (E01-REQ-20), embedded assets under CSP `default-src 'self'`, `POINTSMAN_PORT`, a non-root image, and CI running format, clippy, tests and secret scans. E02 builds on those and adds the modules `config`, `store`, `intake`, `routing`, `queues` and the E02 parts of `web` (spine module table).

Two facts read from outside code shape this design:

- **Kesh does not ignore temporary files.** `crates/kesh-api/src/inbox_import.rs` (Kesh commit 890ac04fe) lists the inbox top level, keeps every regular file or symlink, and moves a file whose extension is not `pdf`, `png`, `jpg` or `jpeg` to `failed/` as `UNSUPPORTED_FILE_TYPE`. It skips directories. A `.pointsman-<id>.part` file present during a Kesh import run would land in Kesh's `failed/`. Kesh imports on demand, so the window is the copy time of one file; the effect is clutter in `failed/`, not a wrong import. This answers half of the spine's open question and drives the optional `staging` folder (AD-27).
- **Paperless is unverified.** From memory, not checked: the Paperless consumer skips files whose extension it does not support, and does not recurse into subfolders by default. The spine's trial on the NAS (J2) stays the check.

## Story seam contracts

John's slice map has four stories. Build order S1, S2, S3; S4 after S1 at any point.

| Story | Gives the next stories | Contract |
| --- | --- | --- |
| S1 — Configured in the browser | `config` types, validator, canonical TOML writer, `store::activate_revision`, live snapshot, migration 0001, `Actor` extractor (`local`), journal writer, configurator routes | [contract.yaml](contract.yaml) `configuration`, `validation`, `web` (story S1); AD-21 to AD-25, AD-28, AD-31 |
| S2 — Waits in its queue with a preview | `intake` task with `scan_once`, `store::take_document`, migration 0002, claims, queue view and file serving | AD-26, AD-30, AD-32; `web` (story S2) |
| S3 — One choice copies, verified | `routing` executor, destination check, staging, publish, rollback, start-up recovery, migration 0003, routing routes, history list if kept | AD-27, AD-29; `web` (story S3) |
| S4 — Travels as TOML | Export, two-step import, CLI `pointsman config import -` | AD-22, AD-23; `web` (story S4) |

**Shared interfaces fixed here** (names are binding; signatures are the build's):

- `config::parse_toml(text) -> Result<Config, Vec<Finding>>` and `config::from_form(object kind, form pairs, active Config) -> Result<Config, Vec<Finding>>` both end in the one `config::validate(&RawConfig) -> Vec<Finding>` (AD-22).
- `config::to_canonical_toml(&Config) -> String` is the only writer of configuration text (AD-21).
- `store::activate_revision(text-or-config, source, base_number, actor) -> Result<Activation, Vec<Finding>>`, where `Activation` is `Added { number }` or `Unchanged { number }` (AD-23).
- `store::take_document`, `store::begin_routing`, `store::finish_step`, `store::end_routing`, `store::recover_at_start`: the only functions that change a document's or a routing's state; each writes its journal event in the same transaction (spine AD-10, AD-31).
- `routing::submit(document_id, entry_id, actor) -> oneshot outcome`; the executor reads the configuration from the routing's recorded revision, never from the live snapshot after `begin_routing`.
- A `Finding` is `{ severity, code, path, line?, args }`, codes and English messages in [contract.yaml](contract.yaml) `validation`.

**Web routes:** the full table is [contract.yaml](contract.yaml) `web.routes`. It follows Sally's [information architecture](../ux-epic-first-switch/EXPERIENCE.md#information-architecture) (overview at `/`, queue view at `/queues/{id}`, configurator at `/config`, object forms as fragments, preview at `/documents/{id}/file`) and the spine's URL convention.

**Example configuration:** [pointsman.example.toml](pointsman.example.toml) becomes `examples/pointsman.toml` in S1, placeholders only (INV-12). `docs/configuration.md` is written from `contract.yaml` in S1 and extended by S4 (spine AD-6).

## Data schema and migrations

Full DDL: [migration-0001.sql](migration-0001.sql), split into three files so each story owns one.

| File | Story | Tables | Indexes |
| --- | --- | --- | --- |
| `0001_config_and_journal.sql` | S1 | `config_revisions`, `journal_events` | revision `number` unique; journal by `at`, `(kind, at)`, `document_id`, `routing_id` |
| `0002_documents_and_claims.sql` | S2 | `documents`, `claims` | `(queue_id, state, taken_at)` for oldest first; `(input_id, state)` for the state check; `fingerprint` for E03; `source_path` where the source is not deleted, for crash recovery; claims by `expires_at` |
| `0003_routings_and_steps.sql` | S3 | `routings`, `steps` | routings by `(document_id, started_at)`, by `started_at`; at most one `running` routing per document (unique partial index); `running` partial index for start-up |

```mermaid
erDiagram
    CONFIG_REVISIONS ||--o{ DOCUMENTS : "active at intake"
    CONFIG_REVISIONS ||--o{ ROUTINGS : "ran"
    DOCUMENTS ||--o{ ROUTINGS : "is routed by"
    DOCUMENTS ||--o| CLAIMS : "may be claimed"
    ROUTINGS ||--|{ STEPS : "plans and runs"
    JOURNAL_EVENTS }o..o| DOCUMENTS : "concerns (no FK)"
    JOURNAL_EVENTS }o..o| ROUTINGS : "concerns (no FK)"
```

Migration rules: the runner reads `PRAGMA user_version`, applies each embedded file above it in its own transaction, and sets `user_version` to the file number. The database starts empty; E02 has no data to convert. Rollback safety: before the first release a migration may change; after a release, a fix is a new file (spine AD-8). Retention keys: none in E02; documents and routed originals stay until E03 adds the purge. Isolation key: none, one install per database.

## Component and state flows

**Intake (AD-26), one input, one scan:**

```mermaid
flowchart TD
    L[List top level of input] --> F{Regular file, UTF-8 name, not ignored?}
    F -->|no| L
    F -->|yes| S{Size and mtime unchanged for quiet_period, seen in 2 or more scans?}
    S -->|no| W[Remember observation; wait]
    S -->|yes| R{Row with same source path, size, mtime, source not deleted?}
    R -->|yes, fingerprint equal| D2[Delete source; set source_deleted_at] --> L
    R -->|no| C[Copy to data/tmp, hashing; fsync]
    C --> X{Source size and mtime still equal?}
    X -->|no| Z[Delete tmp copy; restart quiet period] --> L
    X -->|yes| M[Rename into data/documents; fsync dir]
    M --> T[take_document: row queued + document.taken, one transaction]
    T --> D[Delete source; set source_deleted_at]
    D -->|delete fails| K[document.source_kept; input shows error]
```

**Routing (AD-27), happy path and failures:**

```mermaid
sequenceDiagram
    participant W as web handler
    participant E as routing executor
    participant S as store
    participant FS as destination folders
    W->>E: submit(document, entry, actor)
    E->>S: begin_routing: queued→routing, routing running, steps planned, routing.started
    E->>FS: check each destination: folder, marker, writable, staging same device
    alt a check fails
        E->>S: end_routing refused: routing→queued, routing.refused
    else checks pass
        loop each copy step in order
            E->>FS: create_new .pointsman-<step>.part in staging folder, write, fsync
            E->>FS: reopen, read back, SHA-256 = fingerprint?
            E->>FS: hard_link to final name (no replace), remove .part, fsync folder
            E->>S: finish_step done (commit)
        end
        E->>S: end_routing done: routing→routed, routing.done
    end
    Note over E,FS: on any step failure: delete own copies still matching, remove .part, end_routing failed, routing.failed
    E-->>W: outcome
```

**Document and routing states in E02** follow spine AD-10 and AD-11 unchanged. E02 uses `queued`, `routing`, `routed` and the routing states `running`, `done`, `failed`, `refused`, `incomplete`. The schema already accepts `held`, `expired` and `undone`, so E03 adds no migration for them.

**Step states (E02):**

```mermaid
stateDiagram-v2
    [*] --> planned: begin_routing
    planned --> done: copy verified and published, or same file already present
    planned --> failed: write, verify or publish error
    done --> removed: rollback deleted the matching copy
    done --> left: rollback could not delete it (missing, changed, io error)
    planned --> [*]: routing refused or ended before the step
```

**Configuration save (AD-23):** object form → `config::from_form` builds the whole configuration from the active one plus the change → `validate` → `activate_revision` (stale check, state check, unchanged check, insert, `revision.activated`, one transaction) → snapshot swap → response. Findings re-render the form with the person's input.

**Restart (AD-29):** `store::recover_at_start` runs before the HTTP listener and the intake task start. For each `running` routing: delete its `.part` files, set steps, mark the routing `incomplete`, return the document to `queued`, write `routing.incomplete` with actor `system:startup`.

## Invariants and decisions

### AD-21 — Configuration schema 1, one canonical TOML text

- **Binds:** E02 S1, S4; E03–E06 when they add keys
- **Prevents:** the configurator and the import writing different text for one configuration; a round trip that does not compare equal; defaults changing behaviour silently between versions.
- **Rule:** schema 1 holds `[[destination]]`, `[[queue]]`, `[[input]]` and `[[entry]]` with the keys, defaults and ranges in [contract.yaml](contract.yaml) `configuration`.
- **Rule:** `config::to_canonical_toml` is the only function that writes configuration text. It writes every defaulted key with its effective value, in the fixed order of `contract.yaml`, with no comment.
- **Rule:** `store` stores the canonical text, never the submitted text. Comments in an imported file are not kept.
- **Rule:** a route is an ordered array of actions, `{ copy = "<destination id>" }` or `{ release = true }`. The route has at least one copy, each destination once, and one `release` as its last action.
- **Rule:** the keys listed under `reserved_keys` stay unknown in schema 1 until their epic adds them.
- **Why:** an explicit `release` keeps trash (E03, release only) and later actions expressible without a schema change.

### AD-22 — One validator, findings located by path and line

- **Binds:** S1, S4, the CLI import, E05 dry run
- **Prevents:** the configurator and the import accepting different files (spine AD-20); an error list that stops at the first error; messages that only English speakers get.
- **Rule:** form saves, file imports and the CLI import all call `config::validate` on a `RawConfig`. No other code rejects a configuration value.
- **Rule:** `validate` returns every finding. A finding carries a severity, a code, a 0-based configuration path and, for submitted text, a 1-based line.
- **Rule:** the parser keeps spans (`toml::Spanned` or the span-aware document API) so that a finding on an imported key has the line of that key.
- **Rule:** each code maps to the Fluent key `config-<code>` with `.` and `_` written as `-`. The English text in `contract.yaml` is normative. The story writes the French text in the same change (spine AD-4).
- **Rule:** errors block the save. Warnings (`path.missing_now`, `staging.other_device`) never block it; the configurator shows them under the field.
- **Rule:** the empty configuration (`schema = 1` alone) is valid, so the first-run checklist can save one object at a time.

### AD-23 — The configurator saves whole revisions from object forms

- **Binds:** S1, S4, E05, E06
- **Prevents:** a server-side draft that two tabs edit at once; a save that overwrites a newer revision unseen; empty revisions that clutter E05's history.
- **Rule:** each object form posts the object's fields and `base_revision`, the revision number the form was rendered from.
- **Rule:** the handler builds a whole configuration from the active revision plus the one change, then calls `activate_revision`.
- **Rule:** IF `base_revision` differs from the active revision number, THEN `activate_revision` refuses with `revision.stale`.
- **Rule:** IF the canonical text equals the active revision's text, THEN `activate_revision` adds nothing and returns `Unchanged` (E02-REQ-73).
- **Rule:** the configurator shows an existing object's `id` as read-only text. An import may still remove or rename an id; the state check (spine AD-5) protects documents in `queued`, `held` or `routing`.
- **Rule:** import runs in two requests. The check request validates and returns the findings or a summary with the canonical text in a hidden field. The confirm request validates that text again and activates it.
- **Rule:** the CLI import reads stdin, uses actor `system:cli`, skips the stale check, and runs the state check.
- **Why:** Sally's per-object forms and John's stale-save refusal (E02-REQ-60) both hold, and the database keeps no half-edited configuration.

### AD-24 — Path rules, and "loop" means a copy that comes back

- **Binds:** S1, S3, E04
- **Prevents:** a destination inside an input that feeds every copy back as a new document; an input inside the internal store; two builders reading "loop" differently.
- **Rule:** every path is absolute and normalized, outside the data directory (`POINTSMAN_DATA`, default `/data`), compared component by component.
- **Rule:** IF a destination path or a staging path equals or lies inside an input path, THEN `validate` reports `path.loop`. An input inside a destination also reports `path.loop`.
- **Rule:** IF two inputs have equal or nested paths, THEN `validate` reports `path.input_overlap`.
- **Rule:** IF two destinations, or two inputs, have the same path, THEN `validate` reports `path.duplicate`.
- **Rule:** `validate` does not touch the file system. The save handler adds `path.missing_now` warnings from a separate check.
- **Rule:** the queue loop (an entry that opens a queue leading back) is E04's check, added with `entry.opens`.

### AD-25 — Database conventions for E02

- **Binds:** S1–S3, E03, E06
- **Prevents:** two stories editing one migration file; events in one transaction sorting out of order; a CHECK constraint forcing a table rebuild when E03 adds a step state.
- **Rule:** E02 ships three migration files, one per story, applied by a runner on `PRAGMA user_version` (no added crate).
- **Rule:** `store` creates every UUIDv7 through one generator that returns strictly increasing values. Journal order is id order.
- **Rule:** CHECK constraints cover only the sets the spine closes: document states (AD-10), routing states (AD-11), actor kinds (AD-14). Step states, revision sources and journal kinds are Rust enums without CHECK.
- **Rule:** the active revision is the revision with the highest `number`. No pointer column exists. E05 reactivation adds a new revision (spine AD-5), so the rule holds.
- **Rule:** times are UTC RFC 3339 text with milliseconds and `Z`. Source modification times are integer nanoseconds.
- **Rule:** every connection sets WAL, `foreign_keys = ON`, `busy_timeout = 5000` and `synchronous = FULL`.

### AD-26 — Intake contract

- **Binds:** S2; E03 (duplicate hold), E09 (another input kind)
- **Prevents:** a half-written file taken (INV-7); a source deleted before its copy is safe; a second document after a crash.
- **Rule:** one `intake` task keeps a per-input timer of `scan_interval`. Each tick calls `intake::scan_once(input, now)`, which the tests call directly with a fake clock.
- **Rule:** `scan_once` lists the top level only. It skips directories, symlinks, names starting with `.` or `~$`, names matching the input's `ignore` globs, and names that are not valid UTF-8 (E02-REQ-76).
- **Rule:** an observation map in memory holds path, size, mtime, first scan and last change. A restart empties the map, so the quiet period starts again.
- **Rule:** `scan_once` takes a file only when its size and mtime are unchanged across at least two scans and for at least `quiet_period` seconds.
- **Rule:** intake copies the source to `<data>/tmp/<uuid>`, hashing the written bytes, then fsyncs the file. IF the source size or mtime then differs from the observation, THEN intake deletes the copy and resets the observation.
- **Rule:** intake renames the copy to `<data>/documents/<uuid>` and fsyncs `<data>/documents` before it commits the row.
- **Rule:** `store::take_document` inserts the document as `queued` in the input's queue and writes `document.taken`, in one transaction. E03 changes only this function to choose `held` (spine AD-7).
- **Rule:** intake deletes the source after the commit, then sets `source_deleted_at`. IF the deletion fails, THEN intake writes `document.source_kept` once and the queue overview shows the input in error.
- **Rule:** IF a source matches a row by path, size and mtime with `source_deleted_at` empty, THEN intake hashes the source. IF the fingerprint is equal, THEN intake deletes the source and creates no document.
- **Rule:** IF listing an input fails, THEN intake marks the input unavailable in memory, writes `input.unavailable` on the transition, and continues with the other inputs.
- **Rule:** at start, intake deletes every file in `<data>/tmp/`.
- **Rule:** `intake` keeps each input's status in memory: `ok`, `unavailable` with its reason, or `source_kept` with the document count. `web` reads it through `intake::status()` for the notices Sally specifies.

### AD-27 — Routing executor contract

- **Binds:** S3; E03 (undo, fingerprint index, incidents), E04 (option-list copy)
- **Prevents:** a consumer importing a partial file; a copy overwriting another file; a routing reported done with an unverified copy (INV-2); a half route left in place (INV-1).
- **Rule:** `store::begin_routing` checks, in one transaction, that the document is `queued` and that no other actor holds a live claim on it. It then writes the routing as `running`, its steps as `planned`, the document as `routing` and `routing.started`.
- **Rule:** IF the document is not `queued`, THEN `begin_routing` returns `NotQueued` and the page shows the current state (E02-REQ-41).
- **Rule:** each routing form carries an `attempt` UUID created when the queue view renders. `begin_routing` stores it in `routings.attempt_id` (unique). IF a POST repeats a known `attempt`, THEN the server returns that routing's outcome and starts nothing.
- **Rule:** a refused, failed or incomplete routing records its first reason code in `routings.reason` and the destination concerned in `routings.reason_destination_id`. The codes and their Fluent keys are in [contract.yaml](contract.yaml) `routing_outcomes`.
- **Rule:** before the first copy, the executor checks each destination of the route: the path is a directory, the marker exists when set, the process may write the folder (`rustix::fs::access` with `W_OK`), and the staging folder, when set, is a writable directory on the same device as the destination.
- **Rule:** IF any destination check fails, THEN the executor ends the routing as `refused` with one reason per failed destination, creates no file, and returns the document to `queued` (INV-5).
- **Rule:** for each copy, the executor creates `.pointsman-<step id>.part` with `create_new` in the staging folder (E02-REQ-74), or in the destination when no staging folder is set.
- **Rule:** the executor writes the document bytes to the `.part` file, fsyncs it, reopens it, and compares its SHA-256 with the fingerprint.
- **Rule:** the executor publishes the copy with `hard_link` from the `.part` file to the final name, then removes the `.part` file and fsyncs the destination folder. A hard link never replaces an existing name.
- **Rule:** IF the final name exists with the same SHA-256, THEN the step is `done` with `already_present`. IF the final name exists with other content, THEN the executor tries ` (2)` to ` (99)` before the extension, then fails with `name_exhausted`.
- **Rule:** the executor commits each step result before it starts the next step.
- **Rule:** IF a step fails, THEN the executor removes the `.part` file, deletes each `done` copy of this routing whose file still has the fingerprint, and marks the others `left`.
- **Rule:** after the rollback, the executor ends the routing as `failed` and returns the document to `queued`. `routing.failed` lists removed and left copies (E02-REQ-52).
- **Rule:** WHEN every copy step is `done`, the executor runs the `release` step: `store::end_routing` sets the routing `done` and the document `routed`, and writes `routing.done`.
- **Rule:** the executor keeps the original at `<data>/documents/<id>` after release; E03 adds the retention purge.
- **Rule:** `store::end_routing(done)` is the one place where E03 adds the fingerprint index update and E03 adds the incident for `failed` and `refused`, in the same transaction.
- **Why:** the hard link publishes a complete file under its final name in one step, and fails instead of overwriting. Destinations are local folders of the NAS, bind-mounted, so hard links work. The staging folder answers the Kesh finding without changing the default.

### AD-28 — Live configuration snapshot

- **Binds:** S1–S4, E05
- **Prevents:** a revision added by the CLI that the running process never sees; intake or routing running on an invalid configuration.
- **Rule:** the live snapshot is an `ArcSwap` holding the active revision's number and id, and either a valid `Config` or its findings.
- **Rule:** WHEN `activate_revision` commits in the server process, the server swaps the snapshot before it answers the request.
- **Rule:** a watcher task reads the highest revision number every 5 seconds and reloads the snapshot when the number changed, which covers the CLI import.
- **Rule:** WHILE the snapshot holds findings or no revision, intake takes no file and `routing::submit` refuses with `config_invalid`. Every page shows Sally's invalid-configuration notice.
- **Rule:** the executor reads the route and destinations from the routing's recorded revision. A new revision never changes a running routing (spine AD-5).

### AD-29 — Restart in E02: report incomplete, never resume

- **Binds:** S3; E03 (incident), E06 (email)
- **Prevents:** a document stuck in `routing` after a crash; a half route resumed silently (INV-9).
- **Rule:** `store::recover_at_start` runs before the listener and the intake task start.
- **Rule:** for each `running` routing, recovery deletes the `.pointsman-<step id>.part` files of its steps, in the staging and destination folders recorded on each step.
- **Rule:** recovery marks the routing `incomplete`, returns the document to `queued`, and writes `routing.incomplete` with actor `system:startup`, in one transaction per routing.
- **Rule:** recovery leaves finished copies in place and lists them in `routing.incomplete` (spine AD-12).
- **Rule:** the incident that spine AD-12 opens arrives with E03, through the same `end_routing` hook as AD-27.

### AD-30 — Web contract for E02

- **Binds:** S1–S4; E03 (history, undo), E05, E06 (login, roles)
- **Prevents:** a page on another site posting a configuration through the user's browser; a stored HTML or SVG file running script from Pointsman's origin; two stories naming the same screen differently.
- **Rule:** the routes are those of [contract.yaml](contract.yaml) `web.routes`. A handler that changes state takes the `Actor` extractor (spine AD-14).
- **Rule:** IF a POST carries `Sec-Fetch-Site: cross-site`, or an `Origin` whose host differs from `Host`, THEN the server answers 403 and changes nothing (E02-REQ-75).
- **Rule:** WHILE no revision exists, every GET outside `/config*`, `/health` and `/assets/*` answers 303 to `/config`.
- **Rule:** `/documents/{id}/file` serves inline only the preview allowlist in `contract.yaml`, chosen by the lowercased extension. Every other type is served as an attachment with `application/octet-stream`. The queue view labels the link "Open in new tab" for allowlisted types and "Download" for the others (E02-REQ-69).
- **Rule:** every response carries `X-Content-Type-Options: nosniff` and the CSP `default-src 'self'; frame-ancestors 'self'`.
- **Rule:** `POST /documents/{id}/route` waits up to 30 s for the outcome. After 30 s it returns a pending fragment that polls `/routings/{id}`.
- **Rule:** the entry buttons sit in one form with `hx-post`, `hx-sync="this:drop"`, `hx-indicator` pointing at the pending banner, and `hx-disabled-elt` naming the entry buttons and Skip. htmx then shows the banner and disables the buttons on tap, before the server answers, and drops a second submit while the first runs. These are plain attributes, allowed under `default-src 'self'`; `hx-on` stays banned. The banner's visibility comes from the `htmx-request` class in `assets/css`.
- **Rule:** the server is the backstop: a repeated `attempt` returns the first outcome (AD-27), and a submit for a document no longer `queued` returns `routing-already-routed`.
- **Rule:** WHEN `POST /documents/{id}/route` ends refused or failed, the response keeps the same document on screen with its entries enabled (E02-REQ-72). WHEN it ends done, the response carries the next document.
- **Rule:** before rendering a document, the queue view opens its stored file and compares the size with `documents.size`. IF the file is missing, unreadable or of another size, THEN the view renders `queue-file-unreadable` in place of the frame and keeps the entries enabled. `/documents/{id}/file` answers such a file with a 500 page carrying the same message, never a raw error.
- **Rule:** the queue view model carries the document's last routing when its state is `refused`, `failed` or `incomplete`: time, state, reason code and destination label. The view and the document list both show it (`document-last-refused` and its variants).
- **Rule:** until E06, the `i18n` layer picks the UI language from `Accept-Language`: the first of `fr` or `en` by q-value, matched on the primary subtag, English when neither appears. Responses carry `Vary: Accept-Language` and `<html lang>` matches. E06 puts a user choice ahead of this rule (E02-OQ-20).
- **Rule:** Skip (`POST /documents/{id}/skip`, E02-REQ-70) and the document list (`GET /queues/{id}/documents`, E02-REQ-71) follow `contract.yaml`.
- **Rule:** templates use no inline style or script and no `hx-on` attribute (Sally's foundation). htmx's own injected indicator style is switched off by configuration [ASSUMPTION: htmx 4 still injects one; from memory].
- **Verification item for S2:** with the real CSP header, load the queue view, tap an entry, and confirm the browser console shows no CSP violation. Confirm that htmx 4 still names `hx-sync`, `hx-indicator` and `hx-disabled-elt` as above and that its indicator style is off; adjust the attribute names if htmx 4 renamed them, keeping the behaviour.

### AD-31 — Journal contract

- **Binds:** S1–S3, E03, E05, E06, OQ-9 reading
- **Prevents:** a state change without an event (spine AD-10); two epics naming one event differently; an OKR reading that has to parse free text.
- **Rule:** the event kinds, references and `data` keys of E02 are those of [contract.yaml](contract.yaml) `journal.e02_kinds`. `docs/journal.md` is written from them in S1.
- **Rule:** only `store` writes `journal_events`. The event commits in the transaction that makes the change it reports.
- **Rule:** each event carries the actor kind and id. Until E06, a person's action carries `person:local`; start-up work carries `system:startup`; the CLI carries `system:cli`.
- **Rule:** `claim.taken` and `routing.started` give the triage time (E02-REQ-67). `document.taken` and `routing.done` give OKR-1 (E02-REQ-65, E02-REQ-66).
- **Rule:** `data` holds the original file name; the journal never leaves the install (INV-13). `data` never holds document content.

### AD-32 — Claims in E02

- **Binds:** S2, S3, E06
- **Prevents:** E06 reshaping claims; a routing started on a document another person holds.
- **Rule:** opening a document upserts a claim for the actor with `expires_at` five minutes ahead and writes `claim.taken` only when the actor held no live claim.
- **Rule:** the page renews the claim every 60 s with `POST /documents/{id}/claim`. Skip deletes the claim (E02-REQ-70).
- **Rule:** the queue view picks the oldest `queued` document of the queue whose claim is absent, expired, or held by the same actor.
- **Rule:** with the one actor `local`, two tabs share a claim. `begin_routing` still refuses the second choice because the document is no longer `queued`.

### AD-33 — Fault tests CI runs from E02

- **Binds:** S2, S3, E01 CI, E03
- **Prevents:** INV-1, INV-2, INV-5, INV-7 and INV-9 resting on manual trials only.
- **Rule:** the executor reaches destination files through a small `DestFs` trait. Production uses `std::fs`; tests wrap it with a fault plan (fail the Nth write, corrupt the read back, fail `hard_link`, stop after step N).
- **Rule:** fault tests run against real temporary folders (`tempfile`) and a real SQLite file, in `cargo test`, with no sleep: intake uses `scan_once` with a fake clock.
- **Rule:** CI runs the tests below on every pull request; a failure blocks the merge (E01-REQ-02).

| Test | Fault | Expected | Invariant |
| --- | --- | --- | --- |
| `copy_fails_second_destination` | second destination write fails | first copy deleted; routing `failed`; document `queued`; no `.part` left | INV-1 |
| `copy_already_consumed_is_reported` | first copy deleted by the test before the second fails | step `left`; `routing.failed` lists it | INV-1 |
| `verify_mismatch_never_publishes` | read back returns other bytes | no final name; routing `failed`; document `queued` | INV-2 |
| `routed_only_after_all_verified` | none | `routing.done` after both steps `done`; each final file hash = fingerprint | INV-2 |
| `missing_destination_refused` | destination folder removed before routing | routing `refused`; no file created in any destination | INV-5 |
| `missing_marker_refused` | marker file removed | as above | INV-5 |
| `readonly_destination_refused` | folder mode 0555 (CI runs as non-root) | as above | INV-5 |
| `growing_file_not_taken` | file grows between scans | not taken before `quiet_period` of stability over 2 scans | INV-7 |
| `changed_during_copy_discarded` | source changed after the store copy | no document; tmp copy removed; taken after a new quiet period | INV-7 |
| `crash_after_commit_no_duplicate` | source left after commit | next scan deletes the source; one document | INV-7 |
| `stop_mid_routing_reported_incomplete` | executor stopped after step 1 commit, process state dropped | `recover_at_start`: routing `incomplete`, document `queued`, `.part` removed, finished copy listed | INV-9 |
| `existing_name_never_overwritten` | final name exists with other content | copy published as ` (2)`; existing file unchanged | INV-1 |

- **Rule:** one end-to-end test also kills the real binary with SIGKILL during a slow copy, behind the Cargo feature `fault-injection` that release builds never enable. [ASSUMPTION: worth its cost; the in-process test covers the logic.]

**Check against the bounds.** Page responses stay under the spine's 300 ms on the LAN: every page is one indexed query on a database of a few thousand rows. One routing of a 5 MB PDF to two destinations writes, fsyncs and reads back 10 MB on local disks, well under the 30 s triage median. One executor at 30 documents per week queues nothing in practice. No AD sends data out (INV-13). No AD creates a folder (INV-6 holds before E04 exists).

## Stack

Added by E02; versions read from crates.io on 2026-12-11. Everything else comes from the spine's Stack (`globset` moves from E04 to E02 for input `ignore` patterns).

| Name | Version | Role |
| --- | --- | --- |
| rustix | 1.1.6, feature `fs` | `access(W_OK)` for the destination check (AD-27) |
| serde_json | 1.0.157 | Journal `data` objects |
| tempfile | 3.27.0, dev only | Temporary folders and database in tests (AD-33) |

## Spine impact and deferred

Recorded for the spine; this run does not edit the spine beyond the two stale passages named by the caller.

| Impact | Proposed change |
| --- | --- |
| Contract index | Configuration schema → "Settled by E02 arch-epic: [contract.yaml](contract.yaml)"; Database schema → "Settled for E02: [migration-0001.sql](migration-0001.sql)"; Journal event kinds → "Settled for E02: contract.yaml `journal`" |
| Stack | Add rustix 1.1.6, serde_json 1.0.157, tempfile 3.27.0 (dev); `globset` role: input ignore patterns from E02 |
| AD-11 | Add: copies may stage in a configured `staging` folder on the destination's device; publish by hard link. Fulfils the spine's own fallback |
| AD-11 | "opens an incident" applies from E03; in E02 the routing state and journal event carry the outcome (AD-27, AD-29) |
| Open question on `.part` files | Kesh half answered (does not ignore them; skips subfolders); Paperless still for J2 |
| AD-6 sketch | The sketch's ids and labels are household names; `examples/pointsman.toml` uses placeholders (INV-12) |

Extension points left for later epics:

| Epic | Hook | Where |
| --- | --- | --- |
| E03 | initial state `held` | `store::take_document` |
| E03 | fingerprint index, incidents | `store::end_routing` (done, failed, refused) and `recover_at_start` |
| E03 | retention purge, `[store]`, `[journal]` keys, undo, trash (relax `route.no_copy`) | `jobs`, `config` schema, `routing` |
| E04 | `entry.opens`, queue-loop check, option-list copy action | `config` schema and validator, executor action enum |
| E05 | dry run reuses `validate` and the destination check without `begin_routing`; reactivation adds a revision with source `reactivation` | `routing`, `store::activate_revision` |
| E06 | session `Actor` extractor; administrator-only `/config*`; error page reads `routings` | `web` |

Deferred to `bmad-build` per story: module file layout, askama template split, Fluent key list beyond `contract.yaml`, exact `Finding` Rust types, htmx swap targets, the claim renewal script.

## Open questions

- **Paperless and `.part` files** — does the Paperless consumer ignore `.pointsman-*.part` in its consume folder and leave subfolders alone? Owner: Winston, in the NAS trials (J2); before S3 ships. If not, the administrator sets `staging` for that destination.
- **Hard links on the NAS mounts** — do the bind-mounted shares (btrfs on Synology) accept `link(2)` from the container? Owner: Winston, J2 trial; before S3. Fallback: `renameat2(RENAME_NOREPLACE)` through rustix.
- **iPad preview** — spine open question, unchanged. Owner: administrator with Sally; before S2.
- **Zero-byte files** (E02-OQ-7) — take, skip or flag? Technically all three cost the same. Owner: administrator; before S2.
- **Folder picker** (E02-OQ-17) — a picker needs a listing route under a browse root (`/nas`). Owner: administrator for scope; Sally proposes leaving it out of E02, which I support. Before S1. Proposed contract if kept: `GET /config/folders?path=` returns subfolder names only, refuses paths outside the root and symlinks that leave it.
- **Import upload limit** — 1 MiB is set in `contract.yaml`; an SME configuration is a few kilobytes. Owner: Winston; revisit if a real file comes near it.

## Points to agree with John and Sally

**With John (epic PRD):**

| Issue | My position | Why |
| --- | --- | --- |
| INV-9 in E02 (E02-OQ-4) | Add INV-9 to E02's invariants; E02 marks `incomplete`, returns the document, removes `.part` (AD-29); the incident waits for E03 | Write-ahead without recovery leaves documents stuck in `routing`; the restart rule is cheap and its fault test is in AD-33 |
| "Loop" (E02-OQ-5) | Agree with E02-REQ-05; also refuse an input inside a destination and a staging folder inside an input (`path.loop`) | Every such path feeds copies back to intake; queue loops wait for E04 |
| Round trip and identical import (E02-REQ-15, E02-REQ-73) | Agreed: text equal to the active revision adds no revision; round trip means equal canonical texts. AD-23 applies the same rule to configurator saves | Aligned in John's latest draft and Sally's `import-no-change` |
| Missing path at save (E02-OQ-6) | Warning, never refusal (`path.missing_now`) | INV-5 refuses at routing time anyway; refusing blocks configuring while a share is down |
| Staging folder (E02-REQ-74) | Aligned: optional `staging` per destination, same device, existing folder | Kesh moves unknown files to `failed/` (verified in Kesh source) |
| Same-site changes only (E02-REQ-75) | Aligned: refuse cross-site POSTs (AD-30) | Before E06 a hostile page in any LAN browser could otherwise import a configuration |
| Invalid configuration at start (E02-REQ-19) | Intake pauses too, not only routing | Without a valid configuration there are no inputs to trust |
| Ids (E02-OQ-12) | Configurator shows existing ids read-only; import may rename, guarded by the state check | Journal stores ids; matches Sally's assumption |
| Text limits (E02-OQ-18) | Label ≤ 80, description ≤ 200 characters, one line; id ≤ 48 | Needed by the validator; numbers are mine, the administrator may change them |
| Unreadable names (E02-REQ-76) | Aligned: skipped, input shown in error | A name that cannot be stored as text cannot be journaled or recreated |
| Unreadable stored file (E02-OQ-16) | Queue view checks the file and shows `queue-file-unreadable`; a routing fails with `source_unreadable` | Sally's treatment; settled in AD-30 |
| UI language before E06 (E02-OQ-20) | `Accept-Language`, English by default (AD-30) | Settled with Sally; French strings exist from E01 (AD-4) |
| Recent routings (E02-REQ-68, E02-OQ-8) | Feasible at low cost: `GET /history`, read-only, the URL E03 extends with undo | Scope is the administrator's; Sally's spine now carries it as conditional |
| Removal overlap with E05 (E02-OQ-9) | E02 owns the integrity refusal (`state.in_use`); E05 the entry removal rules | Spine AD-5 binds `activate_revision` from E02 |

**With Sally (UX):**

| Issue | My position | Why |
| --- | --- | --- |
| Per-object save adds a whole revision | Adopted (AD-23); empty and partial configurations are valid | Fits the first-run checklist |
| Stale form check (her rule 6) | Adopted: hidden `base_revision`, `revision.stale` | Same as John's E02-REQ-60 |
| Import identical to active | Adopted: no revision added (E02-REQ-73) | John's frozen PRD agrees |
| Export file name | Adopted `pointsman-config-rev-<n>-<yyyy-mm-dd>.toml`; `number` column provides `<n>` | Her point for me |
| Preview URL | `/documents/{id}/file`, her assumption | Adopted |
| Preview types | Inline: PDF, JPEG, PNG, GIF, WebP; TIFF, HEIC and others download | Serving other types inline risks script in Pointsman's origin; John's E02-OQ-13 |
| Release step | Fixed last row in the editor; explicit `{ release = true }` in TOML | Her Q-6; keeps trash expressible in E03 |
| Error mapping | Findings carry a whole-configuration path; a finding inside the edited object goes under its field, others to the summary with a link | Her rule 5 |
| Recent routings page | `/history` with nav label "Recent routings" only if E02-REQ-68 stays | Aligned with her conditional surface |
| Input state on screen (her point) | `intake` keeps each input's status in memory (ok, unavailable with reason, source kept); `web` reads it through `intake::status()` (AD-26) | No table needed; the journal keeps the transitions |
| Partial configuration (her point) | Confirmed: `schema = 1` alone is valid; no minimum count (AD-22) | Her first-run checklist saves one object at a time |
| Folder picker | Possible; needs a listing route and a scope decision | Open question above |
| Error codes and keys | `config-<code>` keys from `contract.yaml`; validator codes own the `config-<code>` names, so UI labels in the `config-` namespace must not reuse a code's name | Aligned: her latest microcopy uses the contract keys and adds `routing-refused-staging-unusable` and `routing-pending-long` |
| Pending state on tap | Adopted: htmx `hx-indicator`, `hx-disabled-elt`, `hx-sync="this:drop"`; server backstop by `attempt` id (AD-27, AD-30) | A second tap cannot start a second routing, at either end |
| Last refusal in the queue view | Adopted: the queue view model carries time, state, code and destination of the last refused, failed or incomplete routing (AD-30); `routings.reason_destination_id` added | Not only the list fragment |
| Unreadable stored file (her Q-9) | Adopted: the queue view checks the file and renders `queue-file-unreadable`; the file route answers with a message page, never a raw 500 | Her point 3 |
| Message per outcome code | Adopted: `routing-refused-<code>` and `routing-failed-<code>`, one per code, listed in `contract.yaml` `routing_outcomes`; her keys match the contract codes | Her point 5. Keys still to write on her side: `routing-refused-config-invalid`, `routing-incomplete`, `document-last-failed`, `document-last-incomplete` |
| Copy the rollback could not remove | Confirmed her `routing-failed-copy-left` family, split by `why`: `-missing` (destination already took it), `-changed` (someone changed the file; Pointsman leaves it), `-io-error` (deletion failed; a person must remove it) | The three cases ask different things of the person; her current single text fits only `missing` |
| `path.loop` wording | Adopted her two-direction text in `contract.yaml` | E02-REQ-05 covers nesting both ways |
| Open or download label | Adopted: "Open in new tab" for allowlisted types, "Download" otherwise (E02-REQ-69) | Her point 4 |
| Language before E06 | Adopted: `Accept-Language`, English by default (AD-30) | Her point 6 |

## Assumptions

- AD-30: htmx 4 injects an indicator style unless configured off, and keeps the `hx-sync`, `hx-indicator` and `hx-disabled-elt` names; from memory, checked by the S2 verification item.
- AD-33: the SIGKILL end-to-end test is worth a Cargo feature.
- Codebase grounding: the Paperless consumer behaviour is from memory.
- AD-27: the NAS shares accept hard links from the container (open question).
- AD-26: intake takes top-level files only, as John assumes (E02-REQ-25, E02-OQ-11).
