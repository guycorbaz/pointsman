---
title: 'A wrong routing is undone from the history'
type: feature
ticket: 1
created: '2026-12-13'
status: built
baseline_revision: 'f10abe9370c40009ea6cee98b907c9710c41dd7d'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/tickets/story-a-wrong-routing-is-undone-from-the-history.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-01 to 21, 60 to 62, 70 to 73 (OKR-3 on 12); INV-1, INV-2, INV-3, INV-8, INV-9, INV-11. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** A document sent with the wrong entry cannot be taken back: its history is read-only, and nothing tracks the copies that stay downstream.

**Approach:** From the history, a person undoes the latest completed routing of a document: Pointsman checks the destinations, removes the copies it may remove, returns the document to its queue, and opens an incident for each copy that stays. A person settles each incident as "removed there" or "kept there".

## Boundaries & Constraints

**Always:**
- Write ahead: an undo is recorded as running before it touches a file, and each removal goes through the existing write-ahead removal. A stop at any point loses no original and no file, and a person can start the undo again.
- Pointsman deletes only its own unchanged copies, with the deletion setting of the destination or a person's choice. An explicit "leave" wins over a destination that allows deletion.
- The document stays `routed` until the undo ends; one transaction then marks the routing `undone`, puts the document in its queue, opens and closes incidents, and writes the journal.
- INV-11: no application name in code or texts. What is said and done depends only on the settings of the destination (`consumer`, `allow_delete`).
- Undo and settling are person-only and go through `auth::may` with the queue of the routing or document.
- Every new text exists in English and French, plain and short, in the tone of the existing files ("envoi" for routing, "file" for queue). Logs carry ids, never names or paths.

**Never:**
- Discarding a document (3.2); incidents for failed routings, snapshots and copies not taken, or a delay setting (3.3); any purge (3.4).
- A probe file in a destination; resuming an undo by itself at start; a new document state; a change of migrations 0001 to 0003.

</frozen-after-approval>

## Code Map

- `src/routing/mod.rs` -- `Desk::remove_copy` with `Reserved`/`state.removing` is the model: the undo runs on the thread of the page, one at a time per document, with one total deadline (`timing.page`). `Executor::recover` is called by `main` at start and by `tick` after an in-process failure. `find`, `place`.
- `src/routing/tools.rs` -- `remove_copy` (returns `Removal`), `look_at`, `settle_open`, `run`. `Left` copies are refused today.
- `src/routing/fs.rs` -- `check(files, &Place, staging)` gives a `Refusal`; `look` is read-only.
- `src/routing/recovery.rs` -- start-up recovery of routings.
- `src/store/routings.rs` -- `states!`, `Delivered`/`COPY`, `delivered`, `left_out`, `plan`, `end_routing`, `leave_copy`, `change` (only from `present`), `settle`, `documents_needing` (protects configuration objects still needed).
- `src/store/history.rs` -- `COLUMNS`, `Routing`, `Detail`; `routings.state` already accepts `undone` in migration 0003.
- `src/store/migrations.rs`, `migrations/` -- add `0004_undos_incidents.sql`.
- `src/web/routing.rs` (history, routing page, `go_to`, `RemovalForm` pattern), `src/web/banner.rs`, `src/web/condition.rs` (`partial`, `left_out`), `src/web/page.rs` (`Context`, loaded for every page), `src/web/mod.rs` (routes, `same_origin_only`), `src/auth/mod.rs`.
- `templates/layout.html`, `history.html`, `routing.html`; `locales/{en,fr}/`; a test checks that both languages have the same keys.
- Tests to extend: `src/routing/tests.rs` (`World`, `Fake` with faults per operation), `src/store/tests.rs`, `src/web/tests.rs`, `src/web/tests/routing.rs`.
- Documents to update: `docs/journal.md`, `docs/destination-contract.md`, `docs/configuration.md` line 198, the spine `_bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md`.

## Tasks & Acceptance

**Execution:**
- [x] `migrations/0004_undos_incidents.sql`, `src/store/` -- tables `undos` and `incidents`; new module for both (`undos.rs`, `incidents.rs`) -- write-ahead record and the list of what a person must correct.
- [x] `src/store/routings.rs`, `src/routing/tools.rs` -- a `left` copy can be looked at and removed again; a reported copy needs no second decision; a routing that ends opens and closes incidents -- shared rules.
- [x] `src/routing/` -- preview and undo on the `Desk`, recovery of undos at start only -- the operation itself.
- [x] `src/auth/`, `src/web/`, `templates/`, `locales/`, `assets/` -- undo link, confirmation page, result, incident page with settling, counter in the navigation, "History" -- the journey.
- [x] Tests for every row of the story's verification table that is marked "Automated test" or "Fault test", in the test modules above.
- [x] Documents listed in the Code Map; in the spine, amend AD-11, AD-12, AD-18, AD-35 and AD-38 with dated rules that match what is built.

**Acceptance Criteria:**
- WHEN Pointsman stops at any file operation or store write of an undo, the next start shall leave the original in place, every file either at its name or deleted as demanded, the undo incomplete with one open incident, and a second undo shall end.
- WHILE an undo runs on one document, the routings of other documents shall go on, and a failure in the executor shall not end that undo.
- WHEN a database of version 0.5.0 is opened, the migration shall keep every routing, and its latest completed routings shall offer the undo.
- WHEN a page is shown in either language, no text shall be missing and no name of a receiving application shall come from the code.

## Implementation Notes

- `undos` has one column more than the design notes: `destinations`, the configured destinations that held a copy when the undo began. Only these are protected from a change of the configuration while the undo is unfinished, so a destination that was already removed does not block a later import.
- `incidents.document_id` and `incidents.routing_id` may be null, for the kinds of story 3.3 that concern no document.
- An undo is also refused while the active configuration is invalid.
- `routing.undone` also tells the copies that an earlier, incomplete undo of the same routing removed.
- "Delivers only the missing copies" now shows only for an entry that counts on at least one delivered copy; otherwise it would show on every document whose copies were all removed by an undo.

## Plan Change Log

## Review Triage Log

Quick review of 2026-12-13, one fresh reviewer, six findings. Each one was checked in the code.

| # | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|
| 1 | An undo ends while a removal is open, and the document cannot be routed | high | `find_copy` returned `Unconfigured` before it looked at the step; `Executor::settle` then finds the step and answers `Uncertain` for every entry | patch |
| 2 | The destination of a `left` copy with an open removal can leave the configuration | medium | `documents_needing` read `present` copies and `uncertain` steps only; `remove_copy` now also takes `left` copies | patch |
| 3 | A confirmed undo removes a copy that the page said would stay | high | Only `Asks` without a choice led back to the confirmation; `(Removable, None)` removed | patch |
| 4 | An undo deletes the file that another routed document counts on | high | `remove_copy` looked only at `already_present` of its own row | patch; the copy stays, is said to be shared, and opens its incident like any copy that stays. A duplicate that finds the file between this check and the removal is deferred |
| 5 | An undone document counts as partly delivered in the overview and the navigation | medium | `Store::waiting` did not look at the undone routing | patch, with 6 |
| 6 | After a refused attempt, an undone document says "Partly delivered" again | medium | `conditions` and `badge` read the outcome of the latest routing only | patch, with 5 |

## Design Notes

**Tables.** `undos`: id, routing_id, document_id, queue_id (where the document returns), state `running | done | incomplete`, reason and destination of an incomplete one, actor, started_at, ended_at; one running per document. `incidents`: id, kind (no CHECK, 3.3 adds kinds), document_id, routing_id, copy_id and destination_id when about a copy, opened_at, closed_at, closing actor, answer (`removed_there | kept_there`, NULL when Pointsman closed it). Kinds here: `correction_needed`, `undo_incomplete`. At most one open per copy and kind, or per document and kind without a copy.

**One incident per copy.** Opening does nothing when the same copy and kind has an open incident or one that a person answered (REQ-61). One that Pointsman closed by itself does not count.

**Undo, in order.** Take the reservation of the document (busy when it has a ticket or a removal) → settle its steps left `removing` → `fs::check` each destination that holds a copy not `removed`; any refusal, hang or unknown result refuses the undo, names the destination, and writes nothing → record the undo as running, with the revision check that `begin_routing` uses → treat each copy → end. A `running` undo found while holding the reservation is stale: close it as incomplete and go on.
- Destination gone from the configuration, or now pointing to another folder while the old one is missing: no check; the copy is left.
- Removal allowed or chosen: `Tools::remove_copy`. `Removed` → removed; `Gone`, `Changed` → left as such; `NotOurs` → already there; `Failed` → stop, mark the undo incomplete with that destination and open `undo_incomplete`; the document stays `routed`.
- Leave: look, record gone or changed, else `left`.
- Every copy still downstream and not `already_present` opens `correction_needed`.
- A copy that needs a choice and has none (the settings or the file changed since the page) → back to the confirmation, nothing written.

**Return.** The queue of the routing, else the queue of the document's input, else refuse. `documents_needing` also protects the queue and the destinations of a `running` or `incomplete` undo.

**Recovery.** At start, after the routings: settle the `removing` steps, close each `running` undo as incomplete, open its incident (actor `system:startup`). `tick` must not do this: an undo may be running on a page's thread. After a store error in the page, the same closing is tried at once; a later undo copes with what stays `running`.

**Settling** runs under the same reservation: `removed there` sets the copy to `removed` (spine AD-35 widens: "Pointsman deleted it, or a person said it is no longer there"), so a later routing delivers again; `kept there` changes no copy. The form warns that Pointsman cannot check the answer. An incident already closed, or a document being routed, gives a notice and changes nothing.

**Routings and incidents.** When a routing ends `done`: skipped copies close their open `correction_needed` (REQ-72); a copy left out by the route opens one when the person left it, and also when it was already gone or changed, unless already there. `left_out` ignores a copy that has any incident, so the person is not asked twice. Removing a copy closes its incidents (REQ-62).

**Journal.** `routing.undone` {undo_id, queue_id, copies:[{copy_id, destination_id, final_name, outcome}]}, `routing.undo_incomplete`, `incident.opened`, `incident.resolved` {incident_id, kind, copy_id, destination_id, answer}.

**Pages.** History rows and the routing page show "Undo" on the eligible routing only. `GET /routings/{id}/undo` looks at each copy without writing and shows one line per copy in the words of its consumer behaviour; radios "Leave it" (checked) and "Remove it" only where a choice exists; a refusal shows no form. `POST` with the choices and `confirm=yes`, then redirect to `/routings/{id}`, which shows each outcome and a link to the document, or "Start again" for an incomplete undo. `GET /incidents`, `POST /incidents/{id}/settle`; a nav link "Incidents" with a badge when some are open, limited to the queues the person may see. The document page of an undone document says so, instead of "copies missing". Reuse the table, box, badge, confirm and button styles; everything works without JavaScript.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row
