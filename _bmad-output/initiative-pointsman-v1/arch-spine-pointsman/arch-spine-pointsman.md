---
title: "Pointsman v1 — Architecture Spine"
template: arch-spine
version: 1.12.0
status: final
created: "2026-12-11"
updated: "2026-12-24"
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-workflow-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-records-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/tickets/tickets.toml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - Kesh repository (~/devel/kesh): Cargo.toml, Dockerfile, rust-toolchain.toml
  - crates.io API and static.rust-lang.org, read 2026-12-11 (versions in Stack)
---

# Pointsman v1 — Architecture Spine

## Table of Contents

- [Context and inherited invariants](#context-and-inherited-invariants) — what this spine obeys; the decisions of 2026-12-11 after the reviews
- [Coupling radar](#coupling-radar) — cross-epic signals from the saved notes and the reviews
- [Design paradigm and boundaries](#design-paradigm-and-boundaries) — one process, modules, dependency direction
- [Invariants and decisions](#invariants-and-decisions) — AD-1 to AD-20 and AD-34 to AD-39: stack, configuration, intake, store, queues, routing, copies, snapshot, rights, agents, records, alerts
- [Consistency conventions](#consistency-conventions) — names, IDs, times, errors, logs
- [Stack](#stack) — pinned versions
- [Structural seed and operations](#structural-seed-and-operations) — container, volumes, snapshot, scaffold, ERD
- [Contract index](#contract-index) — where shared contracts live
- [Capability map](#capability-map) — epic to module and AD
- [Explicitly deferred decisions](#explicitly-deferred-decisions) — what waits for an epic
- [Review findings: adopted, adapted, not adopted](#review-findings-adopted-adapted-not-adopted) — WF-* and RM-* traced to ADs
- [Open questions](#open-questions) — still to decide or ask

## Context and inherited invariants

Spine for the [Pointsman v1 initiative](../initiative-pointsman-v1.md) and its [PRD](../prd-pointsman/prd-pointsman.md). No parent `arch-enterprise`. Greenfield: the repository holds no code yet. The [Kesh](https://github.com/guycorbaz/kesh) project is a reference for the release pipeline (build on tag, smoke test, push), not a convention to ratify.

Stakes: launch. Pointsman runs in a household and must also run in an SME (initiative Notes, 2026-12-11). One developer builds it. Routings before E06 are real copies of real documents, not trials (initiative Notes, 2026-12-11), so every safety rail that protects a document (duplicate guard, snapshot, partial delivery tracking) starts in E02.

**Revision 1.1.0 (2026-12-11)** integrates the administrator's decisions taken after the [workflow review](../reviews/review-workflow-2026-12-11.md) (WF-*) and the [records review](../reviews/review-records-2026-12-11.md) (RM-*), recorded in the initiative Notes, and the review findings the architecture can fix. New ADs AD-34 to AD-39; amended AD-5, AD-7, AD-8, AD-10 to AD-18. The [traceability table](#review-findings-adopted-adapted-not-adopted) maps every finding to its AD or open question.

**Revision 1.2.0 (2026-12-12)** applies the administrator's acceptance of every joint recommendation (initiative and E02 ticket Notes, 2026-12-12): the settings and floors marked pending are kept (AD-5, AD-13, AD-17, AD-34); the publish order, the per-destination reading of "same entry" and the per-copy choice for another entry are decided (AD-11, AD-35); the defaults are decided (`min_free_mb` 1024, `copy_timeout` 300 s, `reappear_days` 7, snapshot at 02:30, journal 365 days); E02 offers no discard exit for a held duplicate and no "take it anyway" for a possibly incomplete file (AD-7, AD-10); E02 builds its stories in the order S4, S2, S5, S6, S3, S1; E06 is split and a new epic **E10 Alerts** owns the alert emails, the digest and OKR-4 (AD-16, Capability map); the digest carries no age (AD-16, OQ-18 settled).

**Revision 1.3.0 (2026-12-12)** applies the [NAS trial J2](../tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md) results and the administrator's decisions (E02 ticket Notes, 2026-12-12): hard links are not used at the destinations, so the executor publishes by `renameat2(RENAME_NOREPLACE)` only (AD-11); a staging folder and its destination sit under the same bind mount (AD-17, AD-34); the input is not fed by Synology Drive, and the reappearance guard stays as a safeguard (AD-7); a file the container deletes does not reach the Synology recycle bin (AD-34). The J2 open question is closed.

**Revision 1.4.0 (2026-12-13)** records what the undo story of E03 builds: an undo is written ahead and ends in one transaction (AD-11), a restart closes it as incomplete and never resumes it (AD-12), an undo checks its destinations, asks, leaves or removes, and opens incidents (AD-18), a copy that a person said was removed downstream no longer counts as delivered (AD-35), and an undo and the answer to an incident are person-only while Pointsman closes what it can check (AD-38).

**Revision 1.5.0 (2026-12-13)** records what the discard story of E03 builds in place of the trash: a person takes a waiting document out of its queue, its original stays, and the history returns it. New state `discarded` (AD-10); a discard treats the copies as an undo does (AD-18) and ends in one transaction; a new duplicate names a discarded document last (AD-7); the retention covers discarded originals (AD-13); discard and return are person-only and scoped to the queue (AD-37, AD-38).

**Revision 1.6.0 (2026-12-14)** records what the incident story of E03 builds: an incident for a document that was not routed, a routing that does not end, a copy that nobody took and a snapshot that failed (AD-11, AD-12, AD-18, AD-36); the setting `expect_taken_within` and the task `watch` that looks at late copies (AD-34); what closes each of them (AD-38).

**Revision 1.7.0 (2026-12-14)** records what the retention story of E03 builds: one switch, off by default, for the three nightly purges, with a confirmation each time they would delete earlier (AD-5, AD-13); what keeps an original, and the clock that a purge believes (AD-13); the state `expired` (AD-10); the source and the content of an expired document (AD-7); the purges after the snapshot (AD-36).

**Revision 1.8.0 (2026-12-14)** records what the first story of E04 builds: an entry that opens another queue, with its key (AD-6), the move and the way back (AD-10), their rows and the purge (AD-13), the claim, the triage time and the next document (AD-15), the rights on both queues (AD-37) and the person (AD-38).

**Revision 1.9.0 (2026-12-14)** records what the second story of E04 builds: a destination where a person chooses a folder for each document, with its keys in place of `[[option_list]]` (AD-6); the subfolder and what the executor checks first (AD-11); the recovery (AD-12); the rows (AD-13); the reading of the folders (AD-15); the marker and the late copies (AD-34); the place of a copy, which is the destination and the chosen folder together (AD-35). The review of that story added, on the same day: nothing else inside such a destination (AD-6), a copy that nothing tells of (AD-12), one file that is two copies (AD-35) and the words for files that stay (AD-34). A second review changed what an answer about a lost copy is worth (AD-12), the comparison of two copies, and what happens when a removal and a routing meet on one file (AD-35).

**Revision 1.10.0 (2026-12-24)** records what the first story of E10 builds: the mail server, the kinds that send an email and the address of Pointsman as settings, with the recipient among them until E06 brings users, and the password in a table of its own that the snapshot keeps (AD-5); the outbox row decided at the opening of the incident, cancelled at its closing and dropped by a restore, the count in what the mail builder takes, and the closed list of failures (AD-16); the TLS library behind `lettre` (stack).

**Revision 1.11.0 (2026-12-24)** records what the second story of E10 builds: the email about new documents, which has one row of state and no outbox row, is noted by intake at the end of a cycle and is written when it leaves (AD-16).

**Revision 1.12.0 (2026-12-24)** records what the third story of E10 builds: the digest, sent by the `alerts` task on chosen days of the week at a chosen time, with one row of state that holds the last digest time handled, and with the open incidents per kind among its counts (AD-16).

OKR bounds every AD is checked against:

| OKR | Passable | Good | What it asks of the architecture |
| --- | --- | --- | --- |
| Routed through Pointsman (OKR-1) | 80 % | 95 % | Triage fast enough to beat copying by hand: median ≤ 30 s per document (counter-metric), measured without the person's identity |
| Found missing (OKR-2) | ≤ 1 / month | 0 over 3 months | No lost copy, no silent half route, no copy left downstream untracked |
| Correct routing (OKR-3) | ≤ 5 / 100 | ≤ 2 / 100 | Undo and re-route recorded in the journal; a re-route delivers only the missing copies |
| Failures surface (OKR-4) | < 24 h | < 1 h | Incident to email without a person watching; a hung executor is visible |
| Set up by someone else (OKR-5) | outside person, helped | outside person, alone | One image, one Compose file, one configuration, no extra service; a written destination contract and restore procedure |

Inherited invariants, by handle: all or nothing (INV-1), verified release (INV-2), no silent double routing (INV-3), when in doubt nothing (INV-4), destination check (INV-5), only the configured subfolder (INV-6), stable files only (INV-7), actor recorded (INV-8), no hidden half route (INV-9), retained originals (INV-10), configuration only (INV-11), no secrets shipped (INV-12), data stays inside (INV-13), content-free alerts (INV-14).

**INV-1 as restated by the administrator (2026-12-11):** all or nothing for what Pointsman may remove; anything left downstream is reported and tracked; a partially delivered document records its delivered copies. This spine reads it with three consequences: a re-route delivers only the missing copies (AD-35); copies go to destinations whose consumer keeps files, or whose behaviour is unknown, last (AD-11); Pointsman never deletes a copy without a person's confirmation unless the administrator allowed deletion for that destination (AD-34). The PRD wording of INV-1 is John's to restate.

**Pointsman is not an archive** (initiative decision, settles OQ-6). Legal retention belongs to the archive downstream. Once a consumer takes a copy, the consumer's copy and trail are the record of reference. The retained original exists to correct a routing; the journal is supporting evidence. "Routed" means every copy delivered to its folder and verified against the fingerprint; it never means a consumer accepted the file.

Shared nouns are used verbatim from the PRD [Shared nouns and seams](../prd-pointsman/prd-pointsman.md#shared-nouns-and-seams): Input, Document, Internal store, Fingerprint, Fingerprint index, Queue, Entry, Route, Destination, Option list, Retained original, Actor, Journal, Incident, and from v2 Proposal. (2026-12-14, E04: an option list is a destination with `choose_folder`, and an option is one of the folders that it holds; the pages say "folder".) This spine adds six technical names: **Routing** (one execution of a route on one document), **Step** (one action of a routing), **Copy** (one file Pointsman placed in, or found already present at, a destination, tracked until removed or expired, AD-35), **Claim** (a person's lease on a document in a queue), **Outbox** (alerts waiting to be sent), and **Snapshot** (a consistent copy of `/data`, AD-36).

## Coupling radar

Cross-cutting signals swept from the PRD Epic map saved notes, the initiative Notes and the two reviews:

| Signal | Source | Epics that touch it | Settled by |
| --- | --- | --- | --- |
| Configuration format set by E02 and edited in the web configurator from E02; every later epic adds settings and validation | E02, E05 notes; initiative decision on linear build | E02–E07 | AD-5, AD-6, AD-20 |
| Queue model with nested queues, Held state, undo | PRD state diagram; E03, E04 | E02, E03, E04, E05 | AD-10, AD-15 |
| Held state starts in E02: minimal duplicate guard, and hold after a restore | Initiative decisions 2026-12-11; WF-D1, RM-B1 | E02, E03 | AD-7, AD-10, AD-36 |
| Journal records the actor; implicit actor until E06; agent never executes (v2) | INV-8; initiative decisions | E02, E03, E06, (E08) | AD-14, AD-38 |
| Destination consumer behaviour (takes, keeps, unknown) and permission to delete | Initiative decision; WF-C1, RM-D1 | E02, E03, E05, E07 | AD-34 |
| Copies tracked per document; partial delivery; re-route delivers only missing copies | INV-1 restated; WF-B1, RM-I3 | E02, E03 | AD-11, AD-35 |
| Incidents from E03 feed emails in E10; "copy not taken after delay" | E03 description; E10 (E06 split, 2026-12-12); initiative decision | E03, E10 | AD-12, AD-16, AD-34 |
| Retention, fingerprint index and journal rotate separately; floors | PRD scope; RM-M2; initiative decision (90 days) | E03, E05 | AD-13 |
| Consistent snapshot of `/data` and restore from E02 | Initiative decision; RM-B1 | E02, E07 | AD-36 |
| Two triagers see different documents; per-queue access rights in v1 | E06 note; initiative decision (OQ-7) | E02, E06 | AD-15, AD-37 |
| Triage time without identity; logs without names; journal export (E06); security events | Initiative decisions; RM-I6, RM-I7, RM-I8 | E02, E06, E07 | AD-39 |
| Self-contained page, no external resource | E01-REQ-13; INV-13 | E01–E07 | AD-2, AD-3 |
| UI in English and French | CAP-10 | E01–E06 | AD-4 |
| Undo removes copies it can and states which destination consumed the file | E03 note; WF-I2, WF-I3, WF-M2 | E02, E03 | AD-18, AD-34, AD-35 |
| Option list subfolder created when missing, never the option folder | E04 note; INV-6 | E04 | AD-6, AD-11 (settled 2026-12-14) |
| An entry is removable only when its queues are empty; history stays readable | E05 note | E02, E05 | AD-6, AD-13 |
| Store, index and configuration in the NAS backups | E07 note | E01, E02, E07 | AD-36, AD-17 |
| Hung destination mount freezes routing | WF-I4 | E02, E03, E10 | AD-11, AD-16 |

## Design paradigm and boundaries

**Paradigm: a modular monolith.** One Rust binary, one process, one container. Inside the process, long-lived tokio tasks do the background work; SQLite holds every record; the file system holds document bytes. No message broker, no second container, no external database.

Modules (one crate, modules under `src/`):

| Module | Owns | May call |
| --- | --- | --- |
| `config` | Configuration types, validation, TOML import and export; the live configuration snapshot | — |
| `store` | The SQLite database, migrations, configuration revisions, document files in the internal store, copies, every state transition | `config` (types) |
| `intake` | Polling inputs, stability and completeness checks, moving files into the internal store | `store`, `config` |
| `routing` | The route executor, destination checks, stage, verify and publish, copy removal, undo | `store`, `config` |
| `queues` | Queue views, claims (2026-12-14, E04: the folders of a destination are read by `routing`, and searched by `web`) | `store`, `config`, `auth` |
| `alerts` | The outbox, the mailer, the digest (E10) | `store`, `config`, `intake` (2026-12-24: its view of the inputs, for the counts of the digest) |
| `auth` | Actors, the access check `auth::may` (always allows until E06), users, sessions, roles (E06) | `store` |
| `i18n` | Fluent bundles and the lookup helper | — |
| `web` | axum router, handlers, askama templates, embedded assets | every module above except `store` directly |
| `jobs` | Scheduler for the nightly snapshot (E02), retention purge, journal rotation (2026-12-24: the digest is sent by the `alerts` task, AD-16) | `store`, `alerts` |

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
    queues --> auth
    routing --> store
    routing --> auth
    alerts --> store
    auth --> store
    intake --> config
    queues --> config
    routing --> config
    alerts --> config
    store --> config
```

Core entity ownership: `store` is the only module that reads or writes SQLite and the document files. Every other module goes through `store` functions.

Telemetry hooks for the OKRs, all read from the database (no external telemetry, INV-13):

| Measure | Signal |
| --- | --- |
| OKR-1 routed documents per month | `routing.done` events |
| OKR-3 undo and re-route | `routing.undone` events, and a `routing.done` on a document that already had one |
| OKR-4 failure to email | `incident.opened` time against the outbox `sent_at` of its email |
| Triage time counter-metric | Per-day counts of triage durations in whole seconds, with no actor and no document (AD-39) |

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
- **Rule:** the state check refuses a revision that removes an input, queue, entry or destination still referenced by a document in `queued`, `held` or `routing`, or a destination that still holds a tracked copy in state `present` of a document not yet `routed` (AD-35, E02-REQ-122).
- **Rule:** WHEN `activate_revision` commits, Pointsman swaps the live configuration snapshot at once, without a restart. The next intake scan, the next page and the next routing use the new revision. A revision added by another process (the repair CLI) is picked up on the next use: the server compares the highest revision number before each scan, page and routing start, and reloads when it changed (no timer task).
- **Rule:** a routing already running finishes with the revision it started with. Every routing records the revision that ran it.
- **Rule:** no configuration setting needs a restart. Settings that cannot change while the process runs (the listening port) are environment variables of the container, not configuration.
- **Rule:** IF a revision shortens `retention_days`, `fingerprint_days` or the journal retention, THEN the configurator asks for confirmation before saving; the next purge deletes for good.
- **Rule (2026-12-14, E03):** the confirmation is asked when a revision purges earlier than the active one: the switch `[store] purge` goes on, or a period gets shorter while it is on. `activate_revision` refuses such a revision and says how many originals the next night would delete; `activate_confirmed` takes it, for the form, for step 2 of the import, and for the command with `--confirm-purge`.
- **Rule (RM-M2; decided 2026-12-12):** validation sets floors: every retention is at least 7 days, and the journal retention is at least the retention of originals. The configurator refuses values below them.
- **Rule:** the administrator can make an earlier revision active again; Pointsman converts it to the current schema and adds it as a new revision.
- **Rule:** `config` holds one conversion function per schema step (`1 → 2`, `2 → 3`), applied in a chain. A new optional key with a default does not change `schema`; a renamed, removed or restructured key does, and adds a conversion. No conversion code exists until schema 2 exists (RM-M4).
- **Rule:** WHEN a new Pointsman version changes the configuration schema, Pointsman converts the active revision into a new revision at start, with actor `system`. Older revisions stay readable as text.
- **Rule:** IF the active revision is invalid at start, THEN Pointsman starts, takes no file, routes nothing, and shows the errors to the administrator.
- **Rule:** the configuration holds no secret and no user. The SMTP password lives in a separate database table, entered in the web UI (E10), and never appears in a revision or an export. Users live in the database (AD-14).
- **Rule (2026-12-24, E10):** `[smtp]` (host, port, security, user, sender, recipient), `[alerts]` (kinds, language) and the top-level `address` are optional and have defaults or none, so `schema` stays 1 and a revision written before them keeps its text. Until E06 brings users, the one recipient is a setting of `[smtp]`: an address in a revision, which is no secret. The password is stored as text in the table `mail_password`, set and removed on the settings page without a revision and without an event; the nightly snapshot keeps it, as the database does (administrator, 2026-12-24), so a snapshot file holds it in clear text.
- **Rule (2026-12-24, E10):** a revision without `[smtp]` drops the outbox rows that wait, in the transaction that activates it.
- **Why:** the web UI is the normal way to configure (E05, OKR-5). Whole revisions keep the history, allow a rollback, tie each routing to its configuration, and let an epic add a setting without a migration. Comments give way to `description` fields.

### AD-20 — A web configurator from E02; TOML is the exchange format

- **Binds:** E02, E05, E06, E07
- **Prevents:** a configuration that needs a shell or a hand-written file to change; a configurator built in one block at E05 for settings three epics already fixed; an install that cannot be repaired when the UI does not start.
- **Rule:** the web UI is the way to configure Pointsman. From E02, a configurator page edits every setting E02 introduces: inputs, destinations with their consumer settings, queues, entries and their routes, and the install-wide store and snapshot settings. Each save adds a revision (AD-5).
- **Rule:** each later epic adds its own settings to the configurator in the change that introduces them (AD-6).
- **Rule:** from E02, the same page imports a TOML file as a new revision and exports the active revision as TOML.
- **Rule:** E05 completes the configurator: dry run of a route on a queued document, revision history and rollback, the rules for removing an entry. The dry run writes nothing in any destination (WF-C7).
- **Rule:** WHEN the database holds no revision, the web UI shows only the configurator, open on an empty configuration.
- **Rule:** import and configurator save use the same validation code.
- **Rule:** the command `pointsman config import -` (through `docker exec`) exists for repair only. The documentation presents it as a last resort.
- **Rule (E06):** only the administrator role may import, export or save a configuration (AD-37).
- **Why:** an outside installer configures from the browser (OKR-5). An exported file serves as a readable backup, as the example in the repository (`examples/pointsman.toml`, placeholders only, INV-12) and as the documentation's reference.

### AD-6 — Configuration shape: named objects referenced by id

- **Binds:** E02–E07
- **Prevents:** entries that repeat destination paths; two epics adding the same setting under different names; typos ignored silently.
- **Rule:** a configuration declares arrays of tables, each item with a stable `id` (lowercase ASCII, `-` between words): `[[input]]`, `[[destination]]`, `[[queue]]`, `[[entry]]`. (2026-12-14, E04: no `[[option_list]]`, see below.) Settings for the whole install sit in `[store]`, `[snapshot]`, `[journal]`, `[smtp]`, `[alerts]`.
- **Rule:** an input names the queue its documents enter. An entry names the queue it shows in and either a route (an ordered list of actions referring to destinations by `id`) or a queue it opens. A route never holds a condition.
- **Rule:** a destination declares its consumer's behaviour and the administrator's permission to delete there (AD-34). These are generic settings; no value names a product (INV-11).
- **Rule:** a configuration starts with `schema = 1`. Every table rejects unknown keys.
- **Rule:** the journal stores the `id` and the label of an entry at routing time, so the history stays readable after the entry is removed.
- **Rule:** an epic that adds a setting adds it to the schema, to the validation, to the configurator, to `examples/pointsman.toml` and to `docs/configuration.md` in the same change.
- **Rule:** a new setting ships with its help in the configurator, in English and in French: what it does, when to change it, which value is safe when in doubt, and an example for a text, a number or a path. The test suite fails without it.
- **Rule (2026-12-14, E04):** the key is `opens`, the id of a queue, beside `route`: an entry has exactly one of them, and never opens the queue that offers it. Entries of several queues may lead around in a circle: only a person moves a document, so nothing runs in one.
- **Rule (2026-12-14, E04):** the folders that a person chooses from belong to a destination: `choose_folder`, with `subfolder` and `exclude`, which need it. This replaces the reserved `[[option_list]]`: such a list would name a folder, a marker, rights and a deadline again, and a copy would have a second kind of place. A route has at most one such destination (`route.choose_folder_repeated`), so one press says everything.
- **Rule (2026-12-14, review of E04):** nothing else lies inside the folder of a destination with `choose_folder`, nor around it: another destination and the staging folder of another destination are refused in both directions (`path.choose_folder_overlap`). Otherwise one file would be two copies of one document. The validator compares the paths as they are written; links and mounts that lead there now are a warning (`path.choose_folder_overlap_now`), since the disk changes without a revision, and AD-35 keeps such a file safe. The own staging folder may lie inside, because a finished copy can only be moved within one mount; the folder that holds it is then never offered.
- **Note:** E02 owns the exact keys: [contract.yaml](../tickets/epic-first-switch/arch-epic-first-switch/contract.yaml) `configuration`; the example is [pointsman.example.toml](../tickets/epic-first-switch/arch-epic-first-switch/pointsman.example.toml), placeholders only (INV-12).

### AD-7 — Intake by polling, a quiet period and a completeness check (OQ-4)

- **Binds:** E02, E03, (E09)
- **Prevents:** a half-written scan taken (INV-7); a file still changing when a consumer reads its copy; an install limited to one input folder; files left in an input that nobody sees; `/data` filled by an archive campaign.
- **Rule:** the configuration declares one or more inputs (`[[input]]`). The `intake` task lists each input every `scan_interval` seconds. It never uses inotify.
- **Rule:** `intake` takes a file only when its size and modification time are unchanged for `quiet_period` seconds across at least two scans.
- **Rule (WF-I5):** for types it can recognise by their first bytes, `intake` also checks that the file ends as a complete file: a PDF ends with `%%EOF` (followed only by white space), a JPEG with the end-of-image marker. IF the check fails, THEN `intake` leaves the file in the input, counts it as possibly incomplete, and checks it again at each scan. Other types have no such check.
- **Rule (E02-OQ-25, decided 2026-12-12):** Pointsman offers no "take it anyway" action for a possibly incomplete file; it is fixed at the source.
- **Rule:** `intake` skips names starting with `.` or `~$`, and names matching the input's configured `ignore` patterns. Pointsman ships no default pattern beyond those two (INV-11).
- **Rule (WF-I6):** `intake` keeps, per input, the count of files present but not taken, by reason (waiting for the quiet period, possibly incomplete, empty, in a subfolder, ignored, unreadable name, low space). The overview shows the counts; never the names.
- **Rule (WF-I8):** IF the free space of `/data` is below `[store] min_free_mb` plus the file's size, THEN `intake` takes nothing and the input status shows low space. Routing of queued documents goes on.
- **Rule:** `intake` copies the file into the internal store, hashing the bytes it writes, fsyncs the copy, then reads it back from disk and compares the hash (RM-M1). It then checks the source size and modification time again. IF the read-back differs or the source changed, THEN `intake` discards the copy and waits for the next quiet period.
- **Rule:** `intake` deletes the source only after the copy is fsynced, read back, and its document row is committed. The row records the source path, size and modification time.
- **Rule:** IF a source file matches a document row by path, size, modification time and fingerprint, THEN `intake` deletes the source and creates no document. This covers a crash between the commit and the deletion, and (WF-I7) a file that Synology Drive brings back after the deletion, within the input's `reappear_days`. Each such deletion is journaled. The reference input is not, in principle, fed by Synology Drive (decided 2026-12-12); the guard stays as a safeguard.
- **Rule (minimal duplicate guard, from E02):** IF the fingerprint of a new document equals the fingerprint of another document not yet `expired`, or (from E03) is in the fingerprint index, THEN `intake` sets the new document to `held` with reason `duplicate` (INV-3).
- **Rule (2026-12-14, E03):** an expired document matches no source: its file that comes back, or that could not be deleted, may be the last copy, and is taken as a new document, held while the index has its fingerprint. So `fingerprint_days` must be longer than the `retention_days` of the originals, whether the purges are on or off (`retention.fingerprints_shorter`). The new document names the earlier one while it is in the history; afterwards the page tells only when the content was last routed or discarded. While `intake` reads the stored copy back and deletes the source, the original cannot expire.
- **Rule (2026-12-13, E03):** the new document names the latest earlier one that is not `discarded`; it names a discarded one only when there is no other, and the page then says who discarded it and when. The rule for a reappeared source holds in every state: a discarded document does not come back with its file.
- **Rule:** `scan_interval` and `quiet_period` are settings of each input. Defaults: `scan_interval = 10`, `quiet_period = 60` (seconds); `reappear_days = 7` and `[store] min_free_mb = 1024` (decided 2026-12-12, E02-OQ-26). The documentation advises a longer quiet period for inputs fed by a sync client or a slow upload, and a separate input and queue for an archive campaign (WF-I5, WF-I8).
- **Why:** inputs are local folders on the NAS, bind-mounted into the container. A quiet period does not prove a file is complete (a sheet feeder can pause longer than 60 s), so the completeness check catches the common types; leaving an incomplete file in the input is safer than taking it, because deleting the source of a file a scanner still writes loses its remaining pages.

### AD-8 — SQLite is the single record

- **Binds:** E02–E06
- **Prevents:** queue state in folders, journal in log files and index in a JSON file drifting apart after a crash.
- **Rule:** one SQLite database, `/data/pointsman.db`, in WAL mode, holds the configuration revisions, documents, queues membership, routings, steps, copies, the journal, the fingerprint index, incidents, users, sessions, claims, triage-time counts and the outbox.
- **Rule:** only the `store` module opens the database. One connection writes; writes run on a blocking thread, never on the async runtime.
- **Rule:** migrations are numbered SQL files in `migrations/`, applied at start, never edited after release.
- **Rule:** the database is backed up only through the snapshot (AD-36), never by copying the live file.
- **Why:** transactions give INV-1 and INV-9 their footing; one file is one backup line (E07).

### AD-9 — Document identity and the internal store layout

- **Binds:** E02–E06
- **Prevents:** two documents with the same content overwriting each other; file names used as keys.
- **Rule:** each document gets a UUIDv7 at intake. Its bytes live at `/data/documents/<uuid>`. The original file name lives in the database. A file under `/data/documents/` is never modified after its row commits; only the retention purge deletes it.
- **Rule:** the fingerprint is the SHA-256 of the original bytes, stored as lowercase hex.
- **Rule:** intake writes to `/data/tmp/` and renames into `/data/documents/`; both are on the same volume.
- **Rule:** `/data` sits outside every synchronized folder (PRD Internal store).

### AD-10 — Queues are rows, states change in one place

- **Binds:** E02–E05
- **Prevents:** a queue implemented as a folder; two epics changing a document's state by different paths and forgetting the journal.
- **Rule:** a document row holds `queue_id` and `state`. States are the PRD's: `queued`, `held`, `routing`, `routed`, `expired`; and `discarded` (2026-12-13, E03).
- **Rule:** a `held` document carries a reason: `duplicate` (AD-7, from E02), `restored` (AD-36, from E02). Only a person releases a hold (AD-38); the release is journaled with that person.
- **Rule (E02-OQ-24, decided 2026-12-12):** E02 offers no discard exit for a held duplicate; it waits until a person confirms.
- **Rule (2026-12-13, E03):** a person may discard any `queued` or `held` document, and return it. A discard is not an entry and copies nothing. It first removes or leaves the delivered copies as an undo does (AD-18), then sets the state `discarded`, drops the claim and writes the row of `discards` in one transaction; a stop or a failed removal before that leaves the document waiting. Nothing deletes the original.
- **Rule (2026-12-13, E03):** a return puts the document in the queue it left, or in the one of its input when that one is gone. It is `held` with the reason it had; else `held` as `restored` when Pointsman started from a snapshot after the discard, since it may have been returned and routed before that restore (INV-3); else `held` as a duplicate when another document with its fingerprint was routed since the discard, or is being routed; else `queued`.
- **Rule (2026-12-13, E03):** a discarded document waits in no queue, counts nowhere and protects nothing in the configuration. A restore leaves it discarded; its return is then held.
- **Rule (2026-12-14, E03):** a `routed` or `discarded` document becomes `expired` in a transaction that checks again, for the active revision, all that allows it (AD-13); only then its file is deleted. An expired document cannot be opened, undone, returned or routed. Its last routing and its discard tell how it ended.
- **Rule (2026-12-14, E04):** an entry that opens a queue moves a `queued` or `held` document: `store` changes `queue_id` and nothing else, so the state, the hold, the copies, the claim and every time of the document stay, `state_changed_at` too. The same transaction checks again the active revision, the state, the claim, the entry and the rights on both queues, adds a row of `moves` and writes `document.moved`. A move is not a routing: no destination is looked at.
- **Rule (2026-12-14, E04):** the way back of a waiting document is its latest move that was not taken back and that leads to its present queue, while the queue it came from exists. Sending it back marks that move as taken back and writes `document.sent_back`. Moves thus come back one after the other, also after an undo or a return, which put the document in the queue that it left.
- **Rule (2026-12-14, E04):** a move runs under the same reservation of its document as a routing, an undo and a discard. A routing refuses an entry that opens a queue, also one that began to after it was chosen: it would have no copy to make.
- **Rule:** a waiting document with at least one delivered copy (AD-35) is **partially delivered**. This is derived from the copies, not another state.
- **Rule:** an entry that opens a queue changes `queue_id`; the state stays `queued`.
- **Rule:** every state change goes through one `store` function. That function writes the journal event in the same transaction.

```mermaid
stateDiagram-v2
    [*] --> queued: intake
    [*] --> held: intake, fingerprint already seen (duplicate)
    queued --> held: restore from a snapshot (restored)
    held --> queued: a person confirms
    queued --> queued: an entry opens a queue, or a person sends it back
    held --> held: the same, with its hold
    queued --> routing: a person chooses an entry
    routing --> routed: every copy verified and published
    routing --> queued: refused, failed, or restart (partially delivered when copies stay)
    routed --> queued: undo
    queued --> discarded: a person discards
    held --> discarded: a person discards
    discarded --> queued: a person returns it
    discarded --> held: returned with its hold, as a duplicate, or after a restore
    routed --> expired: retention over
    discarded --> expired: retention over
    expired --> [*]: journal retention over
```

### AD-11 — One executor, write-ahead routing, copy then verify then rename

- **Binds:** E02–E05
- **Prevents:** two routings racing on the same destination; a copy reported done but never verified (INV-2); a consumer taking a partial file; a copy published but unrecorded after a crash; a hung mount freezing every routing unseen; a stray copy in a destination that keeps files.
- **Rule:** one `routing` task runs one routing at a time, from a channel.
- **Rule:** before the first copy, the executor writes the routing and its planned steps with state `running`.
- **Rule:** before the first copy, the executor checks that every destination folder exists and is writable. A destination may name a marker file, in the folder or in its parent, that must also exist. IF a check fails, THEN the executor refuses the routing with state `refused` and, from E03, opens an incident (INV-5). The check writes no file in any destination (WF-C7).
- **Rule:** the executor works in two phases. **Stage:** for each copy, in route order, it writes `.pointsman-<step id>.part` in the destination's staging folder (or in the destination), fsyncs it, reads it back from disk, and compares its SHA-256 with the fingerprint; it commits each staged step. **Publish:** only when every copy is staged and verified, it gives each copy its final name.
- **Rule (E02-OQ-23b, decided 2026-12-12):** the publish order puts destinations whose consumer takes files first, and destinations whose consumer keeps files or is unknown last; within each group, route order (AD-34).
- **Rule (WF-B2):** before each publish, the executor commits the chosen final name on the step (write-ahead). It then publishes and commits the copy (AD-35).
- **Rule (WF-I1, decided 2026-12-12):** the executor publishes only with `renameat2(RENAME_NOREPLACE)`, which a watching consumer sees as a file moved in and a polling consumer as a complete file, and which never replaces an existing name (`EEXIST`). There is no hard-link fallback: the administrator does not use hard links at the destinations. WHERE the call is refused (unsupported, blocked, or across mounts), the step fails with `publish_unsupported`, its `.part` file is removed, and the publish-failure rule below applies.
- **Rule:** IF the final name exists with the same fingerprint, THEN the step is done as `already_present`; the copy is tracked as not Pointsman's own (AD-35). IF it exists with other content, THEN the destination's collision policy applies: add ` (2)`, ` (3)` and so on before the extension, or fail the step with `name_taken` (WF-C5). The executor never overwrites.
- **Rule (WF-I4):** every file operation of a step runs on a blocking thread under a deadline (the destination's `copy_timeout`). IF the deadline passes, THEN the step fails with `timeout`; a publish that timed out leaves its step `uncertain`, which the next routing of that document, or the next start, probes (AD-12).
- **Rule:** IF a step fails during the stage phase, THEN nothing is published: the executor removes the `.part` files, sets the routing to `failed` and returns the document to its queue.
- **Rule:** IF a step fails during the publish phase, THEN the executor removes the copies this routing published only WHERE the destination allows deletion (AD-34), each only if it still matches the fingerprint and is not `already_present`. Every other copy stays, is tracked (AD-35), and the document returns to its queue partially delivered (INV-1 restated, AD-35).
- **Rule:** WHEN every copy is published, the executor sets the routing to `done` and the document to `routed`; from E03 it adds or refreshes the fingerprint in the fingerprint index. "Done" means delivered and verified, not accepted by the consumer.
- **Rule:** routing states are `running`, `done`, `failed`, `refused`, `incomplete` and `undone`; no epic adds another without amending this AD.
- **Rule (2026-12-13, E03):** an undo is written ahead like a routing: its row in `undos` is `running` before it touches a file, and each removal commits before the file moves. One transaction then marks the routing `undone`, queues the document, opens and closes incidents, and writes the journal; until then the document stays `routed`. An undo does not use the executor: it runs on the thread of the page under one total deadline, one demand at a time per document, so the routings of other documents go on. While a document is kept for an undo, a removal or an answer to an incident, it is not routed.
- **Rule (2026-12-13, E03):** undo states are `running`, `done` and `incomplete`. A revision may not drop the queue and the destinations of an undo that runs or did not end (AD-5).
- **Rule:** the executor creates only the option list's configured subfolder, inside an existing option folder (INV-6).
- **Rule (2026-12-14, E04):** in other words, the executor creates only the `subfolder` of a destination, directly in a chosen folder that exists: after every destination of the route was found ready, after the stored original was opened, and just before the first file of that copy. It checks first that it may give the configured group. The group and the mode (that of the files, with the right to enter wherever there is the right to read) are set right after, then the folder above is synced. Pointsman never deletes it. A stop between the creation and the rights leaves it with the usual rights of the process.
- **Rule (2026-12-14, E04):** a choice is a name and a short fingerprint of the place (destination, path, subfolder) that the page showed. The transaction that starts the routing refuses a choice without a folder, or with another fingerprint, as `folder_undecided`: no routing row. The executor then reads the folders of the destination again and takes the name from this reading, never from the form; a name that it does not have is `folder_missing`. Below the destination it opens folder by folder without following a link, and reaches the files through these open folders.
- **Rule (WF-I4):** the executor updates a heartbeat. `/health` and the overview's data (not only `/health`) show whether the executor is idle, running or stalled, and the age of the oldest running routing. From E03, a routing running longer than its deadlines allow opens an incident.
- **Rule (2026-12-14, E03):** a routing that ends as `refused` or `failed` opens one incident `route_not_completed` for its document, in the transaction of its end; a routing that ends as `done`, or a discard, closes it in the same way. The page shows the cause of the latest routing. A choice that no routing began for opens none.
- **Rule (2026-12-14, E03):** WHEN the running routing is older than its alarm time, the task `watch` opens an incident `routing_overdue`; the end of the routing, also by the recovery, closes it. A silent heartbeat alone opens none.
- **Why:** with 30 documents a week, one executor costs nothing and removes every race. Staging every copy before publishing any moves almost every failure (write, space, verify, timeout) before the first publish, so most failures leave nothing downstream; the rename publish wakes consumers that watch for files moved in.

### AD-12 — Restart reports, never resumes (INV-9)

- **Binds:** E02, E03, E10
- **Prevents:** a half route resumed silently, or forgotten; a copy published just before a crash and never recorded (WF-B2).
- **Rule:** at start, before the listener and intake start, `store` finds every routing in `running`. For each, it removes the `.part` files of steps not published, probes each step whose final name was recorded but not committed as published, marks the routing `incomplete`, returns the document to its queue, and (from E03) opens an incident.
- **Rule:** the probe decides from the file system: the `.part` file still present means not published; the final name present with the fingerprint means published; neither present after a recorded publish means published and already gone (taken or moved). A published copy is tracked as `present` or `gone` (AD-35). The fault test `crash_between_publish_and_commit` covers it.
- **Rule:** the executor does not delete the finished copies an incomplete routing left; they stay tracked, and the document is partially delivered.
- **Rule (2026-12-13, E03):** at start, after the routings, `store` finds every undo in `running`. For each, Pointsman settles the removal it was at, marks the undo `incomplete` and opens an incident (`undo_incomplete`); the document stays `routed` and keeps its original, and a person starts the undo again. Nothing is resumed. Only the start does this: the recovery that follows a failure of the executor leaves the undos alone, since one may be running.
- **Rule (2026-12-14, E03):** the transaction that marks a routing `incomplete` opens `route_not_completed` and closes `routing_overdue`.
- **Rule (2026-12-14, E04):** a step keeps what a later look needs whatever the configuration became: the folder of its file, the folder of the destination (`base_path`) and the name of the chosen folder. They are written once the checks found the folder, before anything is created. The deadline of the recovery counts once per destination, not per chosen folder.
- **Rule (2026-12-14, review of E04):** for a copy into a chosen folder whose publish did not answer, an absence proves nothing. WHEN the destination is there (its folder and its marker, where one is set) and the chosen folder is gone, or has neither the copy nor the unfinished file, THEN the step stays `uncertain` and is called lost: the copy may have arrived and left with its folder, or never have arrived. Pointsman never counts it as delivered, and never delivers it again by itself. The next choice of an entry, and a discard, ask the person, who looks for the copy and goes on (`copy_unconfirmed`, with the ids of these steps). Nothing is asked when the folder comes back with one of the two files in it. Without a staging folder in the chosen folder itself the earlier rule stays: a separate staging folder that is there without the unfinished file shows that the file was moved.
- **Rule (2026-12-14, review of E04):** a copy that was recorded as delivered keeps E04-REQ-35: when its chosen folder is gone, the copy is gone and still counts as delivered. An interrupted removal of such a copy has no question, as going on could leave a file that nobody knows of: it is refused, and the page names the folder and says to create an empty one with the same name, or to mount the share.
- **Rule (2026-12-14, second review of E04):** that answer counts for the one action it was given to, and is no state of the step. The step stays `uncertain` until the disk tells; the event of the action, `routing.started` or `document.discarded`, names the places that the person went on without (`unconfirmed`) in its own transaction. An action that is refused, fails or is taken back has spent nothing: the next one settles the step again, finds the copy by itself when the folder is back, and asks otherwise. WHEN the document has a later copy at the same place, THEN the file with the name is that one, and the step stays lost. WHEN the destination left the configuration, or has another `path`, and its former folder does not tell, THEN the person is asked too, as nothing may ever tell.
- **Rule (2026-12-14, third review of E04):** a file with other content under the name of such a copy proves nothing either, since another folder may have the name by now: the step is lost. A file with the right content that only a later look finds in a chosen folder counts as delivered, but as `already_present`: a person may have put it there, so Pointsman never deletes it. Only the first look after the stop records it as Pointsman's own copy.
- **Rule (2026-12-14, second review of E04):** an unfinished file in a chosen folder that is gone stays recorded (`staging_path`). The next start deletes it once the folder is back, also for a document that left its queue with a lost step: each start looks at these steps again, within the deadlines of the recovery.
- **Note:** the PRD Epic map (v1.6.0) says E03 reports routes interrupted by a restart "as incomplete, not resumed", in line with INV-9 and this AD; E02 already reports them (E02 AD-29).

### AD-13 — Three records, three retentions

- **Binds:** E02, E03, E05
- **Prevents:** a journal purge that empties the fingerprint index; a retention purge that breaks the history; a journal shorter than the originals it explains.
- **Rule:** retained originals (`[store] retention_days`, default 90, initiative decision), the journal (`[journal] retention_days`, default 365) and the fingerprint index (`[store] fingerprint_days`, default 365) each have their own setting and their own purge in `jobs`.
- **Rule (RM-M2, decided 2026-12-12):** floors (AD-5): each at least 7 days; the journal at least `[store] retention_days`.
- **Rule:** the index holds one row per fingerprint with the time of its last `done` routing. The index purge removes only rows whose last routing is older than `fingerprint_days`. No other purge touches the index. An undo keeps the index row and marks it undone (WF-M1, RM-I3).
- **Rule:** the retention purge deletes the file and sets the document to `expired`; the row and its copies stay as long as the journal references them.
- **Rule:** until E03 adds the purge, E02 keeps every original.
- **Rule (2026-12-14, E03):** one switch, `[store] purge`, default `false`, turns on the three purges together. While it is off, nothing is deleted.
- **Rule (2026-12-14, E03):** an original is kept without an end while its document waits, while a routing or an undo of it runs, while an undo is incomplete, and while a step is `publishing`, `uncertain` or `removing`; a lost step of a document that left its queue keeps nothing (2026-12-14, second review of E04). A time that cannot be read keeps it too. Its period counts from the latest end of a routing, or from the discard, and not before a time known to be past (clock rule below). `jobs` reserves the document as an undo or a return does (AD-11), marks it `expired`, deletes its file, then syncs the folder. A stop leaves at most files of expired documents, which the next purge deletes.
- **Rule (2026-12-14, E03):** the index also takes the time of a discard, and an undo changes nothing in it. A row stays while a document with this fingerprint is not expired.
- **Rule (2026-12-14, E03):** the events of a document go together, with its rows, once its original expired, its file is gone, its latest event is past the period and it has no open incident. Other events go by their own age, except those that Pointsman reads back: the first event, the last one of each pair of `input.*` and `intake.*`, the last good and the last failed snapshot, `system.restored` while a document is held or discarded, and `incident.opened` of an open incident.
- **Rule (2026-12-14, E03):** a purge believes the clock only once it ran evenly with the time that the process runs, for 24 hours. Until then it counts on from the last time found right, which `meta` keeps across a restart (`clock_confirmed`, also while the purges are off), and never goes beyond the clock. A clock found right takes that time back when it was ahead. Without such a time, or when the clock is behind it, nothing is deleted.
- **Rule (2026-12-14, E03):** WHEN a document is routed or discarded, `documents.state_changed_at` and the `last_at` of its fingerprint take the latest of the clock, `clock_confirmed` and the time in the last event id. The periods count from there. `ended_at`, `discarded_at` and the `at` of an event stay as the clock told them. An event goes only when its `at` and the time in its id are both past the period.
- **Rule (2026-12-14, E03):** a time still to come keeps everything while the clock is not found right. Once it is, the next purge sets such a `state_changed_at` or `last_at` to the present, so the full period begins then, and logs how many. An id later than the present then tells nothing, and an event dated later stays until its date.
- **Rule (2026-12-14, E04):** the rows of `moves` leave with their document. A move begins and ends no period.
- **Rule (2026-12-14, E04):** `steps` and `copies` have `chosen_folder` and `base_path`, NULL for a copy in the folder of the destination itself and for every row of an earlier version. At most one present copy of a document exists per destination and chosen folder. `routings` and `undos` name the folder of the destination that stopped them.
- **Rule (2026-12-13, E03):** the retention of a discarded original counts from its discard. The pages promise at least 90 days from one constant, until the setting exists (2026-12-14: they tell the end that the setting gives).
- **Rule:** the journal default of 365 days is decided (2026-12-12, E02-OQ-26).

### AD-14 — Every mutation carries an Actor

- **Binds:** E02–E06, (E08)
- **Prevents:** E06 retrofitting the actor into every handler; journal rows without an actor (INV-8).
- **Rule:** every handler that changes state takes an `Actor` extractor. Every `store` mutation takes an `Actor` argument.
- **Rule:** until E06, the extractor returns one implicit actor, `local`. E06 replaces the extractor with a session lookup; handlers do not change.
- **Rule:** an `Actor` is a kind (`person`, `system`, later `agent`) and an id. `system` covers start-up work, purges, the snapshot and schema conversion. The journal stores both.
- **Rule:** access rights are a check on the `Actor`, never a second actor model (AD-37). Person-only actions take a narrower type (AD-38).
- **Rule (E06):** WHEN no user exists, the web UI shows only a page that creates the first administrator.
- **Rule (E06):** passwords are hashed with Argon2id; sessions live in the database; the session cookie is `HttpOnly` and `SameSite=Strict`.

### AD-15 — Claims keep two triagers apart

- **Binds:** E02, E04, E06
- **Prevents:** two people routing the same document at once.
- **Rule:** opening a document in a queue view takes a claim for that actor, with a lease of five minutes renewed while the page stays open (an htmx polling attribute, no custom script). Claims are keyed by actor.
- **Rule:** the queue view offers the oldest unclaimed document first. Choosing an entry checks the claim in the same transaction as the move to `routing`.
- **Rule (WF-M4):** opening a document whose live claim belongs to another actor shows it read-only, with the holder and the claim's expiry. Before E06, one actor exists, so this view appears only from E06.
- **Rule:** claims are live state, not records: the journal does not record claims (AD-39).
- **Rule (2026-12-14, E04):** the claim of a document goes along when it moves. The triage time thus counts once, from its opening in the first queue to the choice that routes it.
- **Rule (2026-12-14, E04):** after a routing or a discard, `store::go_on_after` chooses the next document: of the same queue, else of the nearest queue that the document came from by its open moves, that exists, that the person may triage and that offers one; with none, the page shows the empty queue where the document started. "Skip" goes on in the queue of its page only, and frees the claim only while the document is in that queue.
- **Rule (2026-12-14, E04):** the folders of a destination are read from the disk each time that a page shows them, never from memory, on a thread of their own with a deadline of 5 seconds. One reading runs at a time for each destination; while one hangs, the next ones answer at once that it does not answer, and start no thread. The page reads them only for the entry that the person opened, or that is the only one of its queue.
- **Why:** E02 has one actor, so claims cost nothing then; E06 gets "two triagers see different documents" without changing the model.

### AD-16 — Alerts through an outbox, content-free by type (INV-14)

- **Binds:** E03, E10 (alert emails, digest and OKR-4 moved from E06 on 2026-12-12)
- **Prevents:** an alert email that names a document; an email lost when SMTP is down.
- **Rule:** opening an incident writes an outbox row in the same transaction. The `alerts` task sends pending rows and retries every minute.
- **Rule:** the mail builder takes only a struct of kinds and counts. That struct has no field that can hold a name, path or content.
- **Rule (2026-12-24, E10):** the struct holds a kind, a count, a language and the optional address of Pointsman, which is a setting. A link leads to the incidents page or to the overview and holds no identifier.
- **Rule (2026-12-24, E10):** the row is written only when the active revision of that transaction has a mail server and lists the kind; an incident opened before, or while its kind was off, never gets one. Closing an incident deletes its unsent row in the closing transaction; a restore deletes every unsent row (AD-42). One row per incident (`UNIQUE`), deleted with it.
- **Rule (2026-12-24, E10):** the task holds no lock of the database while it talks to the mail server, and every exchange has a time limit of 30 s. It stops a pass at the first failure and waits a minute. A failure is recorded as one of a closed list (`no_answer`, `connection_refused`, `encryption_refused`, `sign_in_refused`, `message_refused`, `other`); the words of the server go nowhere. An accepted email sets `sent_at` and writes `alert.sent` in one transaction. A stop between the acceptance and that transaction can send an email twice.
- **Rule (2026-12-24, E10; INV-13):** the connection is encrypted before a name, a password or an email is sent (TLS, or STARTTLS that the server must offer), and the certificate is checked against the authorities of the system. No setting skips either (administrator, 2026-12-24).
- **Rule (2026-12-24, E10, arrival email):** the email about new documents has no outbox row: at most one is ever due, and it is written when it leaves. One row of state (`arrivals`) holds when intake last noted new documents, when the last arrival email left, and a mark: the id of the last event of the journal when documents were last announced. Intake writes the note once, at the end of a cycle that took at least one document, when the active revision has a mail server and the arrival email on; otherwise it moves that mark to the last event, so that these documents are never announced. The migration sets the mark to the last event of the journal. A document is new when its event `document.taken` comes after the mark: the ids of the events follow the order of the writes and never repeat, while two times can be equal and the id of a document is made before its copy.
- **Rule (2026-12-24, E10, arrival email):** the `alerts` task sends the arrival email after the incident emails of a pass, when a note exists and the pause since the last arrival email is over; the pause is measured on stored times and holds over a restart. It counts the documents past the mark that still wait (queued, held or being routed): with none, it drops the note and sends nothing; otherwise the email tells the number of all documents that wait. A document that returns to its queue is not taken again, and is not new. The acceptance sets the time of the email, moves the mark to the last event at the count and writes `alert.sent` in one transaction. A failure stays on the row with its reason, is tried again every minute, and counts among the emails that wait. The note is dropped when the mail server or the arrival email leaves the configuration, and by a restore (AD-42).
- **Rule (2026-12-24, E10, digest):** the digest has no outbox row either: at most one is ever due, and it is written when it leaves. One row of state (`digests`) holds a mark, the last digest time that was handled, and the reason and time of a failed sending. A digest time is a moment of the schedule: a day of `alerts.digest_days` at `alerts.digest_at`, read in the time zone of the system as the night of the snapshot is (a time that the clocks skip counts as much later; of a repeated one, the first counts). After the incident emails and the arrival email of a pass, the `alerts` task (not `jobs`: it owns the sender and its retry) finds on its clock the last digest time up to now; when that time is later than the mark, it counts, sends, and in one transaction sets the mark to that digest time and writes `alert.sent`. The mark never depends on how long a sending took, and several digest times that passed during a stop or a failure give one digest, with the counts of the moment it leaves. A failure stays on the row with its reason, is tried again every minute, and counts among the emails that wait. The mark is set to the present by the migration, by an activation that changes the days or the time or brings a mail server, by the removal of the mail server, and by a restore (AD-42): no digest leaves for a time before any of them.
- **Rule:** the mailer sends one email per incident, at most one arrival email per pause (2026-12-24) and one digest per configured period; it never sends one per file or per scan of an input.
- **Rule (2026-12-24, E10-REQ-26, decided by the administrator):** the digest also carries the count of open incidents, per kind, and among the waiting documents the count of those that are held. Its counts are those that the overview shows at that moment: the queues and the inputs that the configuration names. It is also sent when nothing waits, and says so. Only numbers and members of closed lists (reasons, kinds) reach the code that writes it.
- **Rule (WF-I6):** the digest carries, per kind, the count of waiting documents and the count of files present but not taken in inputs. It carries no age (OQ-18, decided 2026-12-12): INV-14 stays as written, and the age of the oldest waiting document shows on the overview only.
- **Check:** retry every minute keeps incident-to-email under 15 minutes while SMTP answers, inside OKR-4 Good (< 1 h).

### AD-17 — Container contract

- **Binds:** E01, E02, E07
- **Prevents:** a container that cannot write to the shared folders (the Paperless UID 1034 lesson); state written inside the image; copies written into an empty folder Docker created; container logs growing without bound.
- **Rule:** the image runs as a non-root user. The Compose file sets `user: "<uid>:<gid>"` to the NAS account that owns the shares, and `group_add` for any group a destination's `file_group` names (WF-C3; decided 2026-12-12 with `file_group`).
- **Rule:** two mount kinds: `/data` (database, configuration revisions, internal store, snapshot), and a few parent folders (the NAS shared folders in use), mounted under `/nas/`. Inputs and destinations are paths below them, set in the web UI, so adding a destination changes no Compose file. Pointsman mounts no network share itself.
- **Rule (NAS trial J2):** a destination and its staging folder lie under one bind mount, because a rename between two bind mounts fails with `EXDEV` even on one disk. The install guide mounts one parent folder per NAS volume in use, holding the destinations and their staging folders; the configuration check and the destination check compare mounts, not devices (E02 AD-24, AD-27).
- **Rule:** the Compose file declares each bind mount with `create_host_path: false`, so a missing shared folder stops the start instead of becoming an empty folder that passes the INV-5 check.
- **Rule:** the binary listens on one port, set by the environment variable `POINTSMAN_PORT` (default 8080), and serves `/health` for the smoke test and the executor liveness (AD-11). The Docker healthcheck runs `pointsman healthcheck`, so the image needs no `curl`.
- **Rule (RM-I8):** the Compose file sets log rotation for the container (`logging` with the `json-file` driver, a maximum size and a maximum file count).
- **Rule:** the image is `linux/amd64` only.

### AD-18 — Undo removes only what Pointsman may remove

- **Binds:** E03
- **Prevents:** undo deleting a file another tool or person changed, a file Pointsman did not create, or a record a consumer keeps; undo misreading an unmounted share as "consumed".
- **Rule (WF-I3):** undo runs the destination check (INV-5) first. IF a destination of the routing is unreachable, THEN undo refuses and says which; nothing changes.
- **Rule (WF-I2):** undo never deletes a copy tracked as `already_present`; it reports "was already there".
- **Rule:** undo deletes a copy only WHERE the destination allows deletion (AD-34), or a person confirms it, and only when the file still exists at the recorded path with the fingerprint. Otherwise undo reports the copy as gone (for a destination that takes files: taken; otherwise: may already have been taken) or changed, and each copy left opens an incident ("downstream correction needed") until a person resolves it.
- **Rule (WF-M2):** undo returns the document to the queue it was routed from, from its retained original. IF that queue no longer exists, THEN to its input's queue; IF neither exists, THEN undo refuses with a message.
- **Rule:** undo is a person-only action (AD-38).
- **Rule (2026-12-13, E03):** the history offers the undo on the latest completed routing of a document that is still routed; it covers every copy of the document that was not removed, also those of earlier routings. The check covers each destination that holds such a copy; a hang or a copy that cannot be read refuses the undo like an unreachable destination.
- **Rule (2026-12-13, E03):** IF a destination is no longer configured, or has another folder while the old one is missing, THEN there is no check and its copy is left.
- **Rule (2026-12-13, E03):** a person's "leave" wins over `allow_delete`. A copy that needs a choice and has none leads back to the confirmation, and nothing is written.
- **Rule (2026-12-13, E03):** each copy left, gone or changed opens one incident `correction_needed`, except one that was `already_present`. At most one is open per copy and kind. One that a person answered never opens again; one that Pointsman closed may.
- **Rule (2026-12-13, E03):** Pointsman removes a copy without a choice only when the confirmation announced its removal; otherwise it asks again.
- **Rule (2026-12-13, E03):** Pointsman never removes a file that another document counts on: a copy `present` or `left` at the same path, of a document with the same content that is `routed` or `routing`. This holds for every removal, not only in an undo.
- **Rule (2026-12-14, review of E04):** this holds for another copy of the same document too, since a destination that was changed or removed may have led to the same file.
- **Rule (2026-12-14, second review of E04):** between two destinations where nobody chooses a folder, two copies are one file when path and name are equal, byte for byte, and no other folder is looked at. WHEN one of the two copies is in a chosen folder, THEN the opened folders are compared (device and inode), which sees links, mounts and folders renamed in capitals only, and two folders that the disk tells apart are two places whatever their names. Names that differ in capitals or in the way that accents are written are one file only when both lead to the same inode. All comparisons of one removal share one short deadline and one thread; while that thread hangs, its folders are not asked again. A folder that does not answer, or is not there while its share may not be mounted, leaves the file in place, and the page says that it could not be checked.
- **Rule (2026-12-14, second review of E04):** a copy that a document found at its place (`already_present`) counts on a file that another copy may take away. WHEN the file is deleted, the records of this kind that the comparison found, of documents that wait or were discarded, become `removed` in the same transaction, so that their next routing makes the copy. A copy that Pointsman delivered itself keeps its record and its incidents.
- **Rule (2026-12-14, third review of E04):** a copy that Pointsman delivered itself counts on the file whatever the state of its document: also while it waits or is discarded. The file may be its only one, so a removal for another document leaves it.
- **Rule (2026-12-14, second review of E04):** a removal and a routing never meet on one file. The removal writes `removing` in a transaction that checks again who counts on the file. A routing that would count on it looks for such a removal in the transaction that begins it, and again in the one that records `already_present`: it ends the removal when nobody runs it any more, waits or fails when somebody does, and is refused before its begin with `copy_going`. This holds for every destination.
- **Rule (2026-12-13, E03):** IF a removal of a copy is still open, THEN the undo is refused, also when its destination is no longer found.
- **Rule (2026-12-13, E03):** IF a removal fails, THEN the undo stops, is marked `incomplete` with the destination, and the document stays `routed`.
- **Rule (2026-12-14, E03):** other incidents are `route_not_completed` (about a document), `routing_overdue` (document and routing), `copy_not_taken` (a copy) and `snapshot_failed` (Pointsman itself). At most one is open per kind and subject. No earlier failure gets one when the database is upgraded.
- **Rule (2026-12-14, E03):** a `copy_not_taken`, open or settled, replaces no decision about the copy: an undo, a discard or another entry asks about it and opens `correction_needed` as for any other.

### AD-19 — Rust toolchain and edition pinned

- **Binds:** all
- **Prevents:** CI and the developer building with different compilers.
- **Rule:** `rust-toolchain.toml` pins Rust 1.100.1; `Cargo.toml` uses edition 2024. Upgrades are deliberate pull requests.

### AD-34 — Destination contract and consumer behaviour

- **Binds:** E02, E03, E05, E07
- **Prevents:** undo or rollback destroying a record a consumer keeps (RM-D1); Pointsman inferring consumption from presence (WF-C1); a consumer that cannot remove Pointsman's files (WF-C3); unfinished copies seen by a consumer that watches subfolders (WF-C4); an implicit promise to consumers (WF-D5, RM-D4).
- **Rule:** each destination declares `consumer`: `takes` (the consumer removes each file it takes), `keeps` (files stay in the folder), or `unknown`. Default `unknown` (initiative decision).
- **Rule:** each destination declares `allow_delete`, default `false`. WHILE it is `false`, Pointsman deletes a copy there only after a person confirms (AD-35). The administrator sets it `true` where the consumer permits deletion. The configurator warns, without refusing, when it is `true` on a `keeps` or `unknown` destination.
- **Rule:** reports word a missing copy by behaviour: `takes` — taken; `keeps` or `unknown` — may already have been taken. Pointsman never states as fact that a copy in a `keeps` or `unknown` destination was or was not used.
- **Rule (2026-12-14, review of E04):** `keeps` has words of its own, in place of those above. Where files stay, nobody takes a copy: one that is gone was perhaps moved, renamed or deleted, and one that is there may already be relied on. This amends E02-REQ-81, which now holds for `unknown` alone.
- **Rule:** per-destination settings also cover: `on_name_taken` (`suffix` default, or `refuse`), `staging` (a folder under the same bind mount as the destination, AD-17), `marker` and `marker_in_parent`, `watches_subfolders` (a staging folder inside the destination is a warning, and an error when this is `true`), `file_mode` and `file_group` applied to each copy before publish (WF-C3), `copy_timeout` (AD-11, default 300 s). `watches_subfolders`, `file_mode`, `file_group` and `on_name_taken = "refuse"` are kept as advanced settings (E02-OQ-29, decided 2026-12-12). E03 adds `expect_taken_within` for `takes` destinations: a copy still present after that delay opens a content-free incident "copy not taken after delay" (initiative decision).
- **Rule (WF-C7):** Pointsman never writes a probe or test file into a destination. It learns about a consumer only from real copies.
- **Rule (2026-12-14, E03):** `expect_taken_within` (minutes, 1 to 43200, no default) is the delay within which a destination with `consumer = takes` is expected to take each copy; elsewhere it is a warning and has no effect. A copy still `present` after it, in the folder that the destination has now, opens `copy_not_taken`. Pointsman never deletes, moves or writes anything because of it.
- **Rule (2026-12-14, E03):** a delay where files are taken needs a `marker`; without one the configuration is refused. An unmounted share shows an empty folder, which nothing but a marker tells from a folder whose files were taken: the copies would be recorded as `gone` for good. `watch` looks at no destination without a marker.
- **Rule (2026-12-14, E03):** a task of its own, `watch`, looks at the late copies at most once a minute, the oldest first. It compares the content once, before the incident opens, then only existence, kind and size. A copy found gone or changed is recorded as such (AD-35), which closes its incident. A missing folder or marker, an error or no answer changes nothing. It starts no look at a destination where an earlier one still hangs, and records nothing about a document that a person works on.
- **Rule (2026-12-14, E04):** `marker` is looked for in the folder of the destination, also for a copy in a chosen folder. Where the marker is there and the chosen folder is not, the copy is gone. Without a marker, an absent chosen folder is a destination that is not available (`folder_missing`), since an unmounted share looks the same. `watch` looks at every copy whose destination had the folder that it has now, whatever the chosen folder and the subfolder.
- **Rule:** a written destination contract, `docs/destination-contract.md`, states what Pointsman guarantees any consumer: the final name appears in one step, complete and verified; Pointsman never overwrites; it may add ` (2)` before the extension (or refuse, per destination); temporary files are only `.pointsman-*.part`, in the staging folder or the destination; it deletes only its own unchanged copies, and only on a failed publish or an undo, per `allow_delete` or a person's confirmation; "routed" means delivered and verified, not accepted; the pre-copy check is Pointsman-side only. It also states that a file Pointsman deletes (a copy, or an input's source) is gone: on the reference NAS the recycle bin catches deletions over SMB or File Station only, not a container's (NAS trial J2). It also states what the installer must check: the consumer ignores dot files or a staging folder is set; the staging folder sits under the same bind mount as the destination; permissions let the consumer read and remove the copies; the marker sits where the consumer does not touch it (the parent folder for consumed folders, WF-C6).
- **Why:** an arbitrary consumer is any folder-watching tool, an ERP, a sync client or a person. Only the installer knows its behaviour, so Pointsman asks, defaults to the safe reading, and writes down its own side.

### AD-35 — Copies are tracked; partial delivery; a re-route delivers only missing copies

- **Binds:** E02, E03, E05
- **Prevents:** a document returned to its queue while copies stay downstream unaccounted for (WF-B1); a re-route that delivers a second copy to a consumer that already took one (RM-I3); a different entry leaving a stray copy nobody knows of.
- **Rule:** `store` keeps one `copies` row per file Pointsman placed in, or found already present at, a destination for a document: destination, folder, final name, routing, step, and `already_present`. A copy's state is `present`, `removed` (Pointsman deleted it, fingerprint matched; from E03 also: a person said that it is no longer there), `gone` (not at its path when Pointsman looked), `changed` (other content at its path; never deleted) or `left` (a person chose to leave it downstream).
- **Rule:** a copy row commits in the same transaction as the step that published it (AD-11).
- **Rule (decided by the administrator 2026-12-13):** a copy is **delivered** in every state but `removed`: also when it is `gone`, `changed` or `left`. A document is partially delivered WHILE it waits (`queued` or `held`) with a delivered copy (AD-10).
- **Rule:** WHEN a routing starts on a partially delivered document, every copy step whose destination already has a delivered copy of this document is skipped; only the missing copies are staged and published. The executor looks whether the copy still matches at its path; IF not, it records and journals the new state, and does not deliver the copy again.
- **Rule (decided by the administrator 2026-12-13):** Pointsman never delivers twice by itself, whatever the consumer. To deliver a copy again, a person takes the file from Pointsman's page. This replaces the rule that delivered a `gone` or `changed` copy again.
- **Rule (2026-12-13, E03):** WHEN a person settles an incident about a copy as "removed there", the copy becomes `removed`, and a later routing delivers it again; "kept there" changes no copy. Pointsman cannot check the answer, and says so. This amends the rule above: without such an answer, a person still takes the file from Pointsman's page.
- **Rule (2026-12-13, E03):** a document is partly delivered when a routing later than its latest undone one delivered a copy that was not removed. Copies that stayed after an undo make it "undone" until then.
- **Rule (2026-12-13, E03):** a copy with an incident, open or settled, needs no second decision when another entry leaves it out. WHEN a routing ends as `done`, each copy it counted on closes its open `correction_needed`, and each copy its route leaves out opens one, also when the copy was already gone or changed, unless it was `already_present`. WHEN Pointsman removes a copy, its incidents close.
- **Rule (2026-12-14, E03):** WHEN a routing ends as `done`, a copy of Pointsman that it counted on and that was `left` becomes `present` again, in the same transaction: it is wanted where it is, and a delay counts for it again. No event of its own: `routing.done` names it as delivered earlier. A copy that was `already_present` keeps its state.
- **Rule (2026-12-14, E04):** the place of a copy is its destination and its chosen folder together. Everything that goes by the destination above goes by this place: the skip of a delivered copy, the copies that a route leaves out, and what a page or an event names. Another chosen folder of the same destination is another place: the copy in the first one is left out, and the page asks what becomes of it. The subfolder is no part of the place: after a change of `subfolder`, a copy in the same chosen folder still counts. Turning `choose_folder` on or off makes another place too.
- **Rule (E02-OQ-23c, decided 2026-12-12):** "same entry" is read per destination: whatever entry is chosen, a destination that already has a delivered copy is skipped.
- **Rule (E02-OQ-23a, decided 2026-12-12):** IF the chosen entry's route leaves out a destination that has a delivered copy, THEN the routing starts only after one confirmation, with a person's decision for each such copy that is `present`, `leave` preselected (a `gone` or `changed` one is listed without a choice): remove it (AD-34) or leave it (`left`, tracked and reported; from E03 an incident "downstream correction needed").
- **Rule:** a person may remove a copy of a partially delivered document at any time, with confirmation. Pointsman deletes it only if it still matches the fingerprint and is not `already_present`.
- **Rule:** copy removals and leave decisions are person-only actions (AD-38), journaled with the person.
- **Why:** the copies table is the memory INV-1 restated needs. Undo (E03), the "copy not taken after delay" incident (E03), the restore check (AD-36) and the journal export (AD-39) read the same rows.

### AD-36 — Consistent nightly snapshot of `/data`, and a written restore

- **Binds:** E02, E03, E07
- **Prevents:** a file-level backup of a database in WAL mode that does not match `documents/` (RM-B1); a restore that brings back as `queued` documents routed since the backup, so a consumer imports them twice.
- **Rule:** `jobs` writes a snapshot every night at `[snapshot] at` (local time of the container; default 02:30) while `[snapshot] enabled` (default `true`). The snapshot is one folder: `/data/snapshot/`.
- **Rule:** a snapshot is built in `/data/snapshot.new/`: `VACUUM INTO` writes `pointsman.db`; then every document file the snapshot's rows reference and that is not expired is hard-linked into `documents/` (files under `/data/documents/` never change, AD-9, so a link is a consistent copy at no space cost); the snapshot database is marked "restored" (a `meta` row) and fsynced. Then `/data/snapshot/` becomes `/data/snapshot.previous/` and `snapshot.new` becomes `snapshot`, by renames.
- **Rule:** `jobs` runs the snapshot and the purges (E03) one after the other, never at the same time. IF free space is below `[store] min_free_mb`, THEN the snapshot is skipped; a failure or a skip is journaled and shown as a notice on every page until a snapshot succeeds (E02-REQ-101; from E03 an incident).
- **Rule (2026-12-14, E03):** the transaction that journals a failed or skipped snapshot opens `snapshot_failed` while snapshots are on; the next written snapshot, or the revision that turns them off, closes it.
- **Rule (2026-12-14, E03):** the purges run once a night at `[snapshot] at`, right after the snapshot, also when it is off, skipped or failed. Never at a start, nor when a revision is saved; a night that was missed waits for the next one. Each purge that had something to delete journals `purge.done`. A failure opens `purge_failed`; the next night without one, or the revision that turns the purges off, closes it.
- **Rule:** the NAS backup copies `/data/snapshot/`; its own versioning keeps the history. The install guide says so, and that the backup's destination and encryption are the installer's duty (RM-I8).
- **Rule:** the restore procedure, `docs/backup-and-restore.md`, is: stop the container; replace the content of `/data` with the content of a snapshot folder; start. No command is needed.
- **Rule:** WHEN Pointsman starts on a database marked "restored", it first runs the restart recovery (AD-12), then sets every `queued` document to `held` with reason `restored`, journals `system.restored`, and clears the mark, in one transaction. A person checks each held document's destinations before confirming it.
- **Why:** documents waiting in `/data` exist nowhere else from E02 on, and routings before E06 are real. A snapshot built by the process itself is consistent by construction, and the "restored" mark makes a restore safe even when done by hand.

### AD-37 — Per-queue access rights through one check

- **Binds:** E02 (call sites), E06 (rules and storage)
- **Prevents:** every triager seeing every document (RM-I5, OQ-7 settled: per-queue rights in v1); E06 hunting down every query that lists documents.
- **Rule:** one function, `auth::may(actor, action, scope)`, decides every access. Actions: view a queue's documents, route, confirm a hold, remove or leave a copy, undo, discard (and return, 2026-12-13), open a retained original, configure, export the journal. Scope: a queue id or the whole install.
- **Rule:** from E02, every page, fragment, file route and count that shows a document goes through `auth::may` for the document's queue; lists filter by it. Until E06, `auth::may` allows everything.
- **Rule (E06):** E06 settles how rights are stored and set (per user or group, per queue) and the two roles: the administrator configures and exports the journal; who may discard is settled there (since 2026-12-13 whoever may use the queue discards, with a confirmation, in place of the administrator's trash); users triage the queues they may see.
- **Rule (2026-12-14, E04):** moving a document and sending it back ask `auth::may` for both queues, the one that it leaves and the one that it enters. The page offers neither an entry nor a way back to a queue that the person may not use.
- **Why:** rights are a check on the `Actor` (AD-14); with the call sites in place from E02, E06 changes one function and adds its tables.

### AD-38 — Person-only actions and the agent boundary (v2)

- **Binds:** E02–E06, (E08)
- **Prevents:** an agent executing a routing or confirming its own proposal; v2 reshaping the store's mutation functions.
- **Rule:** the `store` functions that start a routing, confirm a hold, remove or leave a copy, undo, discard, return and resolve an incident take a `PersonActor`, a type that cannot hold an agent or the system. `activate_revision` takes a person, or the system for schema conversion and the repair CLI; never an agent.
- **Rule (2026-12-13, E03):** Pointsman closes by itself an incident that it can check (it removed the copy, a routing counts on it, the undo ended), with the actor of that change and no answer. Only a person answers an incident about a copy. Nobody settles an unfinished undo by hand: its end closes the incident. At start the actor is `system:startup`.
- **Rule (2026-12-14, E03):** a person answers `copy_not_taken` only with "stays there"; the copy then never opens one again. The revision that withdraws or lengthens a delay closes the incidents that it no longer justifies, with its actor. What the task `watch` records has the actor `system:watch`.
- **Rule (2026-12-14, E04):** only a person moves a document or sends it back. Moving a held document does not confirm its hold.
- **Rule (v2):** a **Proposal** is its own noun and table, never a routing. An agent never holds a claim and never executes. A person who accepts a proposal is the routing's actor; the routing records the proposing agent.
- **Why:** the boundary is fixed now (initiative decision) and costs only a type in E02.

### AD-39 — Records and personal data: triage time, logs, journal export, security events

- **Binds:** E02, E03, E06, E07
- **Prevents:** per-person triage times that amount to monitoring (RM-I6); file names in container logs that outlive every retention (RM-I8); a journal that cannot serve an SME's audit (RM-I7).
- **Rule:** the triage time is stored without identity: when a routing starts, `store` adds one to a per-day count of triage durations in whole seconds (from the claim to the routing start, capped). The count has no actor, no document and no order. The journal records no claim event. Each routing still records its actor (INV-8).
- **Rule:** logs carry ids (document, routing, configuration ids) and error kinds, never a file name, a path below `/nas` or content. Log rotation is in the Compose file (AD-17).
- **Rule:** v1 includes a journal export (CSV, administrator only, AD-37) with, per event: time, kind, actor, document fingerprint, entry, destinations and final names. E06 builds it (OQ-15, decided 2026-12-12).
- **Rule (E06):** the journal records security events: user created, role changed, password reset, login succeeded and failed, opening or downloading a retained original.
- **Rule:** the journal retention is at least the retention of originals (AD-13).

## Consistency conventions

| Concern | Convention |
| --- | --- |
| Shared nouns | PRD nouns verbatim in code, UI keys and docs (`Document`, `Queue`, `Entry`, `Route`, `Routing`, `Step`, `Copy`, `Incident`, `Proposal`) |
| Configuration ids | Lowercase ASCII, words joined by `-`; stable once used in the journal |
| Database names | `snake_case` tables in the plural (`documents`, `routings`, `steps`, `copies`, `journal_events`, `fingerprints`) |
| Record ids | UUIDv7, text form |
| Times | Stored as UTC RFC 3339 text; shown in the container's `TZ` |
| Fingerprint | SHA-256, lowercase hex |
| Journal event kinds | `noun.verb_past`, for example `document.taken`, `routing.started`, `routing.done`, `routing.undone`, `copy.removed`, `incident.opened` |
| Errors | One `Error` enum per module (`thiserror`); handlers map it to an HTML error fragment with a Fluent key, never a raw message |
| Logs | `tracing` to stdout only; no remote sink (INV-13); ids and error kinds, never file names or paths (AD-39) |
| Fluent keys | `<screen>-<element>`, for example `queue-empty`, `routing-refused-missing` |
| URLs | Plain paths, no API version: `/queues/{id}`, `/documents/{id}`, `/history`, `/incidents`, `/config` |
| File writes outside `/data` | Only the executor writes into destinations, only by AD-11, and never a probe file (AD-34) |

## Stack

Versions read from crates.io, GitHub and static.rust-lang.org on 2026-12-11.

| Name | Version | Role |
| --- | --- | --- |
| Rust | 1.100.1, edition 2024 | Toolchain |
| tokio | 1.54.1 | Async runtime; blocking threads with deadlines for file operations (AD-11) |
| axum | 0.8.9 | HTTP server and router |
| tower-http | 0.7.1 | Headers (CSP), compression, tracing |
| askama | 0.16.1 | Compile-time HTML templates |
| htmx | 4.0.2 | Fragment swaps, vendored |
| rust-embed | 8.14.0 | Assets, templates' static files and locales inside the binary |
| fluent-templates | 0.15.1 | Fluent lookup with embedded bundles |
| rusqlite | 0.44.0, feature `bundled` | SQLite, no system library; `VACUUM INTO` for the snapshot (AD-36) |
| toml | 1.2.3 | Configuration exchange format, import and export |
| serde | 1.0.230 | Configuration and form types |
| serde_json | 1.0.157 | Journal `data` objects (from E02) |
| arc-swap | 1.9.5 | Live configuration snapshot |
| sha2 | 0.11.3 | Fingerprints |
| uuid | 1.29.3, feature `v7` | Record ids |
| jiff | 1.1.1 | Times and time zones |
| globset | 0.4.22 | Input ignore patterns (E02), exclusion patterns (E04) |
| unicode-normalization | 0.1.26 | Search in the names of folders without accents (E04) |
| rustix | 1.1.6, feature `fs` | `access(W_OK)`, `renameat2` with `RENAME_NOREPLACE`, `posix_fadvise` (from E02; function names from memory, checked by S3) |
| lettre | 0.11.26, rustls with aws-lc-rs and the certificates of the system (2026-12-24: rustls 0.23 deprecates its ring provider) | SMTP (E10) |
| argon2 | 0.6.0 | Password hashing (E06) |
| tracing | 0.1.44 | Logs |
| tempfile | 3.27.0, dev only | Temporary folders and database in fault tests |

Choices with a trade-off carry an AD: axum and askama with htmx (AD-2), Fluent (AD-4), configuration in SQLite with TOML exchange (AD-5, AD-20), SQLite through rusqlite (AD-8), rename-without-replace publish, no hard-link fallback (AD-11). Rejected: a Svelte or Leptos front end (second build chain, or a young framework for one developer); `rust-i18n` (weaker plural rules); `sqlx` (async gains nothing at this load; compile-time checks need a database at build time); a backup sidecar container (breaks AD-1).

## Structural seed and operations

**Environments.** Developer machine (`cargo run` against local folders), CI on GitHub Actions, the NAS. No staging: tags `0.x` are pre-releases until E07. Routings on the NAS before E06 are real (initiative decision).

**Deployment.** One image `gcorbaz/pointsman:<version>` on Docker Hub; one Compose file in the repository. Build stage `rust:1.100-trixie`; runtime stage `debian:trixie-slim` with `ca-certificates` only; the binary links dynamically against the glibc of both. [ASSUMPTION: trixie as base; E01 story 1 confirms the tags.]

**Operational envelope.**

| Concern | Rail |
| --- | --- |
| Load | 10–30 documents per week, peaks during archive campaigns (own input and queue advised); two concurrent triagers |
| Triage time | Server-rendered page on the LAN; target page response < 300 ms so the 30 s median depends on the person, not the tool |
| Disk | Intake pauses below `[store] min_free_mb` of free space on `/data`; the overview warns below twice that value (AD-7) |
| Backups | Nightly consistent snapshot in `/data/snapshot/` from E02 (AD-36); the NAS backup copies that folder. Written restore procedure in `docs/backup-and-restore.md` from E02 |
| Recovery | Restart is safe by AD-12; a restore holds every unrouted document for a person's check (AD-36) |
| Liveness | `/health` reports the executor (idle, running, stalled) and the age of the oldest running routing (AD-11) |
| Logs | Ids only (AD-39); rotation in `compose.yaml` (AD-17) |
| Metered cost | None; no paid service. SMTP belongs to the installer |
| Pre-ship gates | CI: format, clippy with warnings as errors, tests, secret scan, image build; release: smoke test on `/` and `/health`, image secret scan (E01). From E02, CI also runs the fault tests of E02 AD-33 (INV-1, INV-2, INV-3, INV-5, INV-7, INV-9, the snapshot restore) |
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
├── docs/configuration.md, docs/journal.md,
│   docs/destination-contract.md, docs/backup-and-restore.md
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
    STEP ||--o| COPY : "publishes"
    DOCUMENT ||--o{ COPY : "has downstream"
    ROUTING ||--o| INCIDENT : "may open"
    DOCUMENT ||--o| CLAIM : "may be claimed by"
    DOCUMENT }o--o| FINGERPRINT : "matches when routed"
    JOURNAL_EVENT }o--o| DOCUMENT : "concerns"
    JOURNAL_EVENT }o--o| ROUTING : "concerns"
    INCIDENT ||--o{ OUTBOX : "is announced by"
    USER ||--o{ SESSION : "holds"
    USER ||--o{ CLAIM : "takes"
    CONFIG_REVISION ||--o{ ROUTING : "ran"
    TRIAGE_TIME_COUNT }o--|| DAY : "counts, no actor"
```

## Contract index

| Contract | Status | Owning epic | Canonical path |
| --- | --- | --- | --- |
| Configuration schema and TOML exchange format | Settled for E02: [contract.yaml](../tickets/epic-first-switch/arch-epic-first-switch/contract.yaml) `configuration`, `validation` | E02, extended by E03–E06 | `docs/configuration.md`, `examples/pointsman.toml` |
| Database schema | Settled for E02: [migration-0001.sql](../tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql) (three files) | E02, extended by E03, E06 | `migrations/` |
| Journal event kinds | Settled for E02: contract.yaml `journal`; names reserved for E03, E06, E10 | E02, extended by E03, E06, E10 | `docs/journal.md` |
| Destination contract | Content fixed by AD-34; written in E02 S3 | E02, extended by E03 (`expect_taken_within`) | `docs/destination-contract.md` |
| Snapshot layout and restore procedure | AD-36; E02 AD-42 | E02, completed by E07 (install guide) | `docs/backup-and-restore.md` |
| `/health` body | E02 AD-41 | E01, extended by E02 | contract.yaml `web.health` |
| Journal export format | Fields fixed by AD-39 | E06 | `docs/journal.md` |
| Access check | AD-37 (call sites E02, rules E06) | E02, E06 | `src/auth/` |
| Fluent keys | Convention only; E02 keys in contract.yaml `routing_outcomes` and validation codes | E01 | `locales/` |
| Compose file and volumes | AD-17 (log rotation, `group_add`) | E01, documented by E07 | `compose.yaml` |

## Capability map

| Epic | Capabilities | Modules | Governing ADs |
| --- | --- | --- | --- |
| E01 Pipeline and skeleton | CAP-13 | `web`, `i18n`, CI, Dockerfile, `compose.yaml` | AD-1, AD-2, AD-3, AD-4, AD-17, AD-19 |
| E02 First switch | CAP-1, 2, 4 (minimal guard), 5, 6, 7 | `config`, `store`, `intake`, `routing`, `queues`, `auth` (stub), `jobs` (snapshot), `web` | AD-5–AD-12, AD-14, AD-15, AD-20, AD-34–AD-39 |
| E03 Safe routing | CAP-2, 3, 4 | `store`, `routing`, `jobs` | AD-10–AD-13, AD-16, AD-18, AD-34, AD-35, AD-38 |
| E04 Dynamic queues | CAP-5, 6 | `queues`, `routing` | AD-6, AD-10, AD-11, AD-15, AD-37 |
| E05 Configuration (completes the configurator) | CAP-7 | `config`, `store`, `web` | AD-5, AD-6, AD-20, AD-34 |
| E06 Users (split 2026-12-12: users, roles, per-queue rights, security events, journal export) | CAP-6, 8, 10 | `auth`, `i18n`, `web` | AD-4, AD-14, AD-15, AD-20, AD-37, AD-38, AD-39 |
| E10 Alerts (new 2026-12-12; alert emails, digest, OKR-4) | CAP-9 | `alerts` (emails, digest), `web` (SMTP settings) | AD-3, AD-5 (SMTP password), AD-16 |
| E07 Install for others | CAP-13 | docs, `compose.yaml` | AD-1, AD-17, AD-20, AD-34, AD-36 |

E10 needs E03 (incidents) and E06 ([PRD Epic map](../prd-pointsman/prd-pointsman.md#epic-map), 2026-12-12); its place relative to E07, its ticket and `tickets.toml` follow at Sofia's next replan (initiative Notes, 2026-12-12).

## Explicitly deferred decisions

| Decision | Owner | Trigger to revisit |
| --- | --- | --- |
| Exact configuration keys and validation messages | Settled for E02 in contract.yaml; later epics extend | Each epic's refinement |
| Table columns and indexes | Settled for E02; E03, E06 extend | Their first migration |
| Storage and setting of per-queue rights (per user or group); the two roles' exact permissions (owning epic E06, OQ-14 decided 2026-12-12) | E06 (AD-37) | E06 refinement |
| Scheduled journal export into the archive (RM-I7); the export itself is E06 (OQ-15, decided 2026-12-12) | E06 | E06 refinement |
| An administrator-only "purge this document now" with a reason (RM-I8, PRD OQ-12) | Administrator; deferred after v1 (2026-12-12) | After v1 |
| Settled 2026-12-13 (E03): a held document is discarded like any other (E02-OQ-24), a discard is a state and not a copy to a destination (WF-M1, RM-I4), and it exists before E06 for whoever may use the queue (PRD OQ-17). Open: which role may discard | E06 | E06 refinement |
| `expect_taken_within` and the "copy not taken after delay" incident | E03 (AD-34) | Settled 2026-12-14 (AD-34) |
| Digest schedule syntax and SMTP settings other than the password (AD-5) | E10 | Settled 2026-12-24 (E10): `[smtp]`, and `[alerts] digest_days`, `digest_at` |
| Translated labels for configured entries (`label.fr`) | E06 | An SME install asks for two languages |
| Route action that copies into an option list folder and its `input` subfolder | E04 | Settled 2026-12-14: a setting of the destination, no new action (AD-6, AD-11) |
| Reading of the OKR measures and the triage time (a page or an export) | Administrator with Sofia; then the owning epic | Before the first monthly reading after E06 |
| Preview of Office files | After v2 | PRD "later" list |
| Agent actor, Proposal table and MCP keys | v2 (E08), within AD-38 | v2 initiative |

## Review findings: adopted, adapted, not adopted

| Finding | Where | How |
| --- | --- | --- |
| WF-B1, RM-D1, WF-C1, WF-D2, WF-D5, RM-D4 | AD-34, AD-35, AD-11 | Adopted per the administrator's decisions |
| WF-B2 | AD-11, AD-12; E02 AD-29, AD-33 | Adopted: write-ahead final name, recovery probe, fault test |
| WF-I1 | AD-11 | Adopted: `renameat2(RENAME_NOREPLACE)` only; the hard-link fallback dropped (decided 2026-12-12); NAS trial J2: Paperless polls, ignores `.pointsman-*.part`, takes a renamed copy |
| WF-I2, WF-I3, WF-M2 | AD-18, AD-35 | Adopted |
| WF-I4 | AD-11, AD-17; E02 AD-41 | Adopted: per-step deadline, heartbeat, `/health` |
| WF-I5 | AD-7 | Adopted: completeness check; incomplete files stay in the input |
| WF-I6 | AD-7, AD-16 | Adopted for counts; the oldest age stays on the overview, out of the digest (OQ-18, decided 2026-12-12) |
| WF-I7 | AD-7 | Adopted, bounded by `reappear_days` |
| WF-I8 | AD-7, AD-36 | Adopted: free-space threshold; the per-scan cap is not adopted (the threshold protects `/data`; the load is small) |
| WF-M1 | AD-10, AD-13; E02 AD-40 | Adapted: link to the earlier document; undo keeps the index row; no discard exit in E02 (E02-OQ-24, decided 2026-12-12) |
| WF-M3 | E02 AD-26, AD-27 | Adopted: `posix_fadvise(DONTNEED)` before every read-back, limit stated |
| WF-M4 | AD-15 | Adopted; appears from E06 |
| WF-C3 to WF-C7 | AD-34, AD-17 | Adopted; `file_mode`, `file_group`, `watches_subfolders` and `on_name_taken = "refuse"` kept as advanced settings (E02-OQ-29, decided 2026-12-12) |
| WF-C2 (`accept` extension list) | — | Not adopted: not decided; open question |
| WF-D1, WF-D3 | AD-7, AD-38 | Per the administrator's decisions |
| WF-D4 (S4 before S1) | E02 Story seams | Decided 2026-12-12: E02 builds S4, S2, S5, S6, S3, S1; S4 builds the configuration core (E02-OQ-27, E02-OQ-28) |
| WF-D4 (trim per-object revisions) | — | Not adopted: one save per object is the simplest form with the stale check; identical saves add nothing |
| WF-D4, RM-M4 (5 s watcher) | AD-5 | Adopted: reload on use, no timer task |
| RM-M4 (lease renewal) | AD-15 | Not adopted: E02-REQ-34 requires it, and it is one htmx attribute |
| RM-M4 (attempt UUIDs) | E02 AD-27, AD-30 | Adopted: dropped; the state check in `begin_routing` already refuses a repeat |
| RM-M4 (SIGKILL test behind a feature) | E02 AD-33 | Adopted: dropped; the in-process tests and the probe test cover the logic |
| RM-M4 (conversion chain before schema 2) | AD-5 | Adopted: no conversion code until schema 2 |
| RM-B1 | AD-36 | Adopted per the administrator's decision |
| RM-I1, RM-I2, RM-D2 | Context, AD-13 | Per the administrator's decisions; the `archive = true` flag is deferred after v1 (OQ-16, 2026-12-12); the expiring-originals digest count is not adopted (not decided) |
| RM-I3 | AD-35, AD-13 | Adopted |
| RM-I4, RM-I5, RM-I6, RM-I7 | AD-37, AD-39 | Per the administrator's decisions |
| RM-I8 | AD-17, AD-39, AD-36 | Adopted: ids in logs, log rotation, backup duty in the guide; purge-now deferred |
| RM-M1, RM-M2 | AD-7, AD-5, AD-13 | Adopted; RM-M2 floors decided 2026-12-12 |
| RM-M3 | Context | Per the administrator's decision: routings before E06 are real |
| RM-D3 (`retention_owner`), RM-D5 | — | Not adopted: `retention_owner` deferred after v1 (OQ-13, 2026-12-12); RM-D5's marker as readiness signal is in the destination contract |

## Open questions

- **`accept` list per destination (WF-C2)** — refuse before the first copy a type the consumer cannot take? Not decided. Owner: administrator; E05.
- **`retention_owner` per destination (RM-D3, PRD OQ-13)**, **archive flag (RM-I1, PRD OQ-16)** and **purge-now of one document (RM-I8, PRD OQ-12)** — deferred after v1 (initiative Notes, 2026-12-12); they stay open. Owner: administrator.
- **E10's place relative to E07** — set at Sofia's next replan with the epic tickets and `tickets.toml`; E10 needs E03 and E06 (PRD Epic map). Owner: Sofia with the administrator.
- Resolved (2026-12-12): NAS trial J2 — publish by rename without replace only, no hard link (AD-11); Paperless in the reference installation polls every 30 s, ignores `.pointsman-*.part` files and subfolders, and takes a renamed copy within 15 to 30 s; rename without replace refuses an existing name with `EEXIST` through SMB; the run through a container bind mount is untested and low risk (E02 Assumptions); staging under the same bind mount (AD-17); the input is not fed by Synology Drive, the guard stays (AD-7); container deletions bypass the recycle bin (AD-34).
- Resolved (2026-12-12): possibly incomplete files get no "take it anyway" action (E02-OQ-25, AD-7); defaults decided (E02-OQ-26); publish order keeps and unknown last (E02-OQ-23b, AD-11); S4 first, story order S4, S2, S5, S6, S3, S1 (E02-OQ-28, WF-D4); the digest carries no age (OQ-18, AD-16); E06 split, E10 Alerts created (OQ-14, OQ-15); pending destination settings and retention floors kept (E02-OQ-29, RM-M2).
- Resolved (2026-12-11): the configurator starts in E02; the configuration lives in revisions with TOML exchange (AD-5, AD-20).
- Resolved (2026-12-11): iPad Safari shows the whole PDF (E02 ticket Notes).
