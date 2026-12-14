---
title: 'Originals, fingerprints and journal are kept as long as decided'
type: feature
ticket: 4
created: '2026-12-14'
status: in-progress
baseline_revision: 'c6764f8468e6a7d66571af45fe6b2c5c3de0af09'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: []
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
- [ ] `migrations/0007_*.sql` -- the expired state and the fingerprint index, filled from the documents
- [ ] `src/config/`, `src/cli.rs`, `src/web/config/`, `locales/` -- switch, periods, floors, confirmation in the three ways to save
- [ ] `src/store/` -- what is due, marking, deleting, with the reads of the journal that must survive
- [ ] `src/jobs/` -- the three purges after the snapshot, events, incident
- [ ] `src/intake/`, `src/routing/`, `src/web/`, `templates/`, `locales/` -- expired documents, opening an original, "kept until"
- [ ] Tests for every row of the verification table marked "Automated test"
- [ ] The documents of the Code Map; spine rules are dated

**Acceptance Criteria:**
- WHEN the clock is wrong for less than a day, by whatever distance, no original shall be deleted before its period is over.
- WHEN a purge has run, `PRAGMA foreign_key_check` shall be empty and every page shall open.
- WHEN the journal purge removed the last event of any pair or snapshot, notices, `/health` and intake shall behave as before it.

## Implementation Notes

## Plan Change Log

## Review Triage Log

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
