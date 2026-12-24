---
title: 'New documents to triage are announced by email'
type: feature
ticket: 2
created: '2026-12-24'
status: built
baseline_revision: '4b78a0181dea312ac7be49fc4855fd88003dd91a'
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/tickets/story-new-documents-to-triage-are-announced-by-email.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/tickets/story-a-failed-route-reaches-the-administrator-by-email-plan.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E10-REQ-19, E10-REQ-20, E10-REQ-21, E10-REQ-22, E10-REQ-23, E10-REQ-30; INV-13, INV-14. The story file in `context:` holds every clause and the verification table; both bind this plan. Approved by the builder on the administrator's standing agreement of 2026-12-24 (plans approved without a halt, choices recorded as dated decisions).

**Problem:** New documents wait in a queue until somebody opens Pointsman. Nobody is told that there is something to triage.

**Approach:** At the end of an intake cycle that took documents, intake notes that an arrival is to announce. The alerts task of story 1 sends one email with the number of documents that wait, at most once per pause.

## Boundaries & Constraints

**Always:**
- INV-14: the email tells one number, the documents that wait now, and may link to the overview; it names nothing.
- INV-13: the email leaves through the sender of story 1 and nothing else.
- The arrival email is on by default with a pause of 60 minutes; without a mail server nothing is noted and nothing is sent.
- A document held as a duplicate counts as new and as waiting. A document that returns to its queue after an undo or after a discard is undone is not new.
- No email goes out when none of the documents taken since the last arrival email still waits, even while older ones wait.
- An arrival that is due survives a restart; a mail server that is down delays the email, and the notice of waiting emails counts it.
- Documents that waited before the upgrade, or that arrived while the arrival email was off or no mail server was set, are never announced.
- A configuration without the two new keys stays valid and keeps its canonical text.
- Settings ship with help and messages in English and French, in the form, in the TOML file and in `docs/configuration.md`.
- Migrations 0001 to 0010 do not change.

**Never:**
- The digest (10.3); an email for each queue or each person (E06).
- One email for each file, or an email in the middle of an intake cycle.
- A change of when incidents send their emails, or of the `outbox` table.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E10-REQ-19 | Off | Arrival email off, a file arrives | No email, also after it is turned on | No error expected |
| E10-REQ-19 | Default | A configuration that names no arrival setting, with a mail server | The arrival email is on | No error expected |
| E10-REQ-20 | One file | On, one file arrives, two older documents wait | One email that states 3 | No error expected |
| E10-REQ-21, 22 | Pause | Five files arrive during the pause | No email during the pause; one at its end with the count of that moment | No error expected |
| E10-REQ-23 | Nothing left | The new documents are routed before the email is due; older ones wait | No email | No error expected |
| Held and returned | Duplicate, undo | A duplicate is held; a routed document returns after an undo | One email for the held one; none for the returned one | No error expected |
| Restart | Stop during the pause | Pointsman restarts | The email leaves at the end of the pause | No error expected |
| Server down | Mail server does not answer | An arrival is due | Retried each minute; the notice counts it; one email once the server is back | Closed list of reasons |
| E10-REQ-30 | Both forms | Arrival and pause set in the configurator and by import | Same values | Findings at the field for a pause out of range |

</frozen-after-approval>

## Code Map

- `src/alerts/mod.rs` -- `Alerts::send_waiting` (incident emails, retry state `failed`), `send_test`; `src/alerts/message.rs` -- `Subject`, `Content`, `write` (add an arrival subject; link to `/`); `src/alerts/send.rs` -- unchanged; `src/alerts/testing.rs` -- `FakeServer`.
- `src/store/mail.rs` -- outbox functions, `mail_backlog` (make it count a failed arrival too), `drop_waiting` (called when the mail server leaves and after a restore: clear the arrival there as well), `record_email_sent` (model of `alert.sent`).
- `src/intake/mod.rs` -- `try_tick` and `scan_once`; `take_document` at 578 is where a document is taken. A cycle is one `try_tick` that scanned what was due.
- `src/store/documents.rs` -- `take_document` (317), `waiting` (506: what counts as waiting, held included), states.
- `src/store/migrations.rs`, `src/store/tests.rs` -- the count of migrations and the upgrade test of story 1.
- `src/config/mod.rs` (`AlertSettings`), `validate.rs` (`alerts` reader), `canonical.rs`, `form.rs`, `draft.rs`, `src/web/config/form.rs` (`Builder::settings`), `locales/*/{configurator,help,config,alerts}.ftl`, `docs/configuration.md`, `docs/journal.md`, `contract.yaml`.

## Tasks & Acceptance

**Execution:**
- [x] `src/config/*`, `contract.yaml` -- `[alerts] arrival` (boolean, default true) and `arrival_pause` (minutes, default 60, 1 to 10080); omitted from the canonical text when default
- [x] `migrations/0011_arrivals.sql`, `src/store/` -- one row of state: arrival to announce since, last email at, documents announced until (set to the time of the migration, in the format of the stored times)
- [x] `src/intake/mod.rs`, `src/store/` -- at the end of a cycle that took at least one document: note the arrival when the arrival email is on and a mail server is set, else move "announced until" to now
- [x] `src/alerts/` -- when an arrival is noted and the pause since the last arrival email is over: count the documents taken since "announced until" that still wait; none: clear the note; else send the number of all documents that wait, record `alert.sent` with `email: "arrival"` and the count, and move the marks
- [x] `src/web/config/*`, `locales/*`, `templates/*` -- two fields in the settings form, with help
- [x] Tests for every row of the matrix and of the story's verification table
- [x] `docs/configuration.md`, `docs/journal.md`, `docs/manual/`, spine AD-16 (dated), `EXPERIENCE.md` (Settings)

**Acceptance Criteria:**
- E10-REQ-20: WHEN an arrival email is built with documents, queues and inputs named "secret", its subject and body shall not hold that word.
- E10-REQ-21: WHILE the pause runs, no second arrival email shall leave, whatever arrives.

## Implementation Notes

- **The note is the time of the last cycle, not of the first.** The row `arrivals` holds `noted_at`, the end of the last intake cycle that took documents to announce, where the plan says "arrival to announce since". The record of a sent email keeps a note that is later than its count, so a cycle that ends while the mail server is talked to is not lost. The pause runs from `sent_at`, so nothing needs the first time.
- **Where the state lives.** `src/store/mail.rs` holds the functions of the row (`note_arrival`, `is_arrival_noted`, `due_arrival`, `record_arrival_sent`, `record_arrival_failure`, `drop_arrival`); no new module. `outbox` is untouched.
- **New documents** are those with `taken_at` later than `announced_until`, in a state of `IN_QUEUE` (queued, held, routing): the same states that `Store::waiting` counts. The number in the email is the count of all documents in those states.
- **Turned off, or no mail server.** Intake then moves `announced_until` to the end of the cycle. The activation of a revision without a mail server, or with `arrival = false`, drops the note and moves the mark in its own transaction; the task does the same when it finds a note with the arrival email off. A restore drops the note with the waiting rows of the outbox.
- **Order in a pass.** The task sends the incident emails first, and the arrival email only when none of them failed. An arrival email counts in the notice of waiting emails once its own sending failed: before that it is not late.
- **Canonical text.** `arrival` and `arrival_pause` are each written only with another value than their default, after `language`: a table `[alerts]` written by story 1 keeps its text.
- **Form.** The box of the arrival email is read only when the form sent the field of the kinds (`alerts.kinds`), which tells that the boxes were shown: a browser sends nothing for a box that is not ticked. `Draft::set_settings` now writes `[alerts]` in its canonical form when the validator accepts it, and as typed otherwise.
- **Words of the email.** "New documents arrived. N documents wait in Pointsman." and a link to `/` with the address. `Subject::Arrival` takes the same `Content` as the other emails: nothing in it can hold a name.
- **Tests.** `src/alerts/tests/arrival.rs` (every row of the matrix against the mail server of the tests; the clock of the store is moved for the pause), `src/intake/tests.rs` (one note at the end of a cycle), `src/store/tests.rs` (upgrade from version 10 with documents that wait), `src/config/tests.rs` and `src/config/draft.rs` (keys, bounds, both forms), `src/web/tests/mail.rs` (the form, an email with every name "secret", a real undo and a real return of a discard, the notice).
- **Beside the plan:** the first paragraph of `AGENTS.md` now says that the email about new documents works. `README.md` and `examples/pointsman.toml` are unchanged, the latter for the reason of story 1. The browser check of E10-REQ-30 and the story's `Verify` line are left to the administrator.

## Plan Change Log

## Review Triage Log

After pass 1, CI (2026-12-24): `the_documents_that_waited_before_the_upgrade_are_never_announced` failed once on GitHub. "New" was decided by comparing times to the millisecond, and a document taken in the millisecond of a mark fell on the wrong side. Verdict medium, route patch: the mark is now the id of the last event of the journal (`arrivals.announced_after`), and a document is new when its event `document.taken` comes after it; the ids of the events follow the order of the writes and never repeat. Migration 0011, not yet released, was changed for it. Where the notes above and the tasks say `announced_until` or "announced until", read this mark.

Pass 1 (quick, 2026-12-24): 0 high, 1 medium, 5 low, 1 false, 0 maybe-false.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | A due arrival email is not counted in the notice while an incident email fails ahead of it | low | rejected | True: the notice then says one email less. It counts the arrival as soon as its own sending failed; counting it earlier needs the pause logic in the notice query. |
| 2 | The mark that a document arrived lives in memory until the end of the cycle | medium | patch | A stop in between lost the note, and with the email off the documents could be announced later. Intake now tells the store at its first cycle after a start; the store finds by itself whether anything is new. |
| 3 | A recorded failure stays in the notice when the pause is lengthened afterwards | low | rejected | Needs a failure, then a longer pause saved before the next attempt; the notice clears at the end of the pause. |
| 4 | An arrival email that left without a record starts no pause | low | rejected | Needs a revision without the email activated during the few seconds of a sending; the task logs it. |
| 5 | Spine AD-16 still said "one email per incident and one digest" only | low | patch | The rule now names the arrival email, dated. |
| 6 | A settings page rendered before the upgrade and sent after it turns the arrival email off | low | rejected | Once, for a page left open across the upgrade; the form shows the box unticked on its next display. |
| 7 | A document taken during the pause, routed and returned before the pause ends counts as new | false | rejected | It was never announced, and it waits: the email is right to count it. The frozen rule concerns documents that were announced or routed before. |

## Design Notes

- **State, not outbox.** One arrival email at most is ever due, and it is written when it leaves. A row of state says more than an outbox row would, and leaves the `outbox` of story 1 as it is.
- **Whose clock.** The pause is measured on stored times, so that it holds over a restart.
- **A failed sending** keeps the note and its reason on the state row; the task tries again with the retry of story 1.
- **Returned documents** keep the time at which they were first taken, which is why they are not new; the tests prove it for an undo and for a discard that is undone.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: no output
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: exit 0
- `cargo test --locked` -- expected: all pass
- `make -C docs/manual check` -- expected: pass
