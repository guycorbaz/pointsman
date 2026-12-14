---
title: 'A document dropped by mistake is discarded and can come back'
type: feature
ticket: 2
created: '2026-12-13'
status: built
baseline_revision: '93a40cc8827c2c07e3558784a50743ac22e7777d'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/tickets/story-a-document-dropped-by-mistake-is-discarded-and-can-come-back.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-22 to 29, 63 to 66, and 03, 04, 12 for a discard (OKR-3 on 12, 28); INV-3, INV-8, INV-11. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** A document that should never have entered a queue stays there for ever: it can only be skipped or sent somewhere.

**Approach:** A person discards a waiting or held document after a confirmation. It leaves its queue, its original is kept, and the history offers to return it. Copies that it already has are treated as by an undo.

## Boundaries & Constraints

**Always:**
- The original file of a discarded document stays in place, unchanged. Nothing deletes it in this story.
- A discard changes the document in one transaction, after the removals of copies. A stop before it leaves the document in its queue, with the removals that happened recorded by the existing write-ahead removal.
- Pointsman deletes only its own unchanged copies, with the deletion setting of the destination or a person's choice, and only when the confirmation told so.
- Discard and return are for persons only, through `auth::may` with the queue of the document.
- The migration keeps every row, index and reference, and is proven on a database of each earlier version.
- Every new text exists in English and French, plain and short; "discard" / "écarter". INV-11: no application name. Logs carry ids, never names or paths.

**Never:**
- Incidents for failed routings, snapshots or copies not taken (3.3). Purge, retention setting, opening the original from the history (3.4). Roles (E06).
- A discard by one tap, several documents at once, a configured "trash" entry, a change of migrations 0001 to 0004.

</frozen-after-approval>

## Code Map

- `migrations/`, `src/store/migrations.rs`, `open_database` in `src/store/mod.rs` -- `foreign_keys` is on before the migrations run; `PRAGMA foreign_keys` has no effect inside a transaction.
- `src/store/documents.rs` -- `IN_QUEUE`, `COLUMNS` (the hold after a restore finds its event by `at = state_changed_at`: a return breaks that), `Duplicate`, `take_document` (choice of `duplicate_of`), `Place::Left`, `EARLIER_DOCUMENTS` (no condition on the state: REQ-66 holds already, add the test).
- `src/store/undos.rs` -- model of the module and of `end_undo`; `src/store/incidents.rs` -- `open`; `src/store/routings.rs` -- `leave_copy`, `delivered`, `set_document`, `documents_needing` (a discarded document protects nothing).
- `src/routing/undo.rs` -- `Desk::undo`, `survey`, `find_copy`, `take_back`, `leave`, `queue_of`, `UndoRefusal`, `Found`: share these with the discard instead of copying them. `Desk::reserve` in `mod.rs`.
- `src/store/history.rs` -- `routings(before, limit)`: pages by `(started_at, id)`.
- `src/web/undo.rs`, `templates/undo.html` -- confirmation page with copies; the copy lines and the refusal are the same for a discard. `src/web/routing.rs` -- `go_to`, `after`, `history`, `row`. `src/web/queue.rs` -- `View`, `told`, `show_document`, `skip`. `src/web/condition.rs` -- `duplicate_condition`, `waits_in`. `templates/{queue,history}.html`, `locales/{en,fr}/`.
- Tests: `src/store/tests.rs`, `src/routing/tests/undo.rs` (`World`, `Fake`), `src/web/tests/undo.rs`, `src/intake/tests.rs`, `src/jobs` for a snapshot and a restore with a discarded document.
- Documents: `docs/journal.md`, `docs/configuration.md` (what protects a queue), `docs/backup-and-restore.md` if it tells the states, spine AD-7, AD-10 (state, diagram), AD-13, AD-38 and the open questions on trash, `contract.yaml` (`document.trashed` reserved name), `EXPERIENCE.md` (dated note at the reserved "Trash" row).

## Tasks & Acceptance

**Execution:**
- [x] `migrations/0005_discards.sql`, `src/store/migrations.rs`, `src/store/mod.rs` -- state `discarded` in `documents`, table `discards`
- [x] `src/store/discards.rs`, `documents.rs`, `history.rs` -- discard, return, reading, history with both kinds of rows
- [x] `src/routing/` -- share the survey and the treatment of the copies; discard and return on the `Desk`
- [x] `src/auth/`, `src/web/`, `templates/`, `locales/`, `assets/` -- button, confirmation, page of a discard, history rows, condition of a duplicate, notices
- [x] Tests for every row of the verification table marked "Automated test"
- [x] The documents of the Code Map; spine rules are dated

**Acceptance Criteria:**
- WHEN Pointsman stops at any file operation or store write of a discard, the next start shall leave the original in place and the document either waiting in its queue or discarded.
- WHEN a database of version 4 with documents in every state, claims, copies, undos and incidents is opened, every row shall be unchanged, `PRAGMA foreign_key_check` shall be empty and the indexes of `documents` shall be the same.
- IF a migration fails, THEN the database shall stay at its earlier version, and Pointsman shall say so and not start.
- WHILE a document is discarded, it shall count in no queue, no overview and no badge, and its queue may be removed from the configuration.

## Implementation Notes

- The survey and the treatment of copies are in `src/routing/copies.rs`, shared by `undo.rs` and `discard.rs`; the confirmation page of both is `src/web/take_back.rs` with `templates/take_back.html`, in place of `undo.html`.
- A document held as a duplicate of a discarded one names a routed document with the same content instead, as soon as there is one. This is computed when it is read; `duplicate_of` does not change.
- A discard is also refused while a step of an earlier routing is uncertain: its copy may still arrive.
- The texts of `allow_delete` (help, warning) now name the discard.
- A removal that fails is tested on the `Desk`, not through the web page.

## Plan Change Log

## Review Triage Log

Quick review of 2026-12-14, one fresh reviewer, five findings. Each one was checked in the code; all patched.

| # | Finding | Verdict | Evidence |
|---|---|---|---|
| 1 | A document returned after a restore comes back without a hold, although it may have been routed (INV-3) | high | `hold_after_restore` marks `queued` documents only, and the return did not look at `system.restored` |
| 2 | A returned document can block every later revision | medium | A `present` copy at a destination that the active revision lacks counted as needed; also possible after an undo |
| 3 | Copies that a failed first attempt removed are not told (E03-REQ-12) | medium | Outcomes were compared with the start of the current attempt |
| 4 | The confirmation does not show a copy whose arrival is uncertain, and then refuses | low | The survey read the copies, not the open steps |
| 5 | Design documents still give the "trash entry" as current | low | `DESIGN.md`, `EXPERIENCE.md`, `arch-epic-first-switch.md`: dated notes |

## Design Notes

**Migration.** SQLite cannot change a CHECK: rebuild `documents` (create `documents_new` with the same columns, constraints and comments plus `discarded`, copy, drop, rename, create the five indexes again). With foreign keys on, the drop would cascade into `claims` and fail on the others: switch them on only after the migrations, and run `foreign_key_check` before the commit of each migration.

**`discards`:** id (UUIDv7), document_id, queue_id, held_reason (the hold it had, NULL without), actor, discarded_at, returned_at, returned actor, returned_queue_id. One open per document (unique index where `returned_at IS NULL`). `duplicate_of` stays on the document. Outcomes of the copies are in the journal event, read as `last_undo` does.

**Discard, in order.** Reserve the document (busy when it has a ticket or another demand) → it must be `queued` or `held`, else out of date → settle its open removals → survey its copies (same obstacles and refusals as an undo; the queue does not matter) → undecided copies lead back to the confirmation → treat the copies → one transaction: insert into `discards`, state `discarded`, held_reason NULL, delete the claim, leave or open incidents as `end_undo` does, journal. A failed removal ends the demand: nothing discarded, the destination named, no incident. A document without copies asks nothing of the destinations, also when the active configuration is invalid.

**Return.** Reserve → the discard must be open → queue: the one of the discard, else the one of its input, else refuse (`queue_of`) → check the revision as `begin_undo` does → one transaction. State: held with the reason it had; else held as `duplicate` of another document with this fingerprint whose routing ended after the discard and that is `routed` or `routing`; else `queued`. For a hold after a restore, the time shown is the one of the latest `system.restored` at or before the hold began: keep that working after a return.

**Duplicates.** `take_document` prefers the latest document that is not discarded. `Duplicate` tells whether the earlier one is discarded: "The same content was discarded on <time> by <person>", with a link to that discard.

**Journal.** `document.discarded` {discard_id, queue_id, held_reason, copies:[…as routing.undone…]}; `document.returned` {discard_id, queue_id, state, held_reason, duplicate_of}.

**Pages.** Beside "Skip", a plain button-link "Discard…" to `GET /documents/{id}/discard`: names the file, says that nothing is sent, that the document can come back from the history, and that the original is kept for at least 90 days (one constant, until 3.4); then the copies, as for an undo. `POST` with `confirm=yes`, then the next document of the queue with a notice "<file> discarded" and the link to its discard. `GET /discards/{id}`: file, person, time, outcomes of the copies, kept "at least until" the date, and the button "Return to its queue" (`POST /discards/{id}/return`, no confirmation: it can be discarded again), then the document in its queue with a notice. Returned: who, when, link to the document. `/documents/{id}` of a discarded document leads to its open discard. History: one list, newest first, entry column "Discarded", action "Return to its queue…" leading to the page of the discard; `before` accepts the id of either kind. Everything works without a script.

**Reuse.** One template for the copy lines and the refusal of undo and discard. Words that say "routing" or "undo" get a discard version.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: discard, return, history, duplicate of a discarded document.
