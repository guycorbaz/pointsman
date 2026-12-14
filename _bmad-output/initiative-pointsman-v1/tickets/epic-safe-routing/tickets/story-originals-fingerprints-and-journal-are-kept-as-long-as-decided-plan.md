---
title: 'Originals, fingerprints and journal are kept as long as decided'
type: feature
ticket: 4
created: '2026-12-14'
status: built
baseline_revision: '3fa85ad23b1120d5a4b1e05e073f6bd17decff14'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/tickets/story-originals-fingerprints-and-journal-are-kept-as-long-as-decided.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-41 to 59, 67, 68, 74 (OKR-2); INV-3, INV-10. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** Pointsman keeps every document, fingerprint and event for ever. Personal documents pile up, and nobody decided how long they stay.

**Approach:** Three periods in the configuration and one switch, off by default. After the nightly snapshot, three purges in a row delete what is past its period and that nothing open still needs.

## Boundaries & Constraints

**Always:**
- With the switch off, nothing is deleted, whatever the periods.
- The document is marked expired, in a committed transaction that checks every condition again, before its file is deleted. A file is deleted only by the id of an expired document. The next purge deletes the files of expired documents that a stop left.
- A doubt keeps: an unreadable time, a time in the future, an unknown state, an open step, a ticket or a reservation.
- The purge takes the same reservation as an undo, a return and a discard, so that neither runs during the other.
- An expired document cannot be undone, returned or opened; each way in says so plainly. Its fingerprint still holds a duplicate.
- A purge works in small transactions and stops soon when the process stops. Reading pages and intake go on meanwhile.
- The migration keeps every row, index and reference, and is proven on a database of each earlier version.
- Settings ship with help and messages in English and French, in both forms. Logs and events carry ids and numbers, never names or paths.

**Never:**
- Deleting anything at a destination, in an input or in a snapshot folder other than by its rotation.
- A purge at the start, or at the moment when a configuration is saved.
- A change of migrations 0001 to 0006.

</frozen-after-approval>

## Code Map

- `src/jobs/mod.rs` (`try_tick`, `due`, test clock), `src/jobs/snapshot.rs` (`DocumentMissing` when a file is gone: expired documents need no file), `src/store/snapshot.rs` (`copy_database` lists the files, `hold_after_restore`).
- `src/store/documents.rs` -- states, `take_document` (choice of `duplicate_of`), `EARLIER_DOCUMENTS`, `Place`; `src/store/{discards,undos,routings,history,incidents,journal}.rs`; `documents_needing`.
- `migrations/0005_discards.sql` -- model for rebuilding `documents` with one more state; every `REFERENCES` in `migrations/`.
- `src/store/migrations.rs` -- foreign keys are checked before each commit.
- `src/routing/{undo,discard}.rs` -- `Desk::reserve`, refusals; `src/web/{routing,discard,undo,file,queue}.rs`, `templates/{history,routing,discard}.html` -- the constant of 90 days, "kept until", the address of the file.
- `src/config/*`, `src/cli.rs`, `src/web/config/` (settings form, import preview and its confirmation), `locales/*/{configurator,help,config}.ftl`.
- `src/intake/` -- the reappearing file (E02-REQ-98) and the duplicate.
- Reads of the journal that a purge could break: `snapshot_history` (last good snapshot, beginning), `record_transition` (the last event of a pair), `told_outcomes`, the hold after a restore, `is_restored_since`.
- Documents: `docs/{configuration,journal,backup-and-restore}.md`, spine AD-5, AD-7, AD-10, AD-13, AD-36, `contract.yaml`, `EXPERIENCE.md`.

## Tasks & Acceptance

**Execution:**
- [x] `migrations/0007_*.sql` -- the expired state and the fingerprint index, filled from the documents
- [x] `src/config/`, `src/cli.rs`, `src/web/config/`, `locales/` -- switch, periods, floors, confirmation in the three ways to save
- [x] `src/store/` -- what is due, marking, deleting, with the reads of the journal that must survive
- [x] `src/jobs/` -- the three purges after the snapshot, events, incident
- [x] `src/intake/`, `src/routing/`, `src/web/`, `templates/`, `locales/` -- expired documents, opening an original, "kept until"
- [x] Tests for every row of the verification table marked "Automated test"
- [x] The documents of the Code Map; spine rules are dated

**Acceptance Criteria:**
- WHEN the clock is wrong for less than a day, by whatever distance, no original shall be deleted before its period is over.
- WHEN a purge has run, `PRAGMA foreign_key_check` shall be empty and every page shall open.
- WHEN the journal purge removed the last event of any pair or snapshot, notices, `/health` and intake shall behave as before it.

## Implementation Notes

- **Clock, instead of "two days after the last look".** That rule lets a clock through that is wrong from the start, or by less than two days, so it misses the first acceptance criterion. `src/jobs/clock.rs` believes the clock once it ran evenly (within a minute) for 24 hours with the time that the process runs. Until then, the last time found right counts, plus what the process ran since, never beyond the clock. `meta` keeps that time (`clock_confirmed`, about once an hour, also while the purges are off).
- Consequences: the first purge needs a process that ran 24 hours, and an installation that always restarts sooner never gets one. A clock that stays wrong and even for more than a day is believed. A trial must wait 24 hours or write `clock_confirmed`.
- The time in the id of its event (`routing.done`, `document.discarded`) also bounds the period of an original: ids never go back. This covers the documents of earlier versions; the notes on the review below tell the rest.
- `expired` was already among the states that the migrations allow: `documents` is not built again. How a document ended is read from its routings and its discards, not from a new column.
- `activate_revision` refuses a configuration that deletes earlier (`ActivationError::Unconfirmed`), and `activate_confirmed` takes it. So no way to save can forget the question. The count is made for the next night, not for now.
- The confirmation replaces the form, with its fields hidden: the configurator had no confirmation to reuse. "Cancel" goes back to the saved values.
- The order within a night: the state in its transaction under the reservation of the desk, then the files of every expired document, then the folder synced. A failed sync keeps the documents in the history that night: once a document is forgotten, nothing leads to its file.
- Intake relies on an original without a reservation of the desk, which would refuse a person's click. `Store::rely_on_original` marks the document under the lock of the database, and `expire_original` looks at the mark under the same lock.
- The first event of the journal stays for ever: `/health` measures from it when no snapshot succeeded yet.
- A held duplicate whose earlier document left the history has `duplicate_of` empty, also in its events; its page tells when the content was last seen.
- The purges end early when another revision becomes active meanwhile. The next night uses the new one.
- A purge that stops halfway or fails still journals what it deleted. Only a night without any failure closes the incident.

Four findings of the review, and what was done:

1. **A document that ended while the clock was behind went minutes after its correction.** `remember()` writes the beginning of the periods: the latest of the clock, `clock_confirmed` and the time in the last event id. It goes into `documents.state_changed_at`, not only into `last_at` of the fingerprint: the fingerprint is shared by documents with the same content, and an undo leaves it. Expiring a document no longer changes `state_changed_at`, so the history counts from it too. An event goes only when its `at` and the time in its id are both past the period. When the clock is more than a minute behind the last time found right, nothing is believed until the next steady day.
   - **Rule for times far in the future.** While the clock is not found right, a later time keeps. Once it is, the first purge sets a later `state_changed_at` or `last_at` to that night, so a full period begins then, and logs how many. An id later than the present then tells nothing. An event dated later stays until its date, with the history of its document: `at` is never changed.
2. **The confirmed time never went back.** It now does, but only by a clock that ran evenly for 24 hours. A clock behind for less time lowers nothing.
3. **A fingerprint could go with its original.** `retention.fingerprints_shorter` refuses a `fingerprint_days` that is not longer than `retention_days`, with the purges on or off, in the form, the import and the command.
4. **Two tests checked less than they said.** An undo is now tried in the middle of the purge, after the document expired (refused) and just before (it wins, the original stays). A restore from the snapshot taken before the purge has its own test.

What stays open: a clock that is wrong but even for more than a day is still believed. A clock that is behind after a long stop hides at most the time since the last confirmed one or the last event: the periods of what ends then are shorter by that much. An original that was kept much longer than its period, for example because the purges were off, can still go in the same night as its fingerprint.

## Plan Change Log

## Review Triage Log

One context-free quick review, 2026-12-14. Counts: 4 patched, 0 rejected, 0 deferred.

| # | Severity | Finding | Verdict |
|---|---|---|---|
| 1 | high | A document that ended while the clock was behind lost its original, fingerprint and history minutes after the correction | patch: periods never begin before the clock last found right or the last event; a clock that is behind purges nothing |
| 2 | medium | After a long fault ahead, the confirmed clock never went down, and the guard stayed weak | patch: it follows the clock down after 24 even hours |
| 3 | medium | With a fingerprint period not longer than that of the originals, a source still in the inbox came back without a hold | patch: refused by the validation |
| 4 | low | Two tests checked less than they said | patch: both strengthened, and a restore from before the purge is tested |

Accepted limits: a clock that is wrong but even for more than a day is believed; an original kept far beyond its period, because the purges were off, can go in the same night as its fingerprint.

## Design Notes

**Settings.** `[store] purge` (boolean, default false), `[store] retention_days` (90), `[store] fingerprint_days` (365), `[journal] retention_days` (365). Each period 7 to 36500; the journal at least `store.retention_days`. The existing canonical forms and revisions stay valid.

**Confirmation.** Needed when the new configuration purges sooner than the active one: the switch goes on, or a period gets shorter while it is on. It tells how many originals the next purge would delete. Form and browser import ask on a page; the command asks for a flag and tells the number otherwise. Use the confirmation that the configurator already has for other warnings, if there is one.

**Originals.** The period counts from the end of the latest routing, or from the discard, not from a later look at a copy. State `expired` of the document needs to keep how it ended (routed or discarded) for the history. Order: reserve, mark in one transaction, delete the file, sync the folder.

**Fingerprints.** AD-13 asks for an index of its own, with the time of the last routing or discard. The duplicate rule reads it. A document that waits or that has its original counts by itself (E03-REQ-50). When the earlier document is gone from the history, the hold says only when the same content was seen.

**Journal.** Events about a document go together, when the latest one is past the period and nothing is open (state, original, incident, undo, uncertain step). Then the rows of the document go too, in an order that the references allow; `duplicate_of` of others becomes empty. Events without document go by their own age, except the last one of each kind that the code reads back. Revisions stay.

**History.** "Original kept until <date>" with the switch on; "Original kept" with it off; "Original expired". The date is the earliest purge, not a promise of the hour. Opening and downloading use the existing handler of a document's file with its safety headers.

**Purge events.** `purge.done` {kind: originals|fingerprints|journal, removed: n}, also for zero only when something was due. Incident `purge_failed`.

**Night.** The purges run once per night after the snapshot's turn, at the same time of day when the snapshot is off. A purge missed while Pointsman was stopped waits for the next night. Against a clock that jumps: a night whose date is more than two days after the last look at the clock that the process or the database knows purges nothing; the next normal night does.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row
- `make -C docs/manual check` -- expected: clean

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: settings with both confirmations, history and detail pages of kept and expired documents.
