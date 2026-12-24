---
title: 'A digest states what waits'
type: feature
ticket: 3
created: '2026-12-24'
status: built
baseline_revision: '6e45c29a7a2d7d72e00ca1f6591723523009def5'
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/tickets/story-a-digest-states-what-waits.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/tickets/story-new-documents-to-triage-are-announced-by-email-plan.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E10-REQ-24, E10-REQ-25, E10-REQ-26, E10-REQ-27, E10-REQ-28, E10-REQ-29, E10-REQ-30, E10-REQ-35; INV-13, INV-14. The story file in `context:` holds every clause and the verification table; both bind this plan. Approved by the builder on the administrator's standing agreement of 2026-12-24 (plans approved without a halt, choices recorded as dated decisions).

**Problem:** Documents can wait for days without anybody knowing how many. The emails of stories 1 and 2 tell of single events, not of the state.

**Approach:** On the chosen days of the week, at the chosen time, the alerts task of story 1 sends one email with the counts of what waits, built at the moment it leaves.

## Boundaries & Constraints

**Always:**
- INV-14: the digest tells counts only: the documents that wait and, among them, those that are held; the files present but not taken, per reason; the open incidents, per kind. No name, no age, no time of a document.
- INV-13: the digest leaves through the sender of story 1 and nothing else.
- Without another choice the digest goes out on Monday and Thursday at 07:00, read in the time zone of the system, as the nightly snapshot does. Without a mail server, or with no day chosen, no digest is sent.
- A digest is also sent when nothing waits, and says so.
- At most one digest is ever due: a stop or a mail server that is down over several digest times gives one digest, with the counts of the moment it leaves. The notice of waiting emails counts a digest whose sending failed.
- No digest is sent for a time before the upgrade, before the mail server was set, or before the days or the time of the digest were last changed.
- The counts are those that the overview shows.
- A configuration without the two new keys stays valid and keeps its canonical text.
- Settings ship with help and messages in English and French, in the form, in the TOML file and in `docs/configuration.md`.
- Migrations 0001 to 0011 do not change.

**Never:**
- The age of waiting documents; a digest for each person or queue (E06).
- A change of the emails about incidents or about new documents, or of the overview.
- A comparison of stored times to decide what is new or due where an id or a strict order can do it; a digest time is compared with the clock only.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E10-REQ-25 | Due | A chosen day reaches the time; another day does | One digest; none | No error expected |
| E10-REQ-35 | No day | `digest_days = []` | No digest | No error expected |
| E10-REQ-26, 28 | Content | Waiting and held documents, files not taken, open incidents, all named "secret" | The counts of the overview; no name, no age | No error expected |
| E10-REQ-27 | Nothing waits | Empty queues, no incident | A digest that says so | No error expected |
| E10-REQ-29 | Missed | Stopped over two digest times | One digest after the start | No error expected |
| One digest waits | Server down over two digest times | Then the server is back | One digest, counted meanwhile in the notice | Retried each minute |
| First start | Upgrade; mail server set later; days changed | A digest time lies before it | None for the past | No error expected |
| Clock changes | The clocks skip or repeat the digest time | A chosen day | One digest | As the nightly snapshot does |
| E10-REQ-24, 30 | Both forms | Days and time set in the configurator and by import; a wrong day or time | Same values; refused at the field | Findings in both languages |
| Link | Address of Pointsman set | A digest | A link to the overview, without identifier | No error expected |

</frozen-after-approval>

## Code Map

- `src/alerts/mod.rs` -- `Alerts::send_waiting` (incident emails, then `send_arrival`; add the digest after them), `Alerts::new(store)` (the digest also needs the `Monitor` of intake for the files not taken: `src/main.rs:144` builds both); `src/alerts/message.rs` -- `Subject`, `Content`, `write` (the content of a digest is a struct of counts keyed by closed lists only); `src/alerts/tests/arrival.rs` and `src/alerts/testing.rs` -- models of tests with the fake server.
- `src/store/mail.rs` -- `arrivals` functions as the model of one row of state, `mail_backlog` (count a failed digest too), `drop_waiting` (mail server removed, restore).
- `src/config/mod.rs` -- `SnapshotSettings::last_night` (124): the model for "the last moment up to now when the clocks showed this time", with skipped and repeated times; `AlertSettings`; `src/jobs/mod.rs:115` -- `TimeZone::system()`; `src/jobs/clock.rs` and `src/jobs/tests.rs` -- how tests set the time.
- `src/store/documents.rs:506` `waiting` (counts per queue, held included), `src/store/incidents.rs` (`open_incidents`, kinds), `src/intake/status.rs` (`Monitor::status`, `InputStatus.not_taken` per `Reason`), `src/web/overview.rs` -- what the overview counts; the digest must agree with it.
- `src/store/mod.rs:359-380` -- side effects of an activation (the place to move the digest mark when the digest settings change or a mail server arrives).
- `src/config/{validate,canonical,form,draft}.rs`, `src/web/config/form.rs` (`Builder::settings`, the list of checkboxes made for the kinds in story 1), `locales/*/{configurator,help,config,alerts}.ftl`, `docs/configuration.md`, `docs/journal.md`, `docs/manual/chapters/06-administration.tex`, `contract.yaml`.

## Tasks & Acceptance

**Execution:**
- [x] `src/config/*`, `contract.yaml` -- `[alerts] digest_days` (list among `mon` to `sun`, default `["mon", "thu"]`, may be empty) and `digest_at` (`HH:MM`, default `07:00`); omitted from the canonical text when default
- [x] `migrations/0012_digests.sql`, `src/store/` -- one row of state: the last digest time that was handled (sent, or passed without a digest to send), and the reason and time of a failed sending
- [x] `src/alerts/`, `src/main.rs` -- after the incident and arrival emails: find the last digest time up to now; when it is later than the one handled, build the counts, send, record `alert.sent` with `email: "digest"` and the counts, and mark it handled
- [x] `src/store/mod.rs` -- an activation that changes the days or the time, or brings a mail server, marks the present as handled; so do the upgrade and a restore
- [x] `src/web/config/*`, `locales/*`, `templates/*` -- the days as checkboxes and the time as a field, with help
- [x] Tests for every row of the matrix and of the story's verification table, with the clock set by the test
- [x] `docs/configuration.md`, `docs/journal.md`, `docs/manual/`, spine AD-16 (dated), `EXPERIENCE.md` (Settings), `AGENTS.md`

**Acceptance Criteria:**
- E10-REQ-26: WHEN a digest is built, its counts shall equal those of the overview at that moment.
- E10-REQ-29: WHEN Pointsman starts after several missed digest times, exactly one digest shall leave.

## Implementation Notes

- **The row.** `digests` (migration 0012) holds `handled_at`, `last_failure` and `failed_at`. The migration sets `handled_at` to its own time, in the format of the stored times. `src/store/mail.rs` holds its functions (`is_digest_due`, `record_digest_sent`, `record_digest_failure`, `drop_digest`, `open_incidents_by_kind`); no new module, and `outbox` and `arrivals` are untouched.
- **What is due.** `AlertSettings::last_digest` (`src/config/mod.rs`) gives the last digest time up to now: it goes back from today over eight days and takes the first chosen day whose time is not later than now, with the rule of `SnapshotSettings::last_night` for skipped and repeated times. The task sends when that time is later than `handled_at`; the acceptance sets `handled_at` to that digest time, only while the mark is still earlier, and writes `alert.sent` in the same transaction. A failure is written on the row under the same condition.
- **The present as the mark.** `drop_digest` sets `handled_at` to now and clears a failure. The activation calls it when the new revision has a mail server and the former one had none, could not be used, or had other days or another time; `drop_waiting` calls it too, so the removal of the mail server and a restore do the same. A digest that waited after a failure is dropped by each of them.
- **The clock.** `Alerts` takes a clock and a time zone (`Alerts::with`), `Timestamp::now` and `TimeZone::system()` in production. The digest tests give the clock of the store tests, which they move, and the zone of Zurich; the other tests use `Alerts::without_digest`, whose clock stands in 1970, so that no digest can leave in them on a Monday morning.
- **The counts.** `Alerts::counts` sums `Store::waiting` over the queues of the configuration and `Monitor::status` over its inputs, as `web::page::Context::load` does for the overview, and reads the open incidents per kind. `Alerts::new` now takes the `Monitor` of intake. `message::Counts` holds numbers keyed by `Reason` and `IncidentKind` only.
- **Order in a pass.** Incident emails, then the arrival email, then the digest, each only when nothing failed before it. A digest counts in the notice of waiting emails once its own sending failed, as the arrival email does. The look returns early, as before, when no email waits, no arrival is noted and no digest is due; the configuration is now read at each look, because the digest is due by the clock alone.
- **Words of the digest.** Subject "Pointsman: what waits". With something to tell: one paragraph for the documents ("3 documents wait. One of them is held."), one for the files with a line per reason in the words of the overview (`input-not-taken-*`), one for the incidents with a line per kind (`alert-kind-*`), then the link to `/` and the footer. With nothing: one sentence that says so.
- **Journal.** `alert.sent` with `email: "digest"`, `waiting`, `held`, `not_taken` (per reason) and `incidents` (per kind). `Reason::as_str` gives the names of the reasons.
- **Canonical text.** `digest_days` and `digest_at` are each written only with another value than their default, after `arrival_pause`; the days are written in the order of the week, each once.
- **Form.** The days are a list of boxes like the kinds, with their own hidden empty field (`alerts.digest_days`). The days are written only when the form sent that field: a settings page shown before the upgrade and saved after it leaves the days as they are.
- **Tests.** `src/alerts/tests/digest.rs` (every row of the matrix: due and not due, other days, no day, no mail server, content, nothing waits, a stop over three digest times, a server down over two, settings changed, restore, skipped and repeated times, unusable configuration), `src/alerts/message.rs` (both languages, every reason and kind, the link), `src/config/tests.rs` (keys, findings, canonical text, `last_digest`), `src/config/draft.rs` (both forms), `src/store/tests.rs` (upgrade from version 11), `src/web/tests/mail.rs` (the form in both languages; a digest against the overview page with every name "secret").
- **Beside the plan:** spine revision 1.12.0 also corrects the module table (`alerts` reads the view of intake; `jobs` does not send the digest). `README.md` still lists "alerts by email" as planned, and `examples/pointsman.toml` is unchanged, as after stories 1 and 2. The browser check of E10-REQ-24 and the story's `Verify` line are left to the administrator. `status` stays `in-progress`: no review has run.

## Plan Change Log

## Review Triage Log

Pass 1 (quick, 2026-12-24): 0 high, 1 medium, 7 low, 0 false, 0 maybe-false; plus 2 about records outside the code. The line of the Implementation Notes that says no review has run was written before this pass.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | A digest due at a start leaves before intake looked at the inputs, and counts no file | medium | patch | The monitor of intake is empty after a start. The digest now waits until intake looked at every input, for two minutes at most; a test covers both. |
| 2 | An unreadable mark would send a digest at every look | low | rejected | Only the code writes the mark, always as a stored time; it needs a damaged row. |
| 3 | A digest accepted while the settings change leaves no `alert.sent` | low | rejected | The window of a few seconds that the incident and arrival emails have; the task logs it. |
| 4 | A failed digest stays in the notice when the clock goes back | low | rejected | Needs a failure, then a clock or a time zone set back; it clears at the next digest time. |
| 5 | The arrival email was gated on a read made before the incident emails | low | patch | The gate is removed: `send_arrival` finds by itself whether an arrival is noted. |
| 6 | Two rows of the spine still named `jobs` for the digest and an open schedule syntax | low | patch | Both rows corrected. |
| 7 | No web test posts a wrong day or time | low | rejected | The refusal is tested on the draft, and the form shows a finding at any field by one generic rule that other tests cover. |
| 8 | "One document waits. One of them is held." | low | rejected | Wording for one case; correct, if stiff. |
| 9 | The plan's notes said that no review has run | — | rejected | A record, corrected by the line above. |
| 10 | `README.md` still lists the alerts as planned | — | rejected | The README is renewed in pull request #23, merged with the release. |

## Design Notes

- **State, not outbox**, as for the arrival email: one row, and the digest is written when it leaves.
- **The mark is a digest time**, a moment of the schedule, not the time of a sending: "later than the one handled" then never depends on how long a sending took.
- **The clock** comes into the task as the jobs task takes it, so that the tests set it.
- **Counts.** Only numbers and members of closed lists (reasons, kinds) reach the code that writes the email.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: no output
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: exit 0
- `cargo test --locked` -- expected: all pass; run the new tests 20 times in a row, none may fail
- `make -C docs/manual check` -- expected: pass
