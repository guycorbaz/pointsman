---
title: 'An entry opens another queue'
type: feature
ticket: 1
created: '2026-12-14'
status: built
baseline_revision: 'f26489540a50c636bf330c2db810e5aa6104b92a'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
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
- [x] `migrations/` -- the moves of a document
- [x] `src/config/`, `src/web/config/`, `locales/` -- `opens` of an entry
- [x] `src/store/`, `src/routing/` -- move and way back
- [x] `src/web/`, `templates/`, `locales/` -- the entry, the document in its new queue, the way back
- [x] Tests for every row of the verification table marked "Automated test"
- [x] `docs/configuration.md`, `docs/journal.md`, `examples/pointsman.toml`, spine, `contract.yaml`, `EXPERIENCE.md`; spine rules are dated

**Acceptance Criteria:**
- WHEN a move and a routing, a discard or another move of the same document are asked at the same moment, exactly one shall happen.
- WHILE no entry opens a queue, every page and every file shall be as before.

## Implementation Notes

**Where things are.** `migrations/0008_moves.sql`; `src/store/moves.rs` (`move_document`, `send_back`, `way_back`); `src/routing/moves.rs` (both under the reservation); `src/web/moves.rs` (the two addresses, the way back of the page); `auth::Action::Move`.

**Decisions**
- An entry with a route is asked at `/documents/{id}/route`, one that opens a queue at `/documents/{id}/move`. Each refuses the other kind: a page never copies a document where it said that it moves it, nor the reverse. An entry that opens another queue than the page said does move the document there; the notice names that queue, and the way back undoes it. The buttons stay in one list, in the order of the configuration; those that open a queue send a form of their own, outside htmx.
- A routing that waits for its turn is refused as "entry gone" when its entry began to open a queue meanwhile. Without that check in `plan`, it would have had no copy to make and would have released the document.
- The way back must lead from the queue where the document is now. A document that an undo or a return put in the queue of its input, because its own is gone, therefore has none, unless an entry did open that queue for it.
- Moves in a circle are allowed and come back one after the other. The next story may rely on it.
- `state_changed_at` stays: the hold of a restored document and the periods of the retention count from it.
- A second tap on an entry or on "Send back to" leads where the first one did, also while the first holds the reservation, as soon as what it asked is done. Until then it gets the busy text. Any other old page gets "Nothing was changed" and the document where it is now.
- A held document moves without a question, since nothing is copied; it stays held.

**Differences from the design notes**
- The journal events also have `move_id` and `entry_label`. The spine (AD-6) asks for the label, and the id pairs a return with its move.
- New codes `entry.both`, `entry.neither` and `entry.opens_own_queue`. An entry without `route` was `key.missing` before; it is `entry.neither` now, at the same place. An unknown queue stays `ref.queue`.
- The form has three fields: `does` (no key of the file), `route[n].copy` and `opens`. What is filled in beside the choice is written too, so that the validator refuses it at its field; the script hides and disables the part that does not count.

**Triage time.** Nothing is counted at a move. The claim goes along with its start, so the routing counts once, from the opening of the document in the first queue to the choice that routed it. When the claim ran out or was released by "Skip" between two choices, the count starts at the next opening, as before this story.

**The next document (E04-REQ-12).** `store::go_on_after` follows the open moves of the document from its queue back to the one where it started, and takes the first that offers a document, in the order of "Skip". Queues that are gone or that the person may not use are passed over; with nothing waiting, the page is the one where the document started. The configuration is read at that moment, not at the choice: the routing may have lasted. The result is told there by the address, as before. A routing that ends on a page without scripts now goes there too, with its result; before, the refresh of that page led to the queue without it. Loading the page of a routed document again leads to its own queue while that has a document, as before, and goes on in the same way when it has none: htmx keeps the address of the routed document. "Skip" stays in the queue of its page.

**After the independent review**
1. A routing asked from an old page says "Nothing was changed: the document or the configuration changed meanwhile" when its entry exists, but in another queue than the document or opening a queue; also when the choice waited for the executor. "No longer in the configuration" is for an entry that is not there.
2. and 3. The second of two taps, see above. `is_sent_back` asks that the move was taken back and that the document is where that put it.
4. The form of "Skip" sends the queue of its page. The claim is freed in the same transaction that checks that the document is still there. A queue that does not exist gives the page "not found"; the queue of the document itself is always accepted, as it can be skipped without a usable configuration.
5. An empty queue says how documents come to it: from an input, by an entry that opens it, or not at all.
6. `firstrun-help`, the advice of `help-entry-queue` and the contract are corrected. The form cannot give `entry.neither`: an entry without any choice says that the copy of its first step is empty, and the test checks that message.

**For a later reader**
- `contract.yaml` still reserves `[[option_list]]`, and AD-6 names it; the second story settles that.
- The tests need a queue that a person sees as another one: `QUEUES` in `src/routing/tests/moves.rs` and in `src/web/tests/moves.rs`.

## Plan Change Log

## Review Triage Log

One context-free quick review, 2026-12-14, with no unsafe behaviour found. Counts: 6 patched, 0 rejected, 0 deferred.

| # | Severity | Finding | Verdict |
|---|---|---|---|
| 1 | medium | An old page that chooses a routing entry after a move is told that the entry is gone and the document still there | patch |
| 2 | low | The second tap on "Send back" says that nothing was changed | patch |
| 3 | low | The same for a second tap during the first one | patch: success once the move is done |
| 4 | low | "Skip" on an old page leads into the other queue and frees the claim | patch |
| 5 | low | An empty queue without an input announces new files | patch |
| 6 | low | Three texts no longer true | patch |

E04-REQ-12 was added after the build: without it, a person lands on an empty queue after each document of an opened queue.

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
