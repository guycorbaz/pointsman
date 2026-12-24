---
title: 'A failed route reaches the administrator by email'
type: feature
ticket: 1
created: '2026-12-24'
status: built
baseline_revision: '5a0fdd7e54c10f368c692783a4f4519fc5455406'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/tickets/story-a-failed-route-reaches-the-administrator-by-email.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E10-REQ-01 to 18, 30 to 34, 36 to 38; OKR-4; INV-12, INV-13, INV-14. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** A failure shows only to someone who opens Pointsman. A route that failed while nobody watches stays unseen for days.

**Approach:** Mail settings in the configuration, a password kept in its own table, and an outbox: an incident of a chosen kind writes one waiting email in its own transaction, and a task sends what waits, every minute, until the mail server accepts it.

## Boundaries & Constraints

**Always:**
- INV-12: the password is in no revision, no export, no journal event, no log and no page; the page tells only whether one is stored.
- Decision (administrator, 2026-12-24): the nightly snapshot keeps the password, as the database does, so that a restore needs nothing more. A snapshot file therefore holds the password in clear text; `docs/backup-and-restore.md` and the help of the password say so.
- Decision (administrator, 2026-12-24): the certificate of the mail server is checked against the authorities known to the system, with no setting to trust another one; a server with a self-signed certificate is refused.
- INV-13: the only outbound connection goes to the configured mail server, always encrypted (TLS or STARTTLS), with the certificate of the server checked.
- INV-14: the code that writes an email receives only a kind, a count, a language and the optional address; no field of it can hold a name or a path. The reason of a failure shown on a page is one of a closed list, never the text of the server.
- The outbox row is written in the transaction that opens the incident, from the settings active in that transaction. Closing an incident cancels its unsent email in the closing transaction.
- No lock of the database is held while Pointsman talks to the mail server; every exchange has a time limit.
- A configuration of 0.9.0 without `[smtp]` and `[alerts]` stays valid, keeps its canonical text, and sends nothing.
- Settings ship with help and messages in English and French, in the form, in the TOML file and in `docs/configuration.md`.
- Migrations 0001 to 0009 do not change.

**Never:**
- The email about new documents (10.2), the digest (10.3), several recipients or a login (E06).
- An email for an incident that was open before the upgrade, or opened while its kind was off.
- A link that carries an identifier; a document, queue, folder or destination name in an email, a log or an event.
- Sending without encryption, or an option to skip the check of the certificate.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E10-REQ-11, 12 | Incident of a chosen kind | Mail server set; the same problem seen at each cycle | One row, one email, never a second | No error expected |
| E10-REQ-06 | No mail server | Incident opens | No row, nothing waits | No error expected |
| E10-REQ-14, 15, 18, 37 | Server down | Three minutes, with a restart | Row waits; pages show the count and the reason; one email once the server is back | Retry each minute |
| E10-REQ-16 | Closed meanwhile | Incident closes while its email waits | No email | Row cancelled |
| Settings at the opening | Kind turned off while its email waits | Waiting row | The email leaves | No error expected |
| Mail server removed | `[smtp]` leaves the configuration | Waiting rows | Rows dropped; nothing leaves when it is set again | No error expected |
| E10-REQ-09, 34, 38 | Bad settings | Server without sender or recipient; address not http(s) or with credentials | Save, import and CLI refuse, at the field | Finding with its message in both languages |
| E10-REQ-04, 05, 36 | Test email | Server accepts, refuses, does not answer | "Sent", or the reason; no incident, no row left | Time limit |
| E10-REQ-32, 33 | Link | Address set, then removed | Incident email links to `/incidents`, test email to `/`; no link without the address | No error expected |

</frozen-after-approval>

## Code Map

- `src/store/incidents.rs` -- `open` (the only opening; insert the outbox row after `if is_known { return }`), `close` (the only closing; cancel there), `IncidentKind` (seven kinds, no list of all: add `ALL`). `open` has no `&Store`: read the active settings in the transaction (`read_active`, `src/store/mod.rs:389`), never `store.active()` (deadlock).
- `src/store/retention.rs:328, 399` -- direct `DELETE FROM incidents`: the outbox references incidents with `ON DELETE CASCADE`. `purge_events` and `is_read_back`: keep the last failure in the outbox row, not in the journal.
- `src/store/mod.rs` -- `Store`, `write`, `activate` (359-370: side effects of a new revision; drop the waiting rows here), `now`, `stored_time`. `src/store/migrations.rs:7` -- `MIGRATIONS`; `src/store/tests.rs:94, 102, 130` hold the count.
- `src/store/snapshot.rs:79` `copy_database` (`VACUUM INTO`, then writes into the copy), `:189` `hold_after_restore`.
- `src/store/journal.rs` -- `record`, `Event`; `src/auth/mod.rs:27-44` -- system actors (add `alerts`).
- `src/task.rs` -- `Work`, `Task::start`; `src/routing/watch.rs:16-51` -- model of an interval inside a one-second tick, with a flag that logs once; `src/main.rs:143` -- the array of tasks; `:225` -- model of a fake server in a test.
- `src/config/` -- `mod.rs` (`Config`, closed values as `ALL` + `as_str`), `validate.rs` (`Check::config` 161 with the known keys, section readers, `choice`, `filled_string`, `patterns`, `report_key`), `finding.rs` (`codes!`), `canonical.rs`, `form.rs` (`of_settings`, `optional`), `draft.rs` (`to_toml`: a top-level key goes before `[store]`; `set_settings` rebuilds every section).
- `src/web/config/form.rs:588` `Builder::settings`, `Control` (170; no list of checkboxes yet), `templates/config_field.html`, `templates/config_controls.html`; `src/web/config/object.rs:116` `save_settings`; `src/web/config/mod.rs` (`Administrator`, routes in `src/web/mod.rs:63`); `src/web/incidents.rs:177` -- model of post, redirect, notice.
- `src/web/page.rs` -- `Context` (24), `Context::load` (83), `snapshot_failed` (271); `templates/layout.html:24-44` -- site notices.
- `src/i18n/mod.rs` -- `Language`, `text_with`; no parser from a code yet.
- Tests that bind: `src/config/tests.rs:743` (exact text), `:821` (example), `:857` (codes equal `contract.yaml`), `:898`; `src/web/tests/configurator.rs:1238` (forbids `http://` and `https://` on the settings page: narrow it to what the page loads), `:1370`; `src/i18n/mod.rs:151, 194`.

## Tasks & Acceptance

**Execution:**
- [x] `Cargo.toml` -- add `lettre` 0.11 (blocking SMTP, rustls, system certificates, builder; no default features) -- the client named by the spine; `docker build` must still pass
- [x] `migrations/0010_mail.sql`, `src/store/migrations.rs`, `src/store/tests.rs` -- tables `mail_password` (one row) and `outbox` (incident, kind, created, sent, attempts, last failure), cascade on the incident
- [x] `src/config/*`, `src/cli.rs`, `contract.yaml` -- `[smtp]`, `[alerts]`, `address`; findings; canonical text that omits what is unset
- [x] `src/store/mail.rs`, `src/store/incidents.rs`, `src/store/mod.rs`, `src/store/snapshot.rs` -- row at the opening, cancel at the closing, drop when the mail server leaves or a snapshot is restored, password set and removed, what waits, record of a sending (`alert.sent`)
- [x] `src/alerts/` (`mod.rs`, `message.rs`, `send.rs`), `src/auth/mod.rs`, `src/main.rs`, `locales/*/alerts.ftl` -- content-free message, sender with a closed list of failures, task every minute
- [x] `src/web/config/*`, `src/web/page.rs`, `src/web/mod.rs`, `templates/*`, `locales/*/{configurator,help,config,main}.ftl` -- fields, list of kinds, password form, test email, notice of waiting emails
- [x] Tests for every row of the story's verification table marked "Automated test", with a mail server that runs inside the test; an upgrade test from a database of 0.9.0
- [x] `docs/configuration.md`, `docs/journal.md`, `docs/backup-and-restore.md`, `docs/manual/`, `examples/pointsman.toml`, `AGENTS.md`, spine (AD-5, AD-16, dated), `EXPERIENCE.md` (Settings)

**Acceptance Criteria:**
- E10-REQ-02: WHEN a password is stored, the export, every revision, every event and the captured logs shall not hold it.
- E10-REQ-13: WHEN any email is built with documents, queues and destinations named "secret", its subject and body shall not hold that word.
- E10-REQ-17 (OKR-4): WHEN the mail server accepts an email, the journal shall hold `alert.sent` with the kind and the incident, and the outbox the time.
- E10-REQ-07: WHILE the mail server does not answer, pages, intake and routing shall go on as before.

## Implementation Notes

- **TLS provider.** `lettre` is built with `rustls`, `aws-lc-rs` and `rustls-native-certs`, not with `ring`: rustls 0.23 marks its ring provider as deprecated. The spine's stack table says so, dated.
- **Sender.** `src/alerts/send.rs` drives lettre's `SmtpConnection` step by step (connect, STARTTLS, sign-in, message), so that each step maps to one item of the closed list. It refuses to go on when the connection is not encrypted. The time limit is 30 s for each exchange; the name resolution of the system has none of its own.
- **Test seam.** In test builds only, the sender also trusts one certificate that the tests generate at run time (`rcgen`, a dev-dependency); no key is in the repository. A second test server with another self-signed certificate proves the refusal.
- **Outbox.** `incident_id` is `NOT NULL UNIQUE` with `ON DELETE CASCADE`. The emails of S2 and S3 have no incident and will need another table or a rebuild of this one.
- **Settings at the opening.** `mail::enqueue` reads the newest revision inside the transaction that opens the incident. A configuration that this version cannot read sends nothing.
- **Form.** The kinds are checkboxes named `alerts.kinds`, with one hidden empty value that tells the boxes were shown; `[smtp]` is written when any of its text fields is filled in.
- **`examples/pointsman.toml` is unchanged on purpose.** A mail server with a placeholder name would leave emails waiting, with a warning on every page, for whoever imports the example. `docs/configuration.md` shows the tables.
- **A test that changed.** `every_form_has_its_words_in_both_languages_and_runs_no_inline_code` forbade `http://` anywhere on a form page; the help of the address needs one as text. It now forbids what a page could load or send to (`="http://`, `="https://`, `="//`, `url(`).
- **Logs in tests.** Two tests read the captured log for lines of the alerts task; they call `tracing::callsite::rebuild_interest_cache()` first, because tests that run beside them without a log can turn those lines off.
- **Left to the administrator:** the rows "NAS trial", "browser" and "container trial" of the verification table.


## Plan Change Log

## Review Triage Log

Pass 1 (quick, 2026-12-24): 0 high, 2 medium, 5 low, 2 false, 0 maybe-false; plus 1 about the plan record.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | `Check::address` quotes an address with `@` when it is malformed otherwise | medium | patch | `https:/user:secret@host` gave `address.invalid` with the address quoted. Any `@` now gives `address.credentials`, unquoted; a case added in `src/config/tests.rs`. |
| 2 | The time limit bounds each read and each resolved address, not the whole exchange | low | rejected | True in lettre 0.11.26. Only the `alerts` thread or one blocking thread waits longer; a whole-exchange limit needs a thread or a socket of our own. Noted in Design Notes terms as a per-step limit. |
| 3 | `record_email_sent` returning `false` is ignored | medium | patch | The log said "sent" with no `alert.sent`. The task now warns that an email left without a record. The email itself cannot be taken back. |
| 4 | `enqueue` reads the configuration without the data folders, the task with them | low | rejected | Only a revision invalid by its data folders differs; the rows leave once the configuration is usable, which is the wanted behaviour. |
| 5 | The notice of waiting emails can vanish for up to a minute | low | rejected | Only when the one row that carries the reason is cancelled; the next attempt restores it. |
| 6 | A user name without a stored password reads "the mail server refused" | low | patch | The message now adds "or no password is stored", in both languages. |
| 7 | `IncidentKind::ALL` exists for tests only | low | rejected | `every_kind_of_incident_can_send_an_email` ties the two lists; a production list would add surface for no caller. |
| 8 | Spine front matter `updated` not moved | low | patch | Set to 2026-12-24. |
| 9 | The plan names `src/cli.rs` and `examples/pointsman.toml`, both unchanged | — | rejected | About the plan record: the CLI import uses the same validator (`tests/cli.rs`); the example is explained in Implementation Notes. |
| 10 | A finding at `alerts.kinds[0]` may miss its field | false | rejected | `belongs` (`src/web/config/form.rs`) accepts the field name followed by `[`. |

## Design Notes

- **Settings.** `[smtp]` is optional as a whole: absent means no mail server. Keys: `host`, `port` (default 587), `security` (`starttls` default, or `tls`), `user` (optional), `sender`, `recipient`. `[alerts]`: `kinds` (default the four decided kinds), `language` (`en` default, or `fr`). `address` at the top level. The canonical text omits `[smtp]` when absent and `[alerts]` when it holds only defaults.
- **Password.** Stored as text: Pointsman has no key to encrypt it with, and the database file is as private as the data folder. The page offers "set or replace" and "remove", in a form of its own under the settings.
- **Test email.** Sent with the saved settings, outside the outbox, from a blocking call with the same time limit; its result is the notice of the page.
- **Outbox.** Sent rows stay, for OKR-4, until their incident leaves the journal. A stop between the acceptance and its record can send an email twice; the task records at once, and nothing else is done about it.
- **Failures.** A closed list: no answer, connection refused, encryption refused, sign-in refused, message refused, other. Logs carry the list item and ids only.
- **Restore.** A restored database drops its waiting rows: they may have left already.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: no output
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: exit 0
- `cargo test --locked` -- expected: all pass
- `docker build -t pointsman:local .` then `scripts/smoke-test.sh pointsman:local 0.9.0` -- expected: pass

**Manual checks (if no CLI):**
- On the NAS (administrator): the story's `Verify` line, and the connections of the container show the mail server only.
