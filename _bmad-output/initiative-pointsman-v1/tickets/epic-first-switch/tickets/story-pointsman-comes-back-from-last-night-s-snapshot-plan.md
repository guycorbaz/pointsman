---
title: 'Pointsman comes back from last night''s snapshot'
type: feature
ticket: '6'
created: '2026-12-13'
status: built
baseline_revision: 'add2b8a48fcfcd38274eea2a3a154c143fb360bf'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-pointsman-comes-back-from-last-night-s-snapshot.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-100, E02-REQ-101, E02-REQ-102, E02-REQ-103, E02-REQ-130, INV-3, OKR-2

**Problem:** Documents that wait in Pointsman exist nowhere else, and a file-level backup of a running database is not reliable.

**Approach:** A job writes a consistent snapshot of the database and the documents each night into `<data>/snapshot/`, for the installer's backup to copy, and shows a failure on every page. A start on a restored snapshot holds every document not yet routed, and a written procedure tells how to restore.

## Boundaries & Constraints

**Always:**
- INV-3 (no silent double routing).
- `snapshot/` is either the last complete snapshot or absent: the new one is built, checked and synced in `snapshot.new/`, then put in place by renames. A failure, a skip or a stop at any point leaves a complete snapshot under `snapshot/` or `snapshot.previous/`, and the next start puts it back under `snapshot/`.
- A snapshot counts as written only when its database passes a check and every document file it refers to is in it with its recorded size.
- The live database never holds the mark of a snapshot. The hold, its events and the removal of the mark are one transaction, before the web server, intake and the job start.
- No code path changes or deletes a file under `<data>/documents/`.
- Intake and the pages go on while a snapshot is written: the database lock is not held for it.
- Logs hold ids and error kinds; never a file name or a path.

**Never:**
- No confirmation, no release of a hold, no routing (2.3). No form for the settings (2.1). No retention, purge or incident (E03).
- No copy to another place and no encryption: they are the duty of the installer's backup.
- No command to restore. No new migration: `meta` exists since 0001.
- Of the body of `/health`, only `status` and `snapshot_last_ok_at`; the other fields and the stalled rule come with 2.3.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-100 | Night | `at` is reached, documents queued and held | `snapshot/` with the marked database and every document file; the former one in `snapshot.previous/`; `snapshot.written` | — |
| E02-REQ-100 | Intake takes a document meanwhile | Commit during the build | The database and the files of the snapshot agree | — |
| E02-REQ-130 | Time | No `at`; another `at`; the revision changes it; a time that the clocks skip or repeat | 02:30; that time; followed at once; once that night | — |
| Start | None, or older than 36 h; younger | Start | Written at start; nothing until the next night | — |
| E02-REQ-101 | Failure | Folder not writable, document file missing or of another size, check of the database fails | `snapshot.failed`; former snapshot intact; `snapshot-failed` on every page, also after a restart, until the next success | Unfinished folder removed |
| Low space | Free space under the floor | Snapshot time | Skipped, reported as failed with `low_space` | — |
| Leftovers | `snapshot.new/` at start; no `snapshot/` but `snapshot.previous/` | Start | First deleted; second put back | — |
| Off, or no revision | `enabled = false`; no configuration | Any time | No snapshot, no notice, not `degraded` | — |
| Health | Last success older than 36 h while enabled | `GET /health` | `degraded`, code 200, `snapshot_last_ok_at` | Database unreadable: 503 |
| E02-REQ-103 | Restore | Data folder replaced by a snapshot, start | Every `queued` document held with reason `restored`; a `document.held` for each; one `system.restored` with the time and the number; mark gone | A failure stops the start, and the next start does it |
| E02-REQ-103 | Document already held as a duplicate | Same | Keeps its reason and its link | — |
| E02-REQ-103 | Next start; normal restart; `config import` on a restored database | — | Nothing more held; nothing held; the hold still happens at the next start of the server | — |
| E02-REQ-103 | Pages | Documents held after a restore | `restore-held-notice` with their number on every page; panel and badge "Verify before routing" with the time of the snapshot | — |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-s6`, branch `feat/nightly-snapshot`, which starts from the unmerged 2.5.

- `src/main.rs` -- opens the store, starts intake and the server; the hold after a restore goes before both, and the job starts and stops like intake. `healthcheck` accepts 200 only
- `src/intake/mod.rs` -- `start`, `Task`: the pattern of a thread with a clean stop and a guard against panics; reuse it rather than copy it, if that stays simple
- `src/intake/files.rs` -- `free_space`; `src/intake/status.rs` -- `floor(config)`, `Monitor::space`
- `src/store/mod.rs` -- `open_database` sets WAL; `Store::data_folder`; `src/store/journal.rs` -- `record`, `Event`; `src/store/documents.rs` -- `take_document` writes `document.held` for a duplicate, `Hold` knows only duplicates, `Waiting.held`, `IN_QUEUE`
- `src/config/mod.rs` -- `SnapshotSettings { enabled, at }`, validated, unused so far
- `src/web/page.rs` -- `Context`, and the notices of `templates/layout.html`; `src/web/queue.rs` `condition`; `src/web/overview.rs` `needs_attention`; `src/web/mod.rs` `health`
- `src/auth/mod.rs` -- `Actor::intake()`; `system:jobs` and `system:startup` are missing
- `scripts/smoke-test.sh` -- reads `/health` of a container without configuration

## Tasks & Acceptance

**Execution:**
- [x] `src/jobs/` (or one file) -- when a snapshot is due, with injected clock, time zone and free space; the snapshot itself, with injectable faults; the leftovers at start
- [x] `src/store/` -- the copy of the database by a connection of its own, its mark and check; `hold_after_restore`; the last success and the last failure; the number held after a restore and the time of the snapshot
- [x] `src/main.rs`, `src/web/`, `templates/`, `locales/` -- order of the start, notices, panel and badge, `/health`
- [x] `docs/backup-and-restore.md`; links to it from `README.md` and `docs/configuration.md`; `docs/journal.md`
- [x] Tests -- every matrix row, among them `snapshot_restore_holds_unrouted` of the AD-33 table (without its routing), and a stop at each step of the snapshot

**Acceptance Criteria:**
- E02-REQ-102: the page `docs/backup-and-restore.md` shall say what the backup copies, that its destination, its encryption and its history are the installer's duty, how to restore with commands that keep the old data folder, and what is lost: what was taken after the snapshot.
- OKR-2: WHEN the procedure is followed word for word on a container, Pointsman shall start with every document held and its preview readable.

## Implementation Notes

- `src/task.rs` holds the thread, its clean stop and its guard against panics, moved out of `src/intake/mod.rs`; intake and the jobs share one stop deadline.
- The order is: database copy, document links, check, sync, removal of `snapshot.previous/`, two renames. The document list comes from the copy, so a document taken meanwhile is in both or in neither. A folder counts as a snapshot when it holds `pointsman.db`; a removal deletes that file first.
- The time shown for a restored document comes from the `system.restored` event of the same moment, so that a second restore does not change the time of the first one.
- A start also writes a snapshot when `snapshot/` is absent, whatever the journal says: that is the case after a restore. Turning snapshots on counts as a start.
- A snapshot that the stop of the process interrupts is not reported as failed.
- The store keeps no lock for the copy: `VACUUM INTO` runs on a connection of its own.

## Plan Change Log

## Review Triage Log

| # | Finding | Verdict | Evidence | Route |
| --- | --- | --- | --- | --- |
| 1 | A foreign entry that cannot be deleted in `snapshot.previous/` blocks every later snapshot | medium | `discard` passes the error on. Not silent: `io_error` shows on every page, and `snapshot/` stays good. The cause and the remedy were missing in the documentation | patch |
| 2 | A night during which Pointsman is stopped has no snapshot | low | As the matrix says: at start, only none or one older than 36 h. Now in the documentation | patch |
| 3 | After a panic the unfinished folder stays, and `snapshot/` can be absent until the next night | medium | `reset` was empty; it now puts the folders in order. The test panics between the two renames | patch |
| 4 | The documentation says one more database of space; it is two, three during the build | low | `rotate` keeps the former copy | patch |
| 5 | The documentation forgets that a restart tries again when there is no good snapshot | low | `is_missing` | patch |

## Design Notes

- **A missing document file makes the snapshot fail.** A snapshot that looks complete and is not would be found out only on the day of the restore (the ticket's risk). `docs/backup-and-restore.md` says how to put the file back from an older snapshot.
- **The old data folder is moved aside, never copied over.** A leftover `pointsman.db-wal` beside a restored database can damage it, so the procedure must leave no file of the old database in place; say why in the document.
- **The last success and failure come from the journal**, so a restart forgets neither. A restored database does not know its own snapshot; as `snapshot/` is absent after a restore, the job writes one at the start, after the hold.
- **Without any success yet**, the 36 hours of `/health` count from the first event of the journal.
- **With an invalid revision** its `[snapshot]` values are unknown: the defaults apply, because documents may be waiting.
- **The reason in `snapshot-failed`** needs short texts in both languages; also a variant for "no good snapshot yet", which `EXPERIENCE.md` lacks. The contract names the reasons `low_space`, `io_error`, `other`; add `document_missing`, in the contract too.
- **`restored` has priority only for `queued` documents:** one held as a duplicate already waits for a person.

## Verification

**Commands:**
- The format, lint, build, test and image commands of `AGENTS.md` -- expected: success
- `scripts/smoke-test.sh` and `scripts/scan-image.sh` on the image -- expected: success
- Container: import, drop two PDF files, set `at` to the next minute; then follow `docs/backup-and-restore.md` word for word; start -- expected: both held as restored, files readable, one `system.restored`; a second restart holds nothing more; `docker logs` without name or path

**Manual checks (if no CLI):**
- Browser, French and English, 1400 and 800 px: both notices, panel, badge, with no CSP error.
- Person step (hitl): the administrator rehearses the restore once on the NAS, and adds the snapshot folder to the NAS backup.
