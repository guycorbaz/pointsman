---
title: 'An entry opens another queue'
type: feature
ticket: 1
created: '2026-12-14'
status: ready-for-dev
baseline_revision: ''
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-dynamic-queues/tickets/story-an-entry-opens-another-queue.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-01 to 11 (OKR-3); INV-4, INV-11. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** Every entry ends in a routing. With many possible destinations, one queue would need one entry for each.

**Approach:** An entry may open a queue instead of following a route. Choosing it moves the document there in one transaction, and the person goes on with it.

## Boundaries & Constraints

**Always:**
- A move changes the queue of the document and nothing else about it: state, hold, copies and time of arrival stay.
- A move takes the same reservation as an undo, and is for persons only, with the rights on both queues through `auth::may`.
- The migration keeps every row, index and reference.
- Settings and texts ship in English and French, with help, in both forms. No application name. Logs carry ids, never names or paths.

**Never:**
- A move by itself, a condition, a routing without a person, a change of earlier migrations.
- Folders to choose (4.2).

</frozen-after-approval>

## Code Map

- `src/config/{mod,validate,canonical,form,draft}.rs` -- `Entry.route`, the checks of an entry, unresolved references, "queue without entry", "input without entry"; `src/web/config/` -- form of an entry, sections, removal rules.
- `src/store/routings.rs` -- `entry_of`, `destinations`, `plan`; `count_triage`; `src/store/documents.rs` -- `documents_needing`, claims; `src/store/{undos,discards}.rs` -- the queue to return to; `hold_after_restore`.
- `src/routing/mod.rs` -- `Desk::submit`, `reserve`; `src/web/{queue,routing}.rs`, `templates/queue.html` -- entries, "Delivers only the missing copies", banner, skip; overview and badges count by queue.

## Tasks & Acceptance

**Execution:**
- [ ] `migrations/` -- the moves of a document
- [ ] `src/config/`, `src/web/config/`, `locales/` -- `opens` of an entry
- [ ] `src/store/`, `src/routing/` -- move and way back
- [ ] `src/web/`, `templates/`, `locales/` -- the entry, the document in its new queue, the way back
- [ ] Tests for every row of the verification table marked "Automated test"
- [ ] `docs/configuration.md`, `docs/journal.md`, `examples/pointsman.toml`, spine, `contract.yaml`, `EXPERIENCE.md`; spine rules are dated

**Acceptance Criteria:**
- WHEN a move and a routing, a discard or another move of the same document are asked at the same moment, exactly one shall happen.
- WHILE no entry opens a queue, every page and every file shall be as before.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

**Setting.** `[[entry]] opens = "<queue id>"` beside `route`; exactly one of them. The configurator asks first what the entry does: "Copy the document" or "Open another queue", and shows both groups without scripts. The "at least one copy" rule concerns routes only.

**Moves.** Table `moves`: id, document, from queue, to queue, entry id, actor, moved_at, returned_at and actor. The way back is the latest move not returned whose `to` is the present queue; sending back marks it. The journal has `document.moved` {from_queue_id, to_queue_id, entry_id} and `document.sent_back`. The journal purge of 3.4 takes the rows of a document with it.

**Undo and return.** Both put the document in the queue it left, as today; its open moves are still there, so the way back works.

**Triage time.** It ends with the first choice of a person as today if that is what is measured; do not count a document twice. Say in the notes what the count means after a move.

**Page.** After a move: `303` to the document in its new queue, with a line "Now in <queue>" and "Send back to <queue>". The entry shows its label and description like the others, with an arrow and the words "opens <queue>". The claim goes along.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row
- `make -C docs/manual check` -- expected: clean

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: the entry, two moves in a row, the way back, the form of an entry.
