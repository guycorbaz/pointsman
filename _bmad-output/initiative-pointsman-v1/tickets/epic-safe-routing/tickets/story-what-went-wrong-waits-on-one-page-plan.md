---
title: 'What went wrong waits on one page'
type: feature
ticket: 3
created: '2026-12-14'
status: built
baseline_revision: 'f468cb33883fa964e8a50287775dd2329885c28f'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/tickets/story-what-went-wrong-waits-on-one-page.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-30 to 40, 69 (OKR-2); INV-8, INV-9, INV-11. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** A routing that failed, a copy that nobody took and a snapshot that failed show at the moment they happen, or not at all. Somebody who comes later does not see them.

**Approach:** Each of them opens an incident in the transaction that records it, and closes it in the one that records its end. A new background task looks at the copies of the destinations that have a delay.

## Boundaries & Constraints

**Always:**
- At most one incident is open per kind and subject: the document, the copy, or Pointsman itself for a snapshot.
- Pointsman closes what it can check, with no answer and the actor of that change.
- Nothing known about a copy, nothing changed: a missing marker, a missing folder, an error or no answer leaves copy and incident as they are.
- The look at the copies uses the deadlines of `Tools::run`, and runs on a task of its own, so that a hanging destination delays neither the snapshot nor the executor. It never starts a second operation at a destination while an abandoned one of this task still hangs there.
- The setting ships with help and messages in English and French, in the TOML form, the canonical form and the configurator.
- Every new text is plain and short. Logs carry ids, never names or paths.

**Never:**
- Deleting, moving or writing anything at a destination because of a delay.
- Alert emails, purges, incidents for intake, a change of migrations 0001 to 0005, a retroactive incident for an earlier failure.

</frozen-after-approval>

## Code Map

- `src/store/incidents.rs` -- `IncidentKind`, `Subject` (document and routing are required today), `open`, `close`, `close_about_copy` (closes every kind of a copy), `open_incidents` (inner join on the document), `open_incident_counts`, `settle_incident`.
- `migrations/0004_undos.sql` -- the table already allows a kind without document; no unique index covers that case.
- `src/store/routings.rs` -- `end_routing`, `recover_at_start`, `change` (states of a copy), `close_about_copy` calls at 640, 1291, 1451. `src/store/discards.rs` -- `discard_document`. `src/store/undos.rs` -- `settle_copies`.
- `src/store/snapshot.rs` -- `record_snapshot`; the activation of a revision in `src/store/mod.rs` -- snapshots turned off.
- `src/routing/mod.rs` -- `Desk::health`, `running.alarm`, `Desk::settle_incident`, `Desk::reserve`; `src/routing/tools.rs` -- `run`, `look_at`; `src/routing/fs.rs` -- `look`, `Place` (marker).
- `src/jobs/mod.rs`, `src/task.rs`, `src/main.rs` -- the tasks and their start.
- `src/config/{mod,validate,canonical,form,draft,finding}.rs`, `src/web/config/{form,sections}.rs`, `locales/*/{configurator,help,config}.ftl` -- follow `allow_delete` and `copy_timeout`.
- `src/web/incidents.rs`, `templates/incidents.html`, `src/web/page.rs` (count), `locales/*/undo.ftl` (incident texts).
- Documents: `docs/configuration.md`, `docs/journal.md`, `docs/destination-contract.md`, spine AD-11, AD-12, AD-18, AD-34, AD-36, AD-38 and the deferred row of `expect_taken_within`, `contract.yaml` (reserved key becomes a key; kinds), `EXPERIENCE.md` (dated notes).

## Tasks & Acceptance

**Execution:**
- [x] `migrations/0006_*.sql` -- one open incident per kind without document
- [x] `src/store/` -- the kinds, opening and closing in the transactions of their causes
- [x] `src/config/`, `src/web/config/`, `locales/` -- `expect_taken_within`
- [x] `src/routing/`, `src/main.rs` -- the task that looks at the copies and at the running routing
- [x] `src/web/incidents.rs`, `templates/`, `locales/` -- the page and its count
- [x] Tests for every row of the verification table marked "Automated test"
- [x] The documents of the Code Map; spine rules are dated

**Acceptance Criteria:**
- WHEN Pointsman stops between any two writes, no incident shall stay open whose cause has ended, once the next look is over.
- WHILE no destination has a delay, the new task shall touch no destination.
- IF a person routes, undoes or discards a document while the task looks at one of its copies, THEN neither shall fail, and the copy shall keep the state that the person's action gave it.

## Implementation Notes

- The task is `src/routing/watch.rs`, made by the executor so that it shares the desk's reservations. It records under their lock (first the lock, then the database, as `Desk::submit` does): a person's action comes entirely before or entirely after. It journals as `system:watch`.
- Each destination has its own `Tools` for these looks, so that the count of abandoned threads tells which one hangs. `/health` counts them with the others.
- The question about a copy that an entry leaves out was skipped for any copy with an incident (`is_reported`). It now looks only for `correction_needed`: a late copy must not silence it.
- A withdrawn delay closes the incident in `activate_revision`, not at the next look, with the actor of the revision. A longer delay that is not over yet does the same, and the incident opens again when it is.
- A failed snapshot that ends after snapshots were turned off opens nothing: only the next success would close it.
- `discard_document` closes `copy_not_taken` by document: a copy that was there before Pointsman keeps the state `present` through a discard, and its document is no longer looked at.
- A file of the same size that replaces a copy after the incident opened is not noticed until an undo, a discard or a routing reads it, as the Design Notes accept.
- A choice that no routing began for (a hold not confirmed, a copy without decision) opens no incident: the person sees the question at once.
- A delay without `marker` is an error, and `taken_within` gives none without one, so that the watch is safe by itself: an unmounted share shows an empty folder.
- A copy that was `left` and that a routing counts on is `present` again at its end, so that a delay counts for it. A file that was there before Pointsman is left out of this: `present` would bring back a question about it that a person answered. Such a copy is therefore not reported as late.
- The field stands under "What happens to files here", not under "Advanced".

## Plan Change Log

## Review Triage Log

Quick review of 2026-12-14, one fresh reviewer, three findings, all confirmed and patched.

| # | Finding | Verdict | Evidence |
|---|---|---|---|
| 1 | Without a marker, a share unmounted for a moment makes every late copy `gone` for good; a second delivery can follow | high | Test with an empty folder in place of the share. A delay now needs a marker, and the watch skips a destination without one |
| 2 | A copy left by an undo and wanted again by a later routing is never reported | medium | `left` was not watched. The routing that counts on it makes it `present` again |
| 3 | The manual named the wrong column, and `docs/configuration.md` left out closings | low | Corrected |

## Design Notes

**Kinds.** `route_not_completed` (document; the routing of the first failure stays, the page reads the latest routing for the cause), `routing_overdue` (document and routing), `copy_not_taken` (copy), `snapshot_failed` (none).

**Routings.** `end_routing` opens `route_not_completed` for refused and failed, `recover_at_start` for incomplete; `end_routing` with done and `discard_document` close it. `routing_overdue` opens when the routing is older than its alarm (not for a silent heartbeat alone) and closes in `end_routing` and `recover_at_start`.

**Copies.** Watched: state `present`, its destination in the active, valid configuration with `consumer = takes` and a delay, the same folder as when it was delivered, published longer ago than the delay. The document may be routed or wait. A copy `left`, `removed`, `gone` or `changed` is not watched, and its `copy_not_taken` closes in the same transaction as the change of its state; a routing that counts on a copy still present closes only `correction_needed`. A copy that is gone becomes `gone` as today (`copy.gone`), which closes its incident. Reading a whole file at every look is too much: compare the content once, before the incident opens; later looks may compare existence, kind and size. Look every minute at most, oldest first.

**Race.** The task must not hold a document against a person. It records what it saw only when the copy is still in the state it read, in one transaction; `StatementChangedRows` there is no error. It skips a document that is being routed, undone or discarded.

**Answer.** `copy_not_taken` accepts only "stays there" (`kept_there`), stored as an answer, so that `open` does not open it again. Its button and its text differ from those of a correction.

**Setting.** `expect_taken_within`, integer minutes, 1 to 43200, absent = none. On a destination that does not take files: a warning, no effect. The configurator shows an empty field for none, with minutes as unit and an example for a day.

**Page.** Rows without document show "–". Each kind has one sentence on what to do next: choose the entry again, check the receiving application, see the notice about the snapshot. A person sees the incidents of the queues that they may see, and those without document.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row
- `make -C docs/manual check` -- expected: clean

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: the incident page with every kind, the new field with its help.
