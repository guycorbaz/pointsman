---
title: 'A scanned file waits in its queue with a preview'
type: feature
ticket: '2'
created: '2026-12-12'
status: built
baseline_revision: '42509b2addc389bb37c6a0aa5be409c93fcbe6fe'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-a-scanned-file-waits-in-its-queue-with-a-preview.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-17, E02-REQ-19, E02-REQ-22, E02-REQ-23, E02-REQ-24, E02-REQ-25, E02-REQ-26, E02-REQ-27, E02-REQ-28, E02-REQ-29, E02-REQ-30, E02-REQ-31, E02-REQ-32, E02-REQ-33, E02-REQ-34, E02-REQ-35, E02-REQ-36, E02-REQ-37, E02-REQ-39, E02-REQ-40, E02-REQ-64, E02-REQ-65, E02-REQ-69, E02-REQ-70, E02-REQ-71, E02-REQ-76, E02-REQ-99, E02-REQ-104, E02-REQ-105, E02-REQ-106, E02-REQ-107, E02-REQ-108, E02-REQ-112, E02-REQ-113, E02-REQ-115, E02-REQ-121, E02-REQ-127, E02-REQ-131, INV-4, INV-7, INV-13

**Problem:** Pointsman stores a configuration but takes no file, so nobody can triage a scan.

**Approach:** An intake task polls the inputs, copies each stable and complete file into the internal store, verifies the copy, records the document and only then deletes the source. The web UI shows the queues, the waiting document with its preview and the queue's entries, and what intake leaves behind and why.

## Boundaries & Constraints

**Always:**
- INV-4 (when in doubt, nothing), INV-7 (stable files only), INV-13 (data stays inside).
- A source is deleted only when its copy was read back with the same fingerprint, is in place and synced, and its document row is committed; and only if the source still has the size, modification time and inode that were copied, checked right before the deletion.
- Any doubt or error leaves the source where it is. No code path deletes a file under `<data>/documents/`.
- Documents and `document.taken` commit in one transaction. Only `store` touches the database.
- Logs hold document ids, input ids and error kinds; never a file name, a path or content. The overview shows counts, never names.
- Routes, journal kinds and data keys are those of `contract.yaml`; texts those of `EXPERIENCE.md`, the missing ones are written here in both languages.
- Every handler that shows or counts documents asks `auth::may` for the queue.

**Never:**
- No routing: entries are shown, disabled, with a line saying that routing is not available yet (2.3). No triage-time count, no history.
- No duplicate hold and no reappearance window (2.5): a second file with the same content is queued like any other. No snapshot (2.6), no browser forms (2.1), no `/health` change (2.3).
- No change to the configuration core except the check of E02-REQ-17 and the revision id that documents need. A released migration is never edited.
- No "take it anyway", no discard, no file name in an error page.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-22, 23 | Stable file | Unchanged over two scans and the quiet period | Document `queued` in the input's queue; source gone; event written | — |
| E02-REQ-23 | Growing file | Grows between scans | Not taken until a whole quiet period passes | — |
| E02-REQ-27 | Source changes while taken | After the copy, before the commit | Copy discarded; new quiet period | Source kept |
| E02-REQ-104 | Bad copy | Read-back differs | No document; copy removed | Source kept |
| E02-REQ-28, 29 | Stop after the commit | Source still present at restart | Same fingerprint: source deleted, one document. Other fingerprint: taken as new | — |
| E02-REQ-30 | Source not deletable | Read-only mount or folder | One document, one `document.source_kept`; input shown in error; deletion tried again | No second document, no hashing at every scan |
| E02-REQ-115, 24, 25, 76, 99 | Files not taken | Empty, hidden, `~$`, ignored, in a subfolder, bad name, truncated PDF or JPEG | Left in place, counted by reason; a bad name puts the input in error | Other files go on |
| E02-REQ-31 | Input unavailable | Folder missing or unreadable | Shown, with one event per transition; other inputs go on | Resumes alone |
| E02-REQ-107, 127 | Low space | Free space under the floor plus the file size | Nothing taken; paused shown on every page; resumes alone | — |
| E02-REQ-19 | Invalid active revision | — | Nothing taken until a valid one is active | — |
| E02-REQ-17 | Queue removed | Import, page or command line, without a queue that holds documents | Refused with `state.in_use`, the queue and its count | No revision |
| E02-REQ-33, 34, 70, 71 | Triage | Three documents | Oldest unclaimed first; claim renewed while the page is open; Skip shows the next and wraps; the list opens any | Unknown or routed document: its queue, or not found |
| E02-REQ-36, 37, 69, 121 | File | PDF, image, other type, stored file missing or of another size | Preview; or "no preview" and download; or "cannot be read" | Entries stay shown |
| Overview | `GET /` | One queue, nothing needing attention | 303 to the queue; otherwise the overview | No queue: link to `/config` |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-s2`, branch `feat/file-intake`.

- `src/store/mod.rs` -- one connection behind a mutex; `Revision` lacks its id, which `documents.revision_id` needs; `activate_revision` gets the E02-REQ-17 check inside its transaction. Split documents and claims into their own files
- `src/store/migrations.rs` -- add `0002_documents_and_claims.sql`, verbatim from `migration-0001.sql`
- `src/config/finding.rs` -- `state.in_use` is missing from `codes!`; `src/config/tests.rs` exempts it from the contract comparison: remove the exemption
- `src/web/config.rs` -- the first import step must also report a queue in use, before the confirmation
- `src/web/mod.rs` -- `with_active_revision` gives every page the revision; `home` is replaced by the overview. `src/web/page.rs` holds the layout model: the low-space notices go there
- `src/auth/mod.rs` -- `Action::Configure` and `Scope::Install` only; add reading and triaging a queue, and the actor `system:intake`
- `src/main.rs` -- starts the server; starts the intake task and stops it with the server
- `src/i18n/mod.rs` -- `text_with` takes several arguments; the parity test covers every `.ftl` file
- New: `src/intake/`, templates of the queue view and the overview, `assets/js/` with htmx 4.0.2 (npm `htmx.org`, BSD-0-Clause; check the registry's sha512 before vendoring)
- `scripts/smoke-test.sh` -- reads `Version <x><` on `/`: the nav bar already shows it
- `compose.yaml` -- no `logging` entry yet

## Tasks & Acceptance

**Execution:**
- [x] Tracer bullet: one stable file becomes a document and shows in its queue with its preview -- `src/intake/`, `src/store/`, `migrations/`, `src/web/`, `src/main.rs`
- [x] `src/intake/` -- `scan_once(input, now)` with an injected clock, free space and file operations, so that every fault of the matrix is tested without sleep; the timers; `status()` -- AD-26
- [x] `src/store/` -- documents, claims, matching of a source, counts and ages, the journal kinds of S2, the E02-REQ-17 check -- AD-31, 32
- [x] `src/web/`, `templates/`, `assets/`, `locales/` -- overview, queue view, document list, file serving, claim, skip, notices -- AD-30
- [x] `compose.yaml` (log rotation), `docs/configuration.md` (campaigns, sync clients, read-back limit, `@eaDir` as an ignore example, inputs must be writable), `docs/journal.md`, `README.md`
- [x] Tests -- every matrix row and the S2 rows of the AD-33 table: `growing_file_not_taken`, `incomplete_pdf_left_in_input`, `changed_during_copy_discarded`, `intake_readback_mismatch_keeps_source`, `crash_after_commit_no_duplicate`, `low_space_pauses_intake`; a log capture that finds no file name or path; migration from a 0.2.0 database that holds a revision

**Acceptance Criteria:**
- E02-REQ-112: WHILE intake runs through every case of the matrix, the log shall hold no file name and no path below `/nas`.
- E02-REQ-39: WHEN a queue view opens, no entry shall be preselected and none shall act.
- E02-REQ-64: WHILE the queue view is open, every request shall go to Pointsman, with no CSP error in the console.

## Implementation Notes

- **Reasons added to those of the plan:** files that are not taken are also counted as `unreadable` (no access, a link, a special file). A source whose stored copy cannot be read back is kept with the reason `copy_unverified`, and is not tried again until Pointsman restarts.
- **The revision is checked at the commit:** when another one became active during the copy, the file waits for the next scan. A document thus never enters a queue that was just removed.
- **A failed commit** keeps the placed copy and uses it again at the next scan, if the source did not change. A new revision ends the scan of the input, so that each input leaves one unused copy at most.
- **`intake.paused` (`config_invalid`)** is written only for an invalid revision, not while there is none.
- **The free space** counts the next file: one that does not fit pauses every input, as the matrix says, until it is gone or space is free.
- **With an invalid revision** the queues that hold documents stay reachable, under their id.
- **Not built:** the notice `server-unreachable`, whose text is about routing, and the counts of held documents, of which there are none yet.

## Plan Change Log

## Review Triage Log

| # | Finding | Verdict | Evidence | Route |
| --- | --- | --- | --- | --- |
| 1 | One clock reading per tick shortens the quiet period after a long copy | high | `try_tick` passes one `now` to all inputs; `since` is stamped with it after minutes of copying (INV-7) | patch |
| 2 | The retry with a placed copy skips the check of the source before the commit | medium | `copy_in` returns the placed copy after `read_back` only (E02-REQ-27); no source is lost | patch |
| 3 | A revision change does not end the batch: one orphan per remaining file | medium | `take` returns `false` and the loop of `take_ready` goes on with the same stale revision | patch |
| 4 | A failed folder sync after the rename leaves an orphan at each retry | low | Real, but it needs a passing disk error: a file system without folder sync already stops the start, in `with_files`. A fix needs one more state | rejected |
| 5 | "Paused" stays shown when the inputs become unavailable | medium | `scan` returns before `take_ready`, the only place that sets `low_space` again | patch |
| 6 | The pause looks at the largest ready file, not the next one | medium | Differs from AD-26 and from `docs/configuration.md` | patch |
| 7 | `document.source_kept` lost after a database error | low | `keep_source` sets the document before it writes the event; the fix is a new order | patch |
| 8 | Opening a document claims it with the right to view only | low | No effect until rights exist; then a viewer would lock documents (AD-30) | patch |
| 9 | The document list opens over the preview, without "Close" | medium | `.document-list` is placed in the header's grid area; `EXPERIENCE.md` says over the entry column | patch |
| 10 | An ignored file counts as needing attention (found while reading the code) | medium | `needs_attention` exempts `Waiting` only; AD-30 names an input problem, which a chosen ignore is not | patch |

## Design Notes

- **Order of the safe path:** copy to `tmp`, sync, read back, check the source again, rename into `documents`, sync the folder, commit, check the source again, delete, record the deletion. A stop anywhere leaves either the source or a committed document.
- **Orphans:** a stop between the rename and the commit leaves a file without a row in `documents`. It is left there: after a restore of an older database, such a file may be the only copy of a document.
- **A source that cannot be deleted** is hashed once; its observation then remembers the document, until size, time or inode changes or Pointsman restarts.
- **`document.source_kept` once per document**, also across restarts: the journal is asked first.
- **Files in subfolders** are counted one level down, in folders whose name is neither hidden nor ignored. Synology's `@eaDir` would otherwise fill the count.
- **`waiting` and `low_space`** have no text in `EXPERIENCE.md`. Waiting files show, but do not count as needing attention, or a single queue would never open directly.
- **Intake runs on a blocking thread**, one file at a time; the database lock is never held during file work. A stop during a copy loses only the `tmp` file.
- **Skip without script:** a plain form answered by a 303 to the next document. htmx only renews the claim, polls an empty queue and opens the list.
- **htmx 4** renamed attributes and events since 2: check each one used in its documentation, switch off its injected style, and test with the real CSP.
- **Journal kept (E02-REQ-131):** nothing prunes it; a test is not needed while no pruning exists.

## Verification

**Commands:**
- The format, lint, build, test and image commands of `AGENTS.md` -- expected: success
- `scripts/smoke-test.sh` and `scripts/scan-image.sh` on the image -- expected: success
- Container with a data folder, an input and `examples`-like configuration with a short quiet period: a PDF, a PNG, a DOCX, an empty file, a hidden file and a truncated PDF -- expected: three documents, the other three left and counted; `docker logs` without name or path; a restart changes nothing

**Manual checks (if no CLI):**
- Browser, French and English, wide and 800 px: preview of a PDF and an image, download, skip, list, empty queue that fills by itself, network panel and console.
- Person step (hitl): the administrator scans one real document on the NAS.
