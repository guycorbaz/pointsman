---
title: "E02: First switch — Epic Technical Design"
template: arch-epic
version: 1.4.0
status: final
created: "2026-12-11"
updated: "2026-12-13"
epic: E02
parent: _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
sources:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/prd-epic-first-switch/prd-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/ux-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-workflow-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-records-2026-12-11.md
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

- [Context and inherited spine](#context-and-inherited-spine) — ticket, PRD, UX, binding ADs and invariants, the review update
- [Codebase grounding](#codebase-grounding) — greenfield; what E01 leaves; the Kesh finding; the NAS trial J2 results
- [Story seam contracts](#story-seam-contracts) — six stories, the configuration core, what each gives the next
- [Data schema and migrations](#data-schema-and-migrations) — tables, indexes, three migration files
- [Component and state flows](#component-and-state-flows) — intake, routing in two phases, restart probe, snapshot, configuration save
- [Invariants and decisions](#invariants-and-decisions) — AD-21 to AD-33, AD-40 to AD-42
- [Stack](#stack) — added crates
- [Spine impact and deferred](#spine-impact-and-deferred) — what the spine now carries; extension points for E03–E06
- [Open questions](#open-questions) — unsettled, with owners
- [Points to agree with John and Sally](#points-to-agree-with-john-and-sally) — disagreements and answers to their open questions
- [Assumptions](#assumptions) — inferences not yet confirmed

## Context and inherited spine

Epic ticket: [E02: First switch](../epic-first-switch.md). Epic PRD (John, draft): [prd-epic-first-switch](../prd-epic-first-switch/prd-epic-first-switch.md), E02-REQ-01 to E02-REQ-135 (01 to 76 frozen; 77 to 122 added from the review decisions and the settled E02 open questions; 123 to 135 and the amended E02-REQ-90 added in epic PRD 1.4.0 from the decisions of 2026-12-12). UX (Sally, draft): [ux-epic-first-switch](../ux-epic-first-switch/ux-epic-first-switch.md), [DESIGN.md](../ux-epic-first-switch/DESIGN.md), [EXPERIENCE.md](../ux-epic-first-switch/EXPERIENCE.md). Parent: [architecture spine](../../../arch-spine-pointsman/arch-spine-pointsman.md) 1.3.0.

**Update 1.2.0 (2026-12-11).** Integrates the administrator's decisions taken after the [workflow review](../../../reviews/review-workflow-2026-12-11.md) and the [records review](../../../reviews/review-records-2026-12-11.md) (initiative Notes), and the findings the design can fix. Routings before E06 are real copies, so E02 now carries a minimal duplicate guard (AD-40), copy tracking with partial delivery (spine AD-35), consumer settings per destination (spine AD-34), executor liveness (AD-41) and a nightly snapshot with a restore hold (AD-42). The spine's [traceability table](../../../arch-spine-pointsman/arch-spine-pointsman.md#review-findings-adopted-adapted-not-adopted) maps each finding.

**Update 1.3.0 (2026-12-12).** Applies the administrator's acceptance of every joint recommendation on E02-OQ-21 to E02-OQ-29 ([epic ticket](../epic-first-switch.md) Notes, 2026-12-12): `watches_subfolders`, `file_mode`, `file_group` and `on_name_taken = "refuse"` are kept as advanced settings (E02-OQ-29); the publish order (keeps and unknown last, E02-OQ-23b), the per-destination reading of "same entry" (E02-OQ-23c) and the per-copy choice with `leave` preselected and one confirmation (E02-OQ-23a) are decided; E02 has no discard exit for a held duplicate (E02-OQ-24) and no "take it anyway" for a possibly incomplete file (E02-OQ-25); the defaults are decided (E02-OQ-26); the stories build in the order S4, S2, S5, S6, S3, S1 (E02-OQ-27, E02-OQ-28). Alert emails now belong to the new epic E10 (spine AD-16).

**Update 1.4.0 (2026-12-12), final.** Applies the results of the administrator's [NAS trial J2](nas-trial-j2.md) and the two decisions recorded with them ([epic ticket](../epic-first-switch.md) Notes, 2026-12-12): hard links are not used at the destinations, so Pointsman publishes by `renameat2(RENAME_NOREPLACE)` only and the hard-link fallback is gone (AD-27, AD-29, AD-33, contract, migration); the input folder is not, in principle, fed by Synology Drive, so the reappearance guard stays as a safeguard (AD-26). The trial also showed that a staging folder and its destination must sit under the same bind mount; the destination check and the configuration check now compare mounts, not devices (AD-24, AD-27, `staging.other_mount`). E02-OQ-2 is closed; no open question blocks a story.

**Update, S3 (2026-12-13).** Applies the administrator's decision of 2026-12-13, taken with the plan of S3: **Pointsman never delivers twice by itself.** A delivered copy that is gone or changed still counts as delivered, whatever the consumer (AD-27, spine AD-35). With it, a step that cannot be settled refuses the next routing with the new code `uncertain` (AD-29).

Owns intake (CAP-1), route execution (CAP-2), the minimal duplicate guard (CAP-4, first cut), queues without nesting (CAP-5), the triage UI (CAP-6) and the configurator with TOML exchange (CAP-7). Moves routed through Pointsman (OKR-1): Passable 80 %, Good 95 %, read after E06; counter-metric median triage time ≤ 30 s, kept without identity (E02-REQ-114).

Binding invariants: all or nothing as restated (INV-1), verified release (INV-2), no silent double routing in its minimal form (INV-3), when in doubt nothing (INV-4), destination check (INV-5), stable files only (INV-7), actor recorded (INV-8), no hidden half route (INV-9, E02-OQ-4 accepted), configuration only (INV-11), no secrets shipped (INV-12, for the example file), data stays inside (INV-13). The epic ticket's `invariants` list still lacks INV-3 and INV-9 (Points to agree with John).

Inherited read-only, by handle: one binary (AD-1), htmx without a JavaScript build (AD-2), nothing leaves the network (AD-3), Fluent everywhere (AD-4), configuration as whole revisions (AD-5), web configurator from E02 (AD-20), named objects by id (AD-6), intake by polling and completeness (AD-7), SQLite single record (AD-8), document identity (AD-9), queues as rows and the held reasons (AD-10), stage-then-publish executor (AD-11), restart probe (AD-12), actor on every mutation (AD-14), claims (AD-15), container contract (AD-17), toolchain (AD-19), destination contract and consumer behaviour (AD-34), copies and partial delivery (AD-35), snapshot (AD-36), access check (AD-37), person-only actions (AD-38), records and personal data (AD-39). Local decisions keep AD-21 to AD-33 and continue at AD-40, after the spine's AD-39.

## Codebase grounding

Greenfield: the repository holds no Cargo project. E01 comes first and leaves, per its [ticket](../../epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md): the crate with `src/main.rs`, an axum router serving `/` and `/health`, Fluent bundles with the CI completeness check (E01-REQ-20), embedded assets under CSP `default-src 'self'`, `POINTSMAN_PORT`, a non-root image, a Compose file, and CI running format, clippy, tests and secret scans. E02 builds on those and adds the modules `config`, `store`, `intake`, `routing`, `queues`, the `auth::may` stub, the `jobs` snapshot and the E02 parts of `web`.

Two facts read from outside code shape this design:

- **Kesh does not ignore temporary files.** `crates/kesh-api/src/inbox_import.rs` (Kesh commit 890ac04fe) lists the inbox top level, keeps every regular file or symlink, and moves a file whose extension is not `pdf`, `png`, `jpg` or `jpeg` to `failed/` as `UNSUPPORTED_FILE_TYPE`. It skips directories. A `.pointsman-<id>.part` file present during a Kesh import run would land in Kesh's `failed/`. Hence the optional `staging` folder, which should sit beside the destination, not inside it (AD-27, WF-C4). Kesh imports on demand and leaves imported files in place or moves them; which is the administrator's to declare as the destination's `consumer`.
- **NAS trial J2 (2026-12-12, [results](nas-trial-j2.md#results-so-far-2026-12-12)).** In the reference installation, Paperless polls its consume folder every 30 s; it does not use inotify. It left `.pointsman-*.part` files untouched over six polling cycles, ignores subfolders (`PAPERLESS_CONSUMER_RECURSIVE=false`), took a copy renamed into its consume folder within 15 to 30 s, and deletes a duplicate without importing it, so it is a destination whose consumer takes files. Rename without replace, run through the SMB mount of the destinations' share, published to a free name and refused an existing one with `EEXIST` (error 17). The same call from a container on the NAS, through a bind mount, was not run: ext4 and Btrfs both support it and Docker's default seccomp profile allows it, so the risk is low, and the first S3 routing on the NAS shows it (a failure is reported as `publish_unsupported`, nothing published). Two facts bind the design: a rename between two separate bind mounts fails with `EXDEV` even on one disk, so a staging folder and its destination must sit under the same mount (AD-24, AD-27); and the Synology recycle bin of the destinations' share catches deletions made over SMB or File Station only, not deletions made by a container, so a file Pointsman deletes is gone (documented, AD-27).

## Story seam contracts

John's slice map has six stories: S1 configured in the browser, S2 waits in its queue, S3 one choice copies, S4 travels as TOML, S5 a document seen twice waits for a person, S6 comes back from last night's snapshot. **Build order (decided 2026-12-12, E02-OQ-27, E02-OQ-28): S4, S2, S5, S6, S3, S1.** S4 builds the **configuration core** with TOML import and export, so the first routings run on an imported configuration; S6 ships before S3, so a snapshot exists before the first real routing; S1 adds the browser forms last, on the same core.

| Story | Gives the next stories | Contract |
| --- | --- | --- |
| Configuration core (built by S4) | `config` types, `validate`, canonical TOML writer, `store::activate_revision`, reload on use, migration 0001, `Actor` and `PersonActor`, journal writer, `auth::may` stub | contract.yaml `configuration`, `validation`; AD-21, AD-22, AD-25, AD-28, AD-31 |
| 1. S4 — Travels as TOML | The configuration core above; the `/config` page with the active revision line, export, two-step import with path warnings, CLI `pointsman config import -` | AD-22, AD-23, AD-24; `web` (story S4) |
| 2. S2 — Waits in its queue with a preview | `intake` with `scan_once`, completeness check, read-back, free-space pause, not-taken counts; migration 0002; claims; queue view, overview, file serving | AD-26, AD-30, AD-32; `web` (story S2) |
| 3. S5 — Seen twice, waits for a person | Held on duplicate fingerprint, reappearing files, confirmation on routing, earlier document link | AD-40; `web` (route `confirm_hold`) |
| 4. S6 — Back from last night's snapshot | `jobs` snapshot, `snapshot` folder layout, restore hold at start, `docs/backup-and-restore.md` | AD-42; contract.yaml `snapshot` |
| 5. S3 — One choice copies, verified | Executor in two phases, destination check, staging on the destination's mount, publish by rename without replace, copies table, partial delivery, re-route of missing copies, confirmed removal, recovery probe, liveness, `/health`, history; migration 0003 | AD-27, AD-29, AD-41; spine AD-34, AD-35; `web` (story S3) |
| 6. S1 — Configured in the browser | Configurator sections, object forms, settings form, entry move, stale check on forms, first-run checklist | AD-23, AD-24; `web` (story S1) |

Dependencies: S2 needs S4's core; S5 and S6 need only S2's tables; S3 needs S2 and finds the snapshot of S6 in place; S1 needs only S4's core and reuses its path-warning check. S5's confirmation path through `POST /documents/{id}/route` lands with S3 (before S3, a held document waits and can be skipped). Until S1, the configuration is set by import only; the first-run state of AD-30 shows the import on `/config`, and S1 adds the checklist and forms that the epic's "without a TOML file" check needs.

**Shared interfaces fixed here** (names are binding; signatures are the build's):

- `config::parse_toml(text) -> Result<Config, Vec<Finding>>` and `config::from_form(object kind, form pairs, active Config) -> Result<Config, Vec<Finding>>` both end in the one `config::validate(&RawConfig) -> Vec<Finding>` (AD-22).
- `config::to_canonical_toml(&Config) -> String` is the only writer of configuration text (AD-21).
- `store::activate_revision(text-or-config, source, base_number, ConfigActor) -> Result<Activation, Vec<Finding>>`, where `Activation` is `Added { number }` or `Unchanged { number }` (AD-23).
- The only functions that change a document's, a routing's or a copy's state, each writing its journal event in the same transaction (spine AD-10, AD-31): `store::take_document`, `store::confirm_hold` (`PersonActor`), `store::begin_routing` (`PersonActor`), `store::stage_step`, `store::begin_publish` (write-ahead final name), `store::finish_publish`, `store::end_routing`, `store::remove_copy` (`PersonActor`, or the executor where `allow_delete`), `store::set_copy_state`, `store::recover_at_start`, `store::hold_after_restore`.
- `routing::submit(document_id, entry_id, decisions, PersonActor) -> oneshot outcome`, where `decisions` carries `confirm_hold` and a remove-or-leave choice per present copy the route leaves out. The executor reads the configuration from the routing's recorded revision, never from the live snapshot after `begin_routing`.
- `auth::may(actor, action, scope) -> bool`; every handler that shows or changes a document calls it with the document's queue (spine AD-37). It returns `true` until E06.
- `intake::status() -> Vec<InputStatus>`: per input, availability, pause reason, and counts of files present but not taken, by reason.
- `routing::health() -> ExecutorHealth`: idle, running or stalled, heartbeat age, oldest running routing age (AD-41).
- A `Finding` is `{ severity, code, path, line?, args }`, codes and English messages in [contract.yaml](contract.yaml) `validation`.

**Web routes:** the full table is [contract.yaml](contract.yaml) `web.routes`. It follows Sally's [information architecture](../ux-epic-first-switch/EXPERIENCE.md#information-architecture) (overview at `/`, queue view at `/queues/{id}`, configurator at `/config`, object forms as fragments, preview at `/documents/{id}/file`) and the spine's URL convention. New in 1.2.0: `POST /documents/{id}/copies/{copy_id}/remove`, `GET|POST /config/settings`, the `/health` body, and the `confirm_hold` and `copy.<id>` fields of the route form.

**Example configuration:** [pointsman.example.toml](pointsman.example.toml) becomes `examples/pointsman.toml` with the configuration core, placeholders only (INV-12); its staging folder now sits beside its destination. `docs/configuration.md` is written from `contract.yaml` by S4 with the configuration core and extended by S1 (spine AD-6). `docs/destination-contract.md` is written in S3 from spine AD-34 (E02-REQ-86). `docs/backup-and-restore.md` is written in S6 (E02-REQ-102).

## Data schema and migrations

Full DDL: [migration-0001.sql](migration-0001.sql), split into three files so each story owns one.

| File | Story | Tables | Indexes |
| --- | --- | --- | --- |
| `0001_config_and_journal.sql` | S4 (configuration core) | `config_revisions`, `journal_events`, `meta` | revision `number` unique; journal by `at`, `(kind, at)`, `document_id`, `routing_id` |
| `0002_documents_and_claims.sql` | S2 (S5 and S6 use it) | `documents` (with `held_reason`, `duplicate_of`), `claims`, `triage_time_counts` | `(queue_id, state, taken_at)` for oldest first and oldest age; `(input_id, state)` for the state check; `fingerprint` for the duplicate guard; `source_path` pending and deleted, for crash recovery and reappearing files; claims by `expires_at` |
| `0003_routings_steps_copies.sql` | S3 | `routings`, `steps`, `copies` | routings by `(document_id, started_at)`, by `started_at`; at most one `running` routing per document; steps in `publishing` or `uncertain` for the probe; at most one `present` copy per document and destination; copies by `(document_id, state)` and `(destination_id, state)` |

```mermaid
erDiagram
    CONFIG_REVISIONS ||--o{ DOCUMENTS : "active at intake"
    CONFIG_REVISIONS ||--o{ ROUTINGS : "ran"
    DOCUMENTS ||--o{ ROUTINGS : "is routed by"
    DOCUMENTS ||--o| CLAIMS : "may be claimed"
    DOCUMENTS |o--o| DOCUMENTS : "duplicate_of"
    ROUTINGS ||--|{ STEPS : "plans and runs"
    STEPS ||--o| COPIES : "publishes or finds"
    DOCUMENTS ||--o{ COPIES : "has downstream"
    JOURNAL_EVENTS }o..o| DOCUMENTS : "concerns (no FK)"
    JOURNAL_EVENTS }o..o| ROUTINGS : "concerns (no FK)"
```

`triage_time_counts` and `meta` stand alone. Migration rules: the runner reads `PRAGMA user_version`, applies each embedded file above it in its own transaction, and sets `user_version` to the file number. The database starts empty; E02 has no data to convert. Rollback safety: before the first release a migration may change; after a release, a fix is a new file (spine AD-8). Retention keys: none in E02; documents, copies and routed originals stay until E03 adds the purge. Isolation key: none, one install per database; per-queue rights filter reads, not rows (spine AD-37).

## Component and state flows

**Intake (AD-26), one input, one scan:**

```mermaid
flowchart TD
    L[List top level of input] --> F{Regular file, UTF-8 name, not ignored, size above 0?}
    F -->|no| N[Count as not taken, by reason] --> L
    F -->|yes| S{Size and mtime unchanged for quiet_period, seen in 2 or more scans?}
    S -->|no| W[Remember observation; count as waiting] --> L
    S -->|yes| P{PDF or JPEG by first bytes: ends as a complete file?}
    P -->|no| I[Leave in input; count as possibly incomplete] --> L
    P -->|yes or other type| R{Row with same path, size, mtime: source pending, or deleted within reappear_days?}
    R -->|yes, fingerprint equal| D2[Delete source; set source_deleted_at or journal source_reappeared] --> L
    R -->|no| Q{Free space above min_free_mb plus size?}
    Q -->|no| PZ[Pause intake: low space] --> L
    Q -->|yes| C[Copy to data/tmp, hashing; fsync; drop cache; read back and compare]
    C --> X{Read-back equal and source size and mtime unchanged?}
    X -->|no| Z[Delete tmp copy; restart quiet period] --> L
    X -->|yes| M[Rename into data/documents; fsync dir]
    M --> T[take_document: queued, or held duplicate; document.taken; one transaction]
    T --> D[Delete source; set source_deleted_at]
    D -->|delete fails| K[document.source_kept; input shows error]
```

**Routing (AD-27), two phases:**

```mermaid
sequenceDiagram
    participant W as web handler
    participant E as routing executor
    participant S as store
    participant FS as destination folders
    W->>E: submit(document, entry, decisions, person)
    E->>S: begin_routing: confirm hold if asked; apply copy decisions; queued→routing; steps planned (skip destinations with a delivered copy); routing.started
    E->>FS: check each destination: folder, marker (here or in parent), writable, staging on the same mount
    alt a check fails
        E->>S: end_routing refused: routing→queued, routing.refused
    else checks pass
        loop stage: each copy step in route order, under copy_timeout
            E->>FS: create_new .pointsman-<step>.part in staging or destination; write; set mode and group; fsync
            E->>FS: drop cache; reopen; SHA-256 = fingerprint?
            E->>S: stage_step: staged (commit)
        end
        loop publish: takes first, then keeps and unknown, each in route order
            E->>S: begin_publish: final_name recorded, step publishing (commit, write-ahead)
            E->>FS: renameat2 NOREPLACE .part to final name; fsync folder
            E->>S: finish_publish: step published, copy present (commit)
        end
        E->>S: end_routing done: routing→routed, routing.done
    end
    Note over E,FS: stage failure: remove .part files; nothing published; routing failed
    Note over E,FS: publish failure: remove published copies only where allow_delete and still matching; others stay present; document partially delivered
    E-->>W: outcome
```

**Document states in E02** follow spine AD-10: `queued`, `held` (reasons `duplicate`, `restored`), `routing`, `routed`; `expired` arrives with E03. Partially delivered is derived: waiting (`queued` or `held`) with a delivered copy, one in any state but `removed`. Routing states: `running`, `done`, `failed`, `refused`, `incomplete` (`undone` with E03).

**Step states (E02):**

```mermaid
stateDiagram-v2
    [*] --> planned: begin_routing
    [*] --> skipped: destination already has a delivered copy
    planned --> staged: .part written and verified
    planned --> failed: write, verify or deadline error
    staged --> publishing: final name recorded (write-ahead)
    staged --> [*]: routing failed before publish; .part removed
    publishing --> published: renamed; copy present
    publishing --> already_present: same file found under the name
    publishing --> publishing: name taken with other content, next suffix recorded
    publishing --> failed: name_taken, name_exhausted, publish_unsupported, io error
    publishing --> uncertain: publish passed its deadline
    uncertain --> published: probe finds the copy, or finds it gone
    uncertain --> not_published: probe finds the .part
```

**Copy states** (spine AD-35): `present` → `removed` (Pointsman deleted it, fingerprint matched), `gone` (path empty when looked at), `changed` (other content; never deleted), `left` (a person left it downstream while choosing another entry).

**Configuration save (AD-23):** object or settings form → `config::from_form` builds the whole configuration from the active one plus the change → `validate` → `activate_revision` (stale check, state check, unchanged check, insert, `revision.activated`, one transaction) → snapshot swap → response. Findings re-render the form with the person's input; warnings (`path.missing_now`, `staging.other_mount`, `staging.inside_destination`, `allow_delete.not_takes`) show under their field. The import check of S4 shows the same warnings in its summary.

**Restart (AD-29):** `store::recover_at_start` runs before the HTTP listener, the intake task and the jobs start. For each `running` routing: remove `.part` files of steps not published; probe steps in `publishing` or `uncertain`; mark the routing `incomplete`; return the document to `queued`; write `routing.incomplete` with actor `system:startup`. Then, IF the `meta` table holds `restored_mark`, `store::hold_after_restore` runs (AD-42).

**Snapshot (AD-42):** nightly in `jobs` → free-space check → delete `snapshot.new/` if present → `VACUUM INTO snapshot.new/pointsman.db` → hard-link non-expired document files the snapshot references → write `restored_mark` into the copy → fsync → rotate `snapshot` to `snapshot.previous`, `snapshot.new` to `snapshot` → `snapshot.written`.

## Invariants and decisions

### AD-21 — Configuration schema 1, one canonical TOML text

- **Binds:** configuration core, S1, S4; E03–E06 when they add keys
- **Prevents:** the configurator and the import writing different text for one configuration; a round trip that does not compare equal; defaults changing behaviour silently between versions.
- **Rule:** schema 1 holds `[store]`, `[snapshot]`, `[[destination]]`, `[[queue]]`, `[[input]]` and `[[entry]]` with the keys, defaults and ranges in [contract.yaml](contract.yaml) `configuration`. New in 1.2.0: destination `consumer` (E02-REQ-77; default `unknown`, E02-REQ-123), `allow_delete` (E02-REQ-78), `on_name_taken` (E02-REQ-83), `marker_in_parent` (E02-REQ-85), `copy_timeout` (E02-REQ-109), and the advanced settings `watches_subfolders`, `file_mode`, `file_group` (spine AD-34; kept by the decision of 2026-12-12 on E02-OQ-29; E02-REQ-132); input `check_complete`, `reappear_days`; `[store] min_free_mb`; `[snapshot] enabled`, `at`.
- **Rule:** `config::to_canonical_toml` is the only function that writes configuration text. It writes every defaulted key with its effective value, in the fixed order of `contract.yaml`, with no comment.
- **Rule:** `store` stores the canonical text, never the submitted text. Comments in an imported file are not kept.
- **Rule:** a route is an ordered array of actions, `{ copy = "<destination id>" }` or `{ release = true }`. The route has at least one copy, each destination once, and one `release` as its last action. The route order is the stage order; the publish order follows the consumers (AD-27).
- **Rule:** the keys listed under `reserved_keys` stay unknown in schema 1 until their epic adds them.
- **Why:** an explicit `release` keeps trash (E03, release only) and later actions expressible without a schema change.

### AD-22 — One validator, findings located by path and line

- **Binds:** configuration core, S1, S4, the CLI import, E05 dry run
- **Prevents:** the configurator and the import accepting different files (spine AD-20); an error list that stops at the first error; messages that only English speakers get.
- **Rule:** form saves, file imports and the CLI import all call `config::validate` on a `RawConfig`. No other code rejects a configuration value.
- **Rule:** `validate` returns every finding. A finding carries a severity, a code, a 0-based configuration path and, for submitted text, a 1-based line.
- **Rule:** the parser keeps spans (`toml::Spanned` or the span-aware document API) so that a finding on an imported key has the line of that key.
- **Rule:** each code maps to the Fluent key `config-<code>` with `.` and `_` written as `-`. The English text in `contract.yaml` is normative. The story writes the French text in the same change (spine AD-4).
- **Rule:** errors block the save. Warnings never block it; the configurator shows them under the field: `path.missing_now`, `staging.other_mount`, `staging.inside_destination` (WF-C4, E02-REQ-82), `allow_delete.not_takes` (spine AD-34, E02-REQ-124).
- **Rule (E02-OQ-29, decided 2026-12-12; E02-REQ-133):** a staging folder inside its destination is an error (`staging.inside_watched_destination`) WHERE the destination sets `watches_subfolders = true`. Without the setting, the warning of E02-REQ-82 is the whole rule.
- **Rule:** the empty configuration (`schema = 1` alone) is valid, so the first-run checklist can save one object at a time; its canonical text includes `[store]` and `[snapshot]` with their defaults.

### AD-23 — The configurator saves whole revisions from object forms

- **Binds:** S1, S4, E05, E06
- **Prevents:** a server-side draft that two tabs edit at once; a save that overwrites a newer revision unseen; empty revisions that clutter E05's history.
- **Rule:** each object form, and the settings form for `[store]` and `[snapshot]`, posts its fields and `base_revision`, the revision number the form was rendered from.
- **Rule:** the handler builds a whole configuration from the active revision plus the one change, then calls `activate_revision`.
- **Rule:** IF `base_revision` differs from the active revision number, THEN `activate_revision` refuses with `revision.stale` (E02-REQ-60).
- **Rule:** IF the canonical text equals the active revision's text, THEN `activate_revision` adds nothing and returns `Unchanged` (E02-REQ-73).
- **Rule:** the configurator shows an existing object's `id` as read-only text (E02-REQ-118). Entries show in configuration order and move up or down through `POST /config/entry/{id}/move` (E02-REQ-116, 117); text limits are `contract.yaml` `text_rule` and `id_rule` (E02-REQ-119). An import may still remove or rename an id; the state check (spine AD-5) protects documents in `queued`, `held` or `routing`, and destinations holding a `present` copy of a document not yet routed (E02-REQ-122).
- **Rule:** import runs in two requests. The check request validates and returns the findings or a summary with the canonical text in a hidden field. The confirm request validates that text again and activates it.
- **Rule:** the CLI import reads stdin, uses actor `system:cli`, skips the stale check, and runs the state check.
- **Why:** Sally's per-object forms and John's stale-save refusal both hold, and the database keeps no half-edited configuration. Trimming per-object revisions (WF-D4) was weighed and not adopted: one save per object is the simplest form that keeps the stale check, and identical saves add nothing.

### AD-24 — Path rules, and "loop" means a copy that comes back

- **Binds:** S1, S3, E04
- **Prevents:** a destination inside an input that feeds every copy back as a new document; an input inside the internal store; two builders reading "loop" differently.
- **Rule:** every path is absolute and normalized, outside the data directory (`POINTSMAN_DATA`, default `/data`), compared component by component.
- **Rule:** IF a destination path or a staging path equals or lies inside an input path, THEN `validate` reports `path.loop`. An input inside a destination also reports `path.loop` (E02-REQ-05).
- **Rule:** IF two inputs have equal or nested paths, THEN `validate` reports `path.input_overlap`.
- **Rule:** IF two destinations, or two inputs, have the same path, THEN `validate` reports `path.duplicate`.
- **Rule:** a staging path equal to or inside its own destination path gives `staging.inside_destination` (warning, E02-REQ-82), or the error of AD-22 WHERE `watches_subfolders`.
- **Rule:** a marker is a relative path without `.` or `..` components; `marker_in_parent = true` resolves it against the destination's parent folder (WF-C6, E02-REQ-85).
- **Rule:** `validate` does not touch the file system. One separate check, built by S4 with the configuration core, adds the `path.missing_now` and `staging.other_mount` warnings; S4's import check and S1's save handler both call it.
- **Rule (NAS trial J2):** a staging folder and its destination must sit under the same mount, because a rename between two bind mounts fails with `EXDEV` even on one file system, and two bind mounts of one file system report the same `st_dev`. The check therefore resolves each existing path's mount from `/proc/self/mountinfo` (the entry whose mount point is the longest component-wise prefix of the canonical path) and compares the mount ids; different mounts give `staging.other_mount`. It reads no `statx` mount id, which kernels before 5.8 lack.
- **Rule:** the queue loop (an entry that opens a queue leading back) is E04's check, added with `entry.opens`.

### AD-25 — Database conventions for E02

- **Binds:** configuration core, S2–S6, E03, E06
- **Prevents:** two stories editing one migration file; events in one transaction sorting out of order; a CHECK constraint forcing a table rebuild when E03 adds a step state.
- **Rule:** E02 ships three migration files, applied by a runner on `PRAGMA user_version` (no added crate): 0001 by S4 (configuration core), 0002 by S2, 0003 by S3.
- **Rule:** `store` creates every UUIDv7 through one generator that returns strictly increasing values. Journal order is id order.
- **Rule:** CHECK constraints cover only the sets the spine closes: document states (AD-10), routing states (AD-11), actor kinds (AD-14), copy states (AD-35). Step states, hold reasons, revision sources and journal kinds are Rust enums without CHECK.
- **Rule:** the active revision is the revision with the highest `number`. No pointer column exists. E05 reactivation adds a new revision (spine AD-5), so the rule holds.
- **Rule:** times are UTC RFC 3339 text with milliseconds and `Z`. Source modification times are integer nanoseconds.
- **Rule:** every connection sets WAL, `foreign_keys = ON`, `busy_timeout = 5000` and `synchronous = FULL`.

### AD-26 — Intake contract

- **Binds:** S2, S5; E03 (fingerprint index), E09 (another input kind)
- **Prevents:** a half-written file taken (INV-7); a source deleted before its copy is safe on disk; a second document after a crash or after a sync client brings a file back; files left in an input unseen; `/data` filled during a campaign.
- **Rule:** one `intake` task keeps a per-input timer of `scan_interval`. Each tick calls `intake::scan_once(input, now)`, which the tests call directly with a fake clock.
- **Rule:** `scan_once` lists the top level only (E02-REQ-25). It skips directories, symlinks, names starting with `.` or `~$`, names matching the input's `ignore` globs, names that are not valid UTF-8 (E02-REQ-76) and files of zero bytes (E02-REQ-115). Each skipped file is counted by reason (E02-REQ-105).
- **Rule:** an observation map in memory holds path, size, mtime, first scan and last change. A restart empties the map, so the quiet period starts again.
- **Rule:** `scan_once` takes a file only when its size and mtime are unchanged across at least two scans and for at least `quiet_period` seconds.
- **Rule (WF-I5, E02-REQ-99):** WHERE `check_complete` is true, a file starting with `%PDF-` must end with `%%EOF` followed only by white space or NUL bytes within its last 1024 bytes, and a file starting with `FF D8 FF` must end with `FF D9`. IF not, THEN intake leaves it in the input, counts it as possibly incomplete, and checks it again at each scan. No "take it anyway" action exists; the file is fixed at its source (E02-OQ-25, decided 2026-12-12). Defaults: `min_free_mb` 1024 (E02-REQ-127), `reappear_days` 7 (E02-REQ-129).
- **Rule (WF-I8, E02-REQ-107):** before each copy, intake reads the free space of the data volume (`statvfs`). IF it is below `min_free_mb` plus the file size, THEN intake takes nothing more, writes `intake.paused` on the transition, and shows intake as paused; it resumes, with `intake.resumed`, once space is back.
- **Rule (RM-M1, E02-REQ-104):** intake copies the source to `<data>/tmp/<uuid>`, hashing the bytes it writes, fsyncs the file, drops its cached pages (`posix_fadvise(DONTNEED)`), reads it back and compares the hash. IF the read-back differs, or the source size or mtime then differs from the observation, THEN intake deletes the copy and resets the observation.
- **Rule:** intake renames the copy to `<data>/documents/<uuid>` and fsyncs `<data>/documents` before it commits the row.
- **Rule:** `store::take_document` inserts the document in the input's queue and writes `document.taken`, in one transaction. It sets `held` with reason `duplicate` and `duplicate_of` the earlier document when the fingerprint matches (AD-40); otherwise `queued`.
- **Rule:** intake deletes the source after the commit, then sets `source_deleted_at`. IF the deletion fails, THEN intake writes `document.source_kept` once and the overview shows the input in error.
- **Rule:** IF a source matches a row by path, size and mtime with `source_deleted_at` empty, THEN intake hashes the source. IF the fingerprint is equal, THEN intake deletes the source and creates no document (crash after commit).
- **Rule (WF-I7, E02-REQ-98):** IF a source matches a row by path, size and mtime whose `source_deleted_at` lies within the input's `reappear_days`, THEN intake hashes the source. IF the fingerprint is equal, THEN intake deletes it again, writes `document.source_reappeared`, and creates no document. A file outside the window, or with another fingerprint, is taken and meets the duplicate guard.
- **Rule:** IF listing an input fails, THEN intake marks the input unavailable in memory, writes `input.unavailable` on the transition, and continues with the other inputs.
- **Rule:** at start, intake deletes every file in `<data>/tmp/`.
- **Rule:** `intake::status()` gives per input: `ok`, `unavailable` with its reason, or `source_kept` with the document count; the pause reason; and the counts of files present but not taken, by reason (`waiting`, `possibly_incomplete`, `empty`, `subfolder`, `ignored`, `unreadable_name`, `low_space`). `web` shows counts only, never names (E02-REQ-105, spine AD-39).
- **Rule (RM-I8, E02-REQ-112):** intake logs ids and reasons, never a file name or a path below `/nas`. Log size is capped in the Compose file (E02-REQ-113, spine AD-17; a change to E01's `compose.yaml`, carried by S2).
- **Rule (E02-REQ-108):** `docs/configuration.md` advises a separate input and queue for each archive campaign, and a longer quiet period for inputs fed by a sync client.
- **Limit (WF-M3):** `posix_fadvise(DONTNEED)` is advice; on a local file system it drops clean pages after the fsync, so the read-back reads from disk in practice, but the kernel does not guarantee it. The documentation states this limit.

### AD-27 — Routing executor contract

- **Binds:** S3; E03 (undo, fingerprint index, incidents), E04 (option-list copy)
- **Prevents:** a consumer importing a partial file; a copy overwriting another file; a routing reported done with an unverified copy (INV-2); a half route left untracked (INV-1 restated); a copy published but unrecorded (WF-B2); a hung share freezing routing unseen (WF-I4).
- **Rule:** `store::begin_routing` checks, in one transaction, that the document is `queued`, or `held` with `confirm_hold` set (AD-40), and that no other actor holds a live claim on it. It checks the copy decisions (remove or leave) for the delivered copies the route leaves out, refusing with `copy_undecided` when one is missing (spine AD-35, E02-OQ-23a, E02-REQ-126); removals run after the destination check, and `left` is written when the routing is done, so that a refused routing changes no copy. It then writes the routing as `running`, its steps as `planned` or `skipped` (the destination already has a delivered copy, whatever entry was chosen: "same entry" is read per destination, E02-OQ-23c, E02-REQ-90 as amended), the document as `routing`, and `routing.started`.
- **Rule:** IF the document is neither `queued` nor confirmable, THEN `begin_routing` returns `NotQueued` and the page shows the current state (E02-REQ-41). A repeated or double-tapped POST joins the routing that waits or runs; one that comes after its end names, in its form, an older last routing, and starts nothing (E02-REQ-41).
- **Rule:** a refused, failed or incomplete routing records its first reason code in `routings.reason` and the destination concerned in `routings.reason_destination_id`. Codes and Fluent keys: [contract.yaml](contract.yaml) `routing_outcomes`.
- **Rule:** before the first copy, the executor checks each destination of the route: the path is a directory, the marker exists (in the folder, or in its parent with `marker_in_parent`), the process may write the folder (`rustix::fs::access` with `W_OK`), and the staging folder, when set, is a writable directory under the same mount as the destination, compared as in AD-24; otherwise `staging_unusable`. The check creates no file (WF-C7).
- **Rule:** IF any destination check fails, THEN the executor ends the routing as `refused` with one reason per failed destination, creates no file, and returns the document to `queued` (INV-5).
- **Rule (stage):** for each copy step in route order, the executor creates `.pointsman-<step id>.part` with `create_new` in the staging folder (E02-REQ-74), or in the destination; writes the bytes; applies `file_mode` and `file_group` when set (WF-C3; kept 2026-12-12; E02-REQ-134); fsyncs; drops cached pages; reopens; compares the SHA-256 with the fingerprint; and commits the step `staged`.
- **Rule (skip, decided by the administrator 2026-12-13):** for a `skipped` step, the executor checks whether the copy is still at its path with the fingerprint; IF not, it sets the copy `gone` or `changed` and journals it. The step stays skipped: a delivered copy counts as delivered in every state but `removed`, whatever the consumer, and Pointsman never delivers twice by itself. The result says which copies were delivered earlier, never that they are in place. To deliver one again, a person takes the file from the document's page. This replaces the earlier rule, which turned the step back into a planned copy (E02-REQ-90).
- **Rule (publish order, E02-OQ-23b decided 2026-12-12; E02-REQ-125):** when every copy step is staged, the executor publishes in `publish_rank` order: destinations with `consumer = takes` first, then `keeps` and `unknown`, each group in route order (spine AD-11).
- **Rule (write-ahead, WF-B2):** before each publish, `store::begin_publish` commits the candidate final name and the step `publishing`. The executor then calls `renameat2(staging/.part, destination/final, RENAME_NOREPLACE)`, the only publish method. It fsyncs the destination folder, and `store::finish_publish` commits the step `published` and the `present` copy, in one transaction (WF-I1).
- **Rule (publish method, decided 2026-12-12):** Pointsman never publishes by hard link; the administrator does not use hard links at the destinations, and they are impossible through SMB mounts. IF `renameat2` fails with `EINVAL`, `ENOSYS`, `EPERM` or `EXDEV` (the call is unsupported, blocked, or crosses mounts), THEN the step fails with `publish_unsupported`, its `.part` is removed, and the publish-failure rule below applies. `EEXIST` is the name-taken path below, never a failure of the method.
- **Rule:** IF the final name exists with the same SHA-256, THEN the step is `already_present`, the `.part` is removed, and the copy is tracked with `already_present = 1`; it is never deleted by Pointsman (WF-I2, E02-REQ-91). IF the final name exists with other content, THEN with `on_name_taken = suffix` the executor records the next candidate (` (2)` to ` (99)`) and retries, failing with `name_exhausted` after ` (99)`; with `refuse` the step fails with `name_taken` (E02-REQ-84).
- **Rule (deadline, WF-I4, E02-REQ-109; default 300 s, E02-REQ-128):** each file operation of a step runs in `spawn_blocking` under `tokio::time::timeout(copy_timeout)`. IF the deadline passes during stage, THEN the step fails with `timeout`. IF it passes during publish, THEN the step becomes `uncertain`, the routing fails, and the next routing of that document, or the next start, probes the step (AD-29). A blocked thread is abandoned, never awaited again; `/health` counts abandoned operations.
- **Rule (stage failure):** IF a step fails during stage, THEN the executor removes every `.part` file of the routing, publishes nothing, ends the routing `failed` (`phase: stage`) and returns the document to `queued`.
- **Rule (publish failure, INV-1 restated, E02-REQ-51, 52, 79, 88):** IF a step fails during publish, THEN the executor removes the `.part` files not yet published; for each copy published by this routing, it deletes the copy only WHERE the destination has `allow_delete = true`, the copy is not `already_present`, and the file still has the fingerprint (copy `removed`); every other copy stays `present`, `gone` or `changed`. It ends the routing `failed` (`phase: publish`) and returns the document to `queued`, partially delivered when a copy was delivered and not removed. `routing.failed` lists removed and kept copies with their reason (`not_allowed`, `missing`, `changed`, `io_error`).
- **Rule:** the executor commits each step result before it starts the next operation.
- **Rule:** WHEN every copy step is `published`, `already_present` or `skipped`, the executor runs the `release` step: `store::end_routing` sets the routing `done` and the document `routed`, and writes `routing.done` (E02-REQ-53, 66). The overview and history word it "delivered and verified" (E02-REQ-87).
- **Rule:** the executor keeps the original at `<data>/documents/<id>` after release; E03 adds the retention purge.
- **Rule:** `store::end_routing` is the one place where E03 adds the fingerprint index update and the incidents for `failed`, `refused` and copies left, in the same transaction.
- **Rule:** the executor logs ids and codes only (E02-REQ-112).
- **Rule (deletion is final, NAS trial J2):** a file Pointsman deletes from a destination or an input does not reach the Synology recycle bin, which catches deletions over SMB or File Station only. `docs/destination-contract.md` and `docs/configuration.md` state it beside `allow_delete` and the confirmed removal.
- **Why:** staging every copy before publishing any turns almost every failure into "nothing published". The rename publish appears to a watching consumer as a file moved in and to a polling one as a complete file, and it fails instead of overwriting. J2 showed the call works through SMB and that Paperless takes a renamed copy; destinations are local folders of the NAS, bind-mounted, where ext4 and Btrfs support it.

### AD-28 — Live configuration snapshot

- **Binds:** configuration core, S1–S6, E05
- **Prevents:** a revision added by the CLI that the running process never sees; intake or routing running on an invalid configuration.
- **Rule:** the live snapshot is an `ArcSwap` holding the active revision's number and id, and either a valid `Config` or its findings.
- **Rule:** WHEN `activate_revision` commits in the server process, the server swaps the snapshot before it answers the request.
- **Rule (RM-M4, WF-D4 trim adopted):** before each intake scan, page render and routing start, the server reads `MAX(number)` from `config_revisions` (an indexed lookup) and reloads the snapshot when it differs. No watcher task runs.
- **Rule:** WHILE the snapshot holds findings or no revision, intake takes no file (`intake.paused`, `config_invalid`) and `routing::submit` refuses with `config_invalid`. Every page shows Sally's invalid-configuration notice.
- **Rule:** the executor reads the route and destinations from the routing's recorded revision. A new revision never changes a running routing (spine AD-5).

### AD-29 — Restart in E02: report incomplete, probe, never resume

- **Binds:** S3; E03 (incident), E10 (email)
- **Prevents:** a document stuck in `routing` after a crash; a half route resumed silently (INV-9); a copy published just before a crash and left unrecorded (WF-B2, E02-REQ-92).
- **Rule:** `store::recover_at_start` runs before the listener, the intake task and the jobs start.
- **Rule:** for each `running` routing, recovery removes the `.pointsman-<step id>.part` files of steps in `planned` or `staged`, in the staging and destination folders recorded on each step.
- **Rule (probe):** for each step in `publishing` or `uncertain`, recovery looks at the recorded `.part` and final name. `.part` present → `not_published`, `.part` removed. `.part` absent and final name present with the fingerprint → `published`, copy `present`. `.part` absent and final name absent → `published`, copy `gone` (taken or moved after the publish). Final name present with other content and `.part` absent → `published`, copy `changed` [ASSUMPTION: only the consumer or a person can have replaced it; the case is reported, never deleted].
- **Rule:** recovery marks the routing `incomplete`, returns the document to `queued` (partially delivered when a copy was delivered, also when it is gone), and writes `routing.incomplete` with actor `system:startup` listing the copies, in one transaction per routing.
- **Rule:** recovery leaves published copies in place and tracks them (spine AD-12, AD-35).
- **Rule (2026-12-13):** a probe concludes only where the destination folder exists and its marker is there: a share that is not mounted proves nothing. Otherwise, or past its deadline (10 s per destination at the start), the step stays `uncertain` and Pointsman starts all the same.
- **Rule:** the same probe runs on an `uncertain` step before the next routing of that document plans anything, and is journaled as `routing.settled`. WHILE it cannot tell, the routing is refused with `uncertain` and nothing is written (2026-12-13).
- **Rule (2026-12-13):** the probe takes the `.part` file away (it renames it to `.pointsman-<step id>.void.part`, then deletes it) instead of looking at it, so that a publish still blocked in an abandoned thread can no longer succeed. The deletion of a copy works the same way: the step is written `removing` with the folder of the temporary file, the file is renamed to `.pointsman-<step id>.removed.part` there, checked, then deleted, or put back when it changed. That folder is the staging folder when the destination has one and the copy is in the destination's current folder, else the folder of the copy (E02-REQ-74). WHILE the recorded folder is not available, the probe cannot tell; a rename that is refused leaves the copy in place.
- **Rule (2026-12-13):** no file that proves that a publish did not happen (`.part`, `.void.part`) is deleted before the step is committed as `failed` or `not_published`; a second demand to remove a copy first settles the one that was cut short.
- **Rule:** the incident that spine AD-12 opens arrives with E03, through the same `end_routing` hook as AD-27.

### AD-30 — Web contract for E02

- **Binds:** S1–S6; E03 (history, undo), E05, E06 (login, roles)
- **Prevents:** a page on another site posting a configuration through the user's browser; a stored HTML or SVG file running script from Pointsman's origin; two stories naming the same screen differently; a document shown to someone who may not see its queue (from E06).
- **Rule:** the routes are those of [contract.yaml](contract.yaml) `web.routes`. A handler that changes state takes the `Actor` extractor (spine AD-14); a person-only action takes `PersonActor` (spine AD-38).
- **Rule:** every handler that lists, shows, counts or changes a document calls `auth::may` for the document's queue (spine AD-37); lists and counts filter by it.
- **Rule:** IF a POST carries `Sec-Fetch-Site: cross-site`, or an `Origin` whose host differs from `Host`, THEN the server answers 403 and changes nothing (E02-REQ-75).
- **Rule:** WHILE no revision exists, every GET outside `/config*`, `/health` and `/assets/*` answers 303 to `/config`. From S4, `/config` then offers the import; from S1, also the first-run checklist.
- **Rule:** `/documents/{id}/file` serves inline only the preview allowlist in `contract.yaml`, chosen by the lowercased extension. Every other type is served as an attachment with `application/octet-stream`. The queue view labels the link "Open in new tab" for allowlisted types and "Download" for the others (E02-REQ-69).
- **Rule:** every response carries `X-Content-Type-Options: nosniff` and the CSP `default-src 'self'; frame-ancestors 'self'`.
- **Rule:** `POST /documents/{id}/route` waits up to 30 s for the outcome. After 30 s it returns a pending fragment that polls `/routings/{id}`.
- **Rule (E02-OQ-23a, decided 2026-12-12):** the route form carries `entry`, `confirm_hold` when the person confirmed a held document, and `copy.<copy_id> = remove|leave` for each present copy the chosen route leaves out. The page shows one choice per such copy with `leave` preselected and asks one confirmation for the whole set (E02-REQ-126).
- **Rule:** `POST /documents/{id}/copies/{copy_id}/remove` with `confirm=yes` removes one present copy for a person (spine AD-35, E02-REQ-80): only if it still has the fingerprint and is not `already_present`; otherwise it records `gone` or `changed`. It returns the updated condition panel.
- **Rule:** the entry buttons sit in one form with `hx-post`, `hx-sync="this:drop"`, `hx-indicator` pointing at the pending banner, and `hx-disabled-elt` naming the entry buttons and Skip. These are plain attributes, allowed under `default-src 'self'`; `hx-on` stays banned. The banner's visibility comes from the `htmx-request` class in `assets/css`.
- **Rule:** the server is the backstop: a submit for a document no longer `queued` (or confirmable) returns `routing-already-routed` (AD-27).
- **Rule:** WHEN `POST /documents/{id}/route` ends refused or failed, the response keeps the same document on screen with its entries enabled and, when copies stay, its partial-delivery panel (E02-REQ-72, 89). WHEN it ends done, the response carries the next document with the success message, kept until the person's next action (E02-REQ-135).
- **Rule:** before rendering a document, the queue view opens its stored file and compares the size with `documents.size`. IF the file is missing, unreadable or of another size, THEN the view renders `queue-file-unreadable` in place of the frame and keeps the entries enabled (E02-REQ-121). `/documents/{id}/file` answers such a file with a 500 page carrying the same message, never a raw error.
- **Rule:** the queue view model carries the document's condition (held with reason and earlier document, E02-REQ-94; partially delivered with its copies and their consumers, E02-REQ-89, worded per consumer, E02-REQ-81) and its last routing when refused, failed or incomplete. The precedence of conditions is Sally's.
- **Rule:** the overview shows per queue the count, the held and partially delivered counts, and the age of the oldest document (E02-REQ-106); per input `intake::status()` (E02-REQ-105); a warning below twice `min_free_mb` and a danger notice when intake is paused; the running routing's age and the executor state, read from `routing::health()` into the overview's view model, not only `/health` (E02-REQ-110, 111).
- **Rule:** every page (the shared layout's view model) carries two notices while their condition lasts: `snapshot-failed` until a snapshot succeeds (E02-REQ-101), and `restore-held-notice` while documents held after a restore remain (E02-REQ-103).
- **Rule:** until E06, the `i18n` layer picks the UI language from `Accept-Language`: the first of `fr` or `en` by q-value, matched on the primary subtag, English when neither appears. Responses carry `Vary: Accept-Language` and `<html lang>` matches (E02-REQ-120).
- **Rule:** Skip (`POST /documents/{id}/skip`, E02-REQ-70) and the document list (`GET /queues/{id}/documents`, E02-REQ-71) follow `contract.yaml`.
- **Rule:** templates use no inline style or script and no `hx-on` attribute (Sally's foundation). htmx's own injected indicator style is switched off by configuration [ASSUMPTION: htmx 4 still injects one; from memory].
- **Verification item for S2:** with the real CSP header, load the queue view, tap an entry, and confirm the browser console shows no CSP violation. Confirm that htmx 4 still names `hx-sync`, `hx-indicator`, `hx-disabled-elt` and `hx-trigger="every 60s"` as used here and that its indicator style is off; adjust the attribute names if htmx 4 renamed them, keeping the behaviour.

### AD-31 — Journal contract

- **Binds:** configuration core, S1–S6, E03, E05, E06, OQ-9 reading
- **Prevents:** a state change without an event (spine AD-10); two epics naming one event differently; an OKR reading that has to parse free text; a per-person triage time.
- **Rule:** the event kinds, references and `data` keys of E02 are those of [contract.yaml](contract.yaml) `journal.e02_kinds`. `docs/journal.md` is written from them by the configuration core and extended by each story.
- **Rule:** only `store` writes `journal_events`. The event commits in the transaction that makes the change it reports.
- **Rule:** each event carries the actor kind and id. Until E06, a person's action carries `person:local`; start-up work carries `system:startup`; intake `system:intake`; jobs `system:jobs`; the CLI `system:cli`.
- **Rule (spine AD-39, E02-REQ-67, 114):** the journal records no claim. `begin_routing` computes the time from the claim's `taken_at` to the routing start in whole seconds, capped at 3600, and adds one to `triage_time_counts` for that day and value, in the same transaction. The count holds no actor, no document and no order. `document.taken` and `routing.done` give OKR-1 (E02-REQ-65, E02-REQ-66).
- **Rule:** `data` holds the original file name; the journal never leaves the install (INV-13). `data` never holds document content. Logs never hold names (E02-REQ-112).

### AD-32 — Claims in E02

- **Binds:** S2, S3, E06
- **Prevents:** E06 reshaping claims; a routing started on a document another person holds.
- **Rule:** opening a document upserts a claim for the actor with `expires_at` five minutes ahead; the claim's `taken_at` is kept while the same actor renews it.
- **Rule:** the page renews the claim every 60 s with `POST /documents/{id}/claim`, through `hx-trigger="every 60s"` on an element of the queue view; no custom script (E02-REQ-34). Skip deletes the claim (E02-REQ-70).
- **Rule:** the queue view picks the oldest `queued` or `held` document of the queue whose claim is absent, expired, or held by the same actor. Held and partially delivered documents keep their intake order (Sally's rule).
- **Rule:** claims are keyed by actor. With the one actor `local`, two tabs share a claim. `begin_routing` still refuses the second choice because the document is no longer `queued`. The read-only view of a document claimed by another actor (spine AD-15, WF-M4) appears from E06.
- **Rule (RM-M4, not adopted):** the lease renewal stays: E02-REQ-34 requires it, and it costs one htmx attribute and one route.

### AD-33 — Fault tests CI runs from E02

- **Binds:** S2, S3, S5, S6, E01 CI, E03
- **Prevents:** INV-1, INV-2, INV-3, INV-5, INV-7 and INV-9 resting on manual trials only.
- **Rule:** the executor reaches destination files through a small `DestFs` trait. Production uses `std::fs` and rustix; tests wrap it with a fault plan (fail the Nth write, corrupt the read back, fail `renameat2` with `EINVAL` or `EXDEV`, block an operation past its deadline, stop after step N or between publish and commit).
- **Rule:** fault tests run against real temporary folders (`tempfile`) and a real SQLite file, in `cargo test`, with no sleep: intake uses `scan_once` with a fake clock; deadlines use tokio's paused time.
- **Rule:** CI runs the tests below on every pull request; a failure blocks the merge (E01-REQ-02).

| Test | Fault | Expected | Invariant |
| --- | --- | --- | --- |
| `stage_fails_second_destination` | second destination write fails during stage | nothing published; every `.part` removed; routing `failed` (`phase: stage`); document `queued`, not partially delivered | INV-1 |
| `publish_fails_copy_kept_without_leave` | second publish fails; first destination `allow_delete = false` | first copy stays `present`; `routing.failed` lists it `not_allowed`; document partially delivered | INV-1 |
| `publish_fails_copy_removed_with_leave` | as above, first destination `allow_delete = true` | first copy deleted, copy `removed`; document `queued`, not partially delivered | INV-1 |
| `publish_order_takes_first` | route lists a `keeps` destination before a `takes` one; publish of the second fails | the `takes` copy is published first; the `keeps` destination never receives a final name | INV-1 |
| `already_present_never_deleted` | final name exists with the fingerprint; a later publish fails | step `already_present`; the file is untouched after the rollback | INV-1 |
| `reroute_delivers_only_missing` | partially delivered document routed again with the same entry | the present destination gets no second file; only the missing copy is published; routing `done` | INV-1 |
| `other_entry_requires_decision` | partially delivered document, route without the present destination, no decision sent | `copy_undecided`; nothing written | INV-1 |
| `confirmed_removal_only_if_unchanged` | person removes a present copy whose file was changed | file untouched; copy `changed` | INV-1 |
| `verify_mismatch_never_publishes` | read back returns other bytes | no final name; routing `failed`; document `queued` | INV-2 |
| `routed_only_after_all_verified` | none | `routing.done` after both steps published; each final file hash = fingerprint | INV-2 |
| `intake_readback_mismatch_keeps_source` | store copy read back with other bytes | source kept; no document | INV-2 |
| `duplicate_held` | second file with a fingerprint already taken | document `held`, reason `duplicate`, `duplicate_of` set | INV-3 |
| `held_routes_only_with_confirmation` | route a held document without, then with `confirm_hold` | first refused `hold_unconfirmed`; second journals `document.confirmed` with the person, then routes | INV-3 |
| `reappearing_source_deleted_again` | source recreated with same path, size, mtime, fingerprint within the window | deleted; `document.source_reappeared`; one document | INV-3 |
| `missing_destination_refused` | destination folder removed before routing | routing `refused`; no file created in any destination | INV-5 |
| `missing_marker_refused` | marker file removed (in the folder and, separately, in the parent) | as above | INV-5 |
| `readonly_destination_refused` | folder mode 0555 (CI runs as non-root) | as above | INV-5 |
| `growing_file_not_taken` | file grows between scans | not taken before `quiet_period` of stability over 2 scans | INV-7 |
| `incomplete_pdf_left_in_input` | stable PDF without `%%EOF` | not taken; counted `possibly_incomplete`; taken once `%%EOF` is appended and stable | INV-7 |
| `changed_during_copy_discarded` | source changed after the store copy | no document; tmp copy removed; taken after a new quiet period | INV-7 |
| `crash_after_commit_no_duplicate` | source left after commit | next scan deletes the source; one document | INV-7 |
| `low_space_pauses_intake` | free space reported below the floor | nothing taken; `intake.paused`; routing still runs | INV-7 |
| `stop_mid_routing_reported_incomplete` | executor stopped after step 1 staged, process state dropped | `recover_at_start`: routing `incomplete`, document `queued`, `.part` removed, nothing published | INV-9 |
| `crash_between_publish_and_commit` | stop after `renameat2` succeeds, before `finish_publish` commits | probe finds the final name with the fingerprint; copy `present`; document partially delivered; a re-route skips that destination | INV-9 |
| `crash_between_publish_and_commit_consumed` | as above, and the final file removed before restart (a consumer took it) | probe: copy `gone`, step `published`; the re-route does not publish again there | INV-9 |
| `publish_deadline_uncertain_then_probed` | publish blocks past `copy_timeout` | step `uncertain`; routing `failed`; next routing of the document probes before planning | INV-9 |
| `rename_unsupported_fails_publish` | `renameat2` fails with `EINVAL` (and, separately, `EXDEV`) on the second copy | step `failed` with `publish_unsupported`; its `.part` removed; no hard link made; the first copy handled per `allow_delete`; document `queued` | INV-1 |
| `staging_other_mount_refused` | staging folder resolved to another mount than its destination (mount table faked through `DestFs`) | routing `refused` with `staging_unusable`; no file created | INV-5 |
| `existing_name_never_overwritten` | final name exists with other content, policy `suffix` | copy published as ` (2)`; existing file unchanged | INV-1 |
| `name_taken_refuse_policy` | same, policy `refuse` | step fails `name_taken`; existing file unchanged | INV-1 |
| `snapshot_restore_holds_unrouted` | snapshot taken; a document routed after it; `/data` replaced by the snapshot; start | every `queued` document `held` with reason `restored`; `system.restored`; mark cleared | INV-3 |

- **Rule (RM-M4, adopted):** no SIGKILL end-to-end test behind a Cargo feature: the in-process stop tests and the probe tests cover the recovery logic.

**Check against the bounds.** Page responses stay under the spine's 300 ms on the LAN: every page is a few indexed queries on a database of a few thousand rows; the overview adds one `statvfs` and the in-memory input status. One routing of a 5 MB PDF to two destinations writes, fsyncs and reads back 10 MB on local disks, well under the 30 s triage median; the two-phase order adds no copy. The nightly snapshot costs one `VACUUM INTO` of a database of a few megabytes and one hard link per kept document. No AD sends data out (INV-13). No AD creates a folder (INV-6 holds before E04 exists).

### AD-40 — Minimal duplicate guard and holds in E02

- **Binds:** S5, S6, S3 (confirmation on routing); E03 (fingerprint index, trash)
- **Prevents:** a document routed twice because Synology Drive brought it back or a person dropped it again (INV-3, initiative decision); a hold released by anything but a person.
- **Rule:** `store::take_document` holds a new document with reason `duplicate` WHEN another document row has the same fingerprint (E02-REQ-93). E02 never purges documents, so the documents table is the index until E03 adds the fingerprint index with its own retention.
- **Rule:** `duplicate_of` points at the latest earlier document with that fingerprint. The queue view shows its routing, or the earlier document when that one was never routed (E02-REQ-94, WF-M1).
- **Rule:** a held document is routed only through `POST /documents/{id}/route` with `confirm_hold`; `begin_routing` then calls `store::confirm_hold` (`PersonActor`), which sets `queued` and writes `document.confirmed` with the person, before it begins the routing, in the same transaction (E02-REQ-95 to 97).
- **Rule (E02-OQ-24, decided 2026-12-12):** E02 offers no discard exit for a held duplicate; it waits until a person confirms. Trash is E03 and administrator-only (initiative decision). The person may skip it. (2026-12-14: E03 builds a discard instead, for whoever may use the queue and also for a held duplicate: a state, not an entry; spine AD-10.)
- **Rule:** the same confirmation path releases a `restored` hold (AD-42).

### AD-41 — Executor liveness and `/health`

- **Binds:** S3; E01 (`/health`, healthcheck), E03 (incident), E10 (email)
- **Prevents:** a hung mount freezing all routing while `/health` stays green (WF-I4); a liveness signal that restarts the container in a loop.
- **Rule:** the executor updates an in-memory heartbeat at each operation start and every 10 s while it waits on a deadline.
- **Rule:** `routing::health()` reports `idle`, `running` or `stalled`. Stalled means a routing runs and either the heartbeat is older than 60 s or the routing is older than its alarm time: twice the sum of `copy_timeout` over its copy steps, skipped ones included, and over the copies it removes, plus 60 s (E02-REQ-111). The settling of earlier steps counts as running, with an alarm time of its own. A routing that stopped halfway and cannot be ended also reports `stalled`, until it is ended.
- **Rule:** `/health` answers the body of [contract.yaml](contract.yaml) `web.health`: status `ok` or `degraded`, executor state, oldest running routing age, configuration state, intake state, last good snapshot, free space, number of abandoned operations that still hang. It holds no name, path, label or id. It answers 503 only when the executor task has ended or the database cannot be read, so a stalled share never triggers a restart loop.
- **Rule:** the overview's view model takes the executor state and the running routing's age from `routing::health()`, so the overview shows the age (E02-REQ-110) and a notice while the executor is stalled (E02-REQ-111), independently of `/health`. From E03, a stalled executor opens an incident.

### AD-42 — Nightly snapshot and restore hold in E02

- **Binds:** S6; E03 (purge ordering), E07 (install guide)
- **Prevents:** an inconsistent backup of the database and the documents (RM-B1); a restore that re-routes documents already routed (E02-REQ-103).
- **Rule:** `jobs` runs the snapshot at `[snapshot] at` (default 02:30, E02-REQ-130) while `enabled`, in the container's time zone, and once at start when no snapshot exists or the last good one is older than 36 h.
- **Rule:** the snapshot steps are those of spine AD-36 and [contract.yaml](contract.yaml) `snapshot`: `snapshot.new/` built with `VACUUM INTO` and hard links, the `restored_mark` written into the copy's `meta` table, fsync, then two renames. A failed or skipped snapshot writes `snapshot.failed` and leaves `snapshot/` untouched; every page shows the notice `snapshot-failed` until the next success (E02-REQ-101, AD-30). The writing of the snapshot is E02-REQ-100.
- **Rule:** the copy's `meta.restored_mark` holds the snapshot time. The live database never holds the mark.
- **Rule:** WHEN `store::recover_at_start` finds `restored_mark`, `store::hold_after_restore` sets every `queued` document `held` with reason `restored` and writes one `document.held` per document and one `system.restored`, then deletes the mark, in one transaction. Partially delivered documents are held too; their copies stay tracked.
- **Rule:** at start, `jobs` deletes a leftover `snapshot.new/`.
- **Rule:** `docs/backup-and-restore.md` (E02-REQ-102) gives: what the NAS backup must copy (`/data/snapshot/`), that its destination and encryption are the installer's duty, and the restore steps (stop, replace the content of `/data` with a snapshot folder's content, start, check each held document).
- **Why:** hard links cost no space because document files never change (spine AD-9); the mark makes even a hand-made restore safe. These links stay inside `/data`; the decision of 2026-12-12 against hard links concerns the destinations only.

## Stack

Added by E02; versions read from crates.io on 2026-12-11. Everything else comes from the spine's Stack, which now lists these too.

| Name | Version | Role |
| --- | --- | --- |
| rustix | 1.1.6, feature `fs` | `access(W_OK)` (AD-27), `renameat2` with `RENAME_NOREPLACE` (`renameat_with` and `RenameFlags::NOREPLACE`, from memory; the only publish call), `posix_fadvise` (`fadvise`, from memory), `statvfs` for free space; S3 checks the names |
| serde_json | 1.0.157 | Journal `data` objects; `/health` body |
| tempfile | 3.27.0, dev only | Temporary folders and database in tests (AD-33) |

`globset` (spine) serves input ignore patterns from E02. The mount comparison of AD-24 parses `/proc/self/mountinfo` with the standard library; no crate is added.

## Spine impact and deferred

Applied to the spine in its revision 1.3.0 (2026-12-12): AD-11 publishes by rename without replace only; AD-17 and AD-34 require a staging folder under the same bind mount as its destination; the J2 open question is closed. In its revision 1.2.0 (2026-12-12): pending marks removed, defaults and story order recorded, E10 Alerts added to the capability map, AD-16 and `lettre` moved to E10. Earlier, in revision 1.1.0: AD-5, AD-7, AD-8, AD-10 to AD-18 amended; AD-34 to AD-39 added; Contract index rows settled for E02 (configuration, database, journal, destination contract, snapshot, `/health`); Stack gains rustix, serde_json, tempfile; the AD-6 sketch now points at this design's placeholder example.

Extension points left for later epics:

| Epic | Hook | Where |
| --- | --- | --- |
| E03 | fingerprint index replaces the documents lookup in the duplicate guard | `store::take_document` |
| E03 | fingerprint index, incidents for failed, refused, copies left, stalled executor, snapshot failure | `store::end_routing`, `recover_at_start`, `jobs`, `routing::health` |
| E03 | `expect_taken_within` and the "copy not taken after delay" check over `copies` in `present` for `takes` destinations | `config` schema, `jobs` |
| E03 | retention purge (after the snapshot, never at the same time), `[store]` retention keys and `[journal]` (default 365 days, E02-REQ-131) with floors (decided 2026-12-12), undo over `copies`, trash | `jobs`, `config`, `routing` |
| E04 | `entry.opens`, queue-loop check, option-list copy action | `config` schema and validator, executor action enum |
| E05 | dry run reuses `validate` and the destination check without `begin_routing`, writing nothing (WF-C7); reactivation adds a revision with source `reactivation` | `routing`, `store::activate_revision` |
| E06 | session `Actor` extractor; `auth::may` rules and storage; administrator-only `/config*`, trash, journal export; read-only view of a document claimed by another actor; security events | `web`, `auth`, `store` |
| E10 | alert emails for E03's incidents through the outbox; digest counts from the queue counts and `intake::status()` (no age, no name) | `alerts`, `jobs` |

Deferred to `bmad-build` per story: module file layout, askama template split, Fluent key list beyond `contract.yaml` and Sally's microcopy, exact `Finding` Rust types, htmx swap targets.

## Open questions

- **Two values I set that the decision of 2026-12-12 does not name** — the 36 h snapshot age after which `/health` reports `degraded` and a start-up snapshot runs (AD-42), and the 3600 s cap of a triage time (AD-31). Owner: Winston; revisit if the administrator wants them changed.
- **Import upload limit** — 1 MiB is set in `contract.yaml`; an SME configuration is a few kilobytes. Owner: Winston; revisit if a real file comes near it.
- Resolved (2026-12-12): E02-OQ-2 by the [NAS trial J2](nas-trial-j2.md) and the administrator's decisions: publish by rename without replace only, no hard link (AD-27); Paperless ignores `.pointsman-*.part` files and subfolders and takes a renamed copy; staging under the same bind mount as its destination (AD-24); the input is not fed by Synology Drive, the reappearance guard stays as a safeguard (AD-26). The bind-mount run of the call is untested and low risk (Assumptions).
- Resolved (2026-12-12): E02-OQ-21 to E02-OQ-29 per the joint recommendations (epic ticket Notes): advanced destination settings kept; publish order, "same entry" per destination, per-copy choice with `leave` preselected; no discard exit, no "take it anyway"; defaults `min_free_mb` 1024, `copy_timeout` 300 s, `reappear_days` 7, snapshot at 02:30, journal 365 days (E02-REQ-127 to E02-REQ-131); story order S4, S2, S5, S6, S3, S1.

## Points to agree with John and Sally

Read on 2026-12-11, last at 22:44, then again on 2026-12-12: John's initiative PRD (updated 2026-12-12: E06 split, E10 Alerts, OQ-12 to OQ-18 settled or deferred) and his epic PRD (E02-REQ-01 to E02-REQ-122). Requirement ids cited above are John's. Since the administrator accepted every joint recommendation on 2026-12-12, the rows below are settled; what remains for John is to bring his text in line.

**With John (epic PRD):**

| Issue | Settled position | Left for John |
| --- | --- | --- |
| Publish order (E02-OQ-23b) | Staged and verified in configured order; published with `takes` first, `keeps` and `unknown` last (AD-27, spine AD-11) | Mark E02-OQ-23b settled; E02-REQ-46 as amended already fits |
| Another entry on a partly delivered document (E02-OQ-23a) | One choice per copy the new route leaves out, `leave` preselected, one confirmation; a left copy stays tracked (`left`) and becomes an E03 incident | Mark settled |
| "Same entry" for missing-only delivery (E02-OQ-23c, E02-REQ-90) | Compared per destination: any route skips a destination holding a present copy | Mark settled |
| Confirmed removal and the deletion setting (E02-OQ-21) | In E02 (E02-REQ-80); per destination, warned and never refused on `keeps` and `unknown` | Mark settled |
| Answers given for trials (E02-OQ-22) | Open configuration and one-tap routing hold before E06; no architectural change | Mark settled |
| Discard a held duplicate (E02-OQ-24) | No discard exit in E02; it waits until a person confirms (AD-40) | Mark settled |
| Possibly incomplete file (E02-OQ-25) | Left in the input and counted; no "take it anyway" (AD-26) | Mark settled |
| Defaults (E02-OQ-26) | `min_free_mb` 1024, `copy_timeout` 300 s, `reappear_days` 7, snapshot at 02:30, journal 365 days | Mark settled |
| Story order (E02-OQ-27, E02-OQ-28) | S4, S2, S5, S6, S3, S1; S4 builds the configuration core | His traceability table still maps E02-REQ-17 and E02-REQ-122 to S1; the state check lives in `activate_revision`, built by S4 |
| Advanced destination settings and floors (E02-OQ-29, RM-M2) | `watches_subfolders`, `file_mode`, `file_group`, `on_name_taken = "refuse"` kept; floors of 7 days and journal ≥ originals kept for E03's keys | Mark settled; requirements for the three keys if he wants them traced |
| State check and copies (E02-REQ-17) | Also refuse removing a destination holding a present copy of a document not yet routed | Done: E02-REQ-122 |
| Age in the digest (parent OQ-18) | No age; INV-14 stays as written (spine AD-16) | Done in the initiative PRD |
| Triage time (E02-REQ-67, 114) | `claims.taken_at` gives the open time; only the per-day count survives the routing; no claim event | — |
| E02-REQ-34 lease renewal | Kept (RM-M4 trim not adopted) | — |
| INV-3 and INV-9 in the epic ticket's `invariants` | Add both | Sofia, at the next replan |
| E08 "journaled under the agent's key" (PRD Epic map) | Accepted by a person, journaled with the person as actor and the proposing agent recorded (spine AD-38) | Check at v2 inception |

**With Sally (UX), answering her open questions:**

| Her question | Answer | Where |
| --- | --- | --- |
| Q-14 confirmed removal in E02 | Yes: `POST /documents/{id}/copies/{copy_id}/remove`, journal `copy.removed` | AD-30, contract |
| Q-15 copies after another entry | Tracked as `left`; E03 turns them into incidents | Spine AD-35 |
| Q-16 what "same entry" means | By destination: any entry whose route covers every destination holding a present copy delivers only the missing copies without asking; others ask about the copies they leave out | AD-27 skip rule |
| Q-17 discard of a held duplicate | Not in E02 (decided 2026-12-12) | AD-40 |
| Q-18 possibly incomplete | Left in the input, no "take it anyway" (decided 2026-12-12); her "Possibly incomplete" panel is not needed; the overview count is | AD-26 |
| Q-19 claims per browser session | No: claims are keyed by actor; the read-only state appears from E06 | AD-32 |
| Q-20 free-space thresholds | Warning below 2 × `min_free_mb`, intake paused below `min_free_mb` (default 1024 MiB); routing goes on | AD-26, AD-30 |
| Q-21 deletion setting | Per destination, never refused; the warning is a validator warning `allow_delete.not_takes` for `keeps` and `unknown`, so its key is `config-allow-delete-not-takes` rather than `configurator-destination-allow-delete-keeps` | AD-22, contract |
| Q-22 watches subfolders | Kept (decided 2026-12-12): `watches_subfolders`, turning `staging.inside_destination` into the error `staging.inside_watched_destination` | AD-22, AD-24 |
| Q-23 journal export epic | E06 (OQ-15, decided 2026-12-12) | Spine AD-39 |
| Marker placement radio | Maps to `marker_in_parent` | Contract |
| Name collision radio | Maps to `on_name_taken = suffix | refuse`; failure key `routing-failed-name-taken` | Contract |
| Held and restore confirmation | One POST with `confirm_hold`; for another entry on a partly delivered document, one choice per copy with `leave` preselected and one confirmation, posted as `copy.<id>` fields (E02-OQ-23a) | AD-30 |
| Overview redirect | `/` opens the only queue only when nothing needs attention (held, partial, input problem, low space, stalled, snapshot failure) | Contract `/` route |
| Keys still to write on her side | `routing-copy-already-there` (E02-REQ-91), `snapshot-failed` (E02-REQ-101), `restore-held-notice` (already hers), `routing-refused-hold-unconfirmed`, `routing-refused-copy-undecided`, `routing-failed-timeout`, `routing-failed-publish-unsupported` (its wording "Nothing was left there" holds: the `.part` is removed), `config-staging-other-mount`, `config-staging-inside-watched-destination`, `config-value-allowed`, `config-time-invalid`, `config-file-mode-invalid` | contract.yaml |

## Assumptions

- AD-30: htmx 4 injects an indicator style unless configured off, and keeps the `hx-sync`, `hx-indicator`, `hx-disabled-elt` and `hx-trigger` names; from memory, checked by the S2 verification item.
- Stack: rustix exposes `renameat_with` with `RenameFlags::NOREPLACE`, `fadvise` and `statvfs` under feature `fs`; from memory, checked in S3.
- AD-27: `renameat2(RENAME_NOREPLACE)` works from the container through the bind mount of the destinations' share as it did through SMB (J2 ran it through SMB only; low risk); the first S3 routing on the NAS confirms it, and a failure surfaces as `publish_unsupported` with nothing published.
- AD-27: Paperless keeps polling; should it move to inotify, the rename still appears as a file moved in.
- AD-29: a final name holding other content after a recorded publish was replaced downstream; reported, never deleted.
- AD-26: the 1024-byte tail window for `%%EOF` covers scanner PDFs; PDFs with long trailing garbage would wait in the input as possibly incomplete.
