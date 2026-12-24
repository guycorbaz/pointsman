---
id: 1
type: story
title: "A failed route reaches the administrator by email"
parent: epic-alerts
covers: [E10-REQ-01, E10-REQ-02, E10-REQ-03, E10-REQ-04, E10-REQ-05, E10-REQ-06, E10-REQ-07, E10-REQ-08, E10-REQ-09, E10-REQ-10, E10-REQ-11, E10-REQ-12, E10-REQ-13, E10-REQ-14, E10-REQ-15, E10-REQ-16, E10-REQ-17, E10-REQ-18, E10-REQ-30, E10-REQ-31, E10-REQ-32, E10-REQ-33, E10-REQ-34, E10-REQ-36, E10-REQ-37, E10-REQ-38]
okrs: [OKR-4]
invariants: [INV-12, INV-13, INV-14]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [3.3]
refined: true
hitl: true
risk: medium
---

# A failed route reaches the administrator by email

## Description

The administrator sets the mail server in the configurator, tries it with a test email, and then gets one email, without any name, for each incident of a kind that they chose; a mail server that is down delays the emails and loses none. The mail server and the sending built here also carry the emails of S2 and S3.

## Requirements

**Mail server**

- **E10-REQ-01 — Mail settings in both forms:** The configurator and the TOML file shall carry the mail server with its port and security, the user name, the sender and the recipient.
- **E10-REQ-02 — Password kept apart:** Pointsman shall keep the mail password out of every configuration revision and every export.
- **E10-REQ-03 — Password entered:** The web UI shall let the administrator set, replace or remove the mail password without showing the stored one.
- **E10-REQ-04 — Test email:** WHEN the administrator asks for a test email, Pointsman shall send one to the recipient.
- **E10-REQ-36 — Test accepted:** WHEN the mail server accepts the test email, the web UI shall say so.
- **E10-REQ-05 — Test refused:** IF the mail server refuses the test email or does not answer, THEN the web UI shall show the reason.
- **E10-REQ-06 — No mail server:** WHERE no mail server is configured, Pointsman shall send no email.
- **E10-REQ-07 (INV-13) — One outbound connection:** Pointsman shall open no outbound connection other than to the configured mail server.
- **E10-REQ-08 — Language of the emails:** The configurator shall offer English or French as the language of the emails.
- **E10-REQ-09 — Incomplete mail settings:** IF the mail settings name a server without a sender or a recipient, THEN Pointsman shall refuse the configuration.

**Emails about incidents**

- **E10-REQ-10 — Kinds chosen:** The configurator shall let the administrator choose which kinds of incident send an email.
- **E10-REQ-11 (OKR-4) — Incident email:** WHEN an incident of a chosen kind opens, Pointsman shall send one email to the recipient.
- **E10-REQ-12 — One email per incident:** Pointsman shall send at most one email for each incident.
- **E10-REQ-13 (INV-14) — Kind and count only:** Each email shall state only kinds and counts, without the name of a document, file, folder, queue or destination.
- **E10-REQ-14 — Sent again:** IF the mail server refuses an email or does not answer, THEN Pointsman shall try again every minute until the server accepts it.
- **E10-REQ-15 — Kept over a restart:** IF Pointsman stops before an email is sent, THEN Pointsman shall send it after the next start.
- **E10-REQ-16 — Incident closed meanwhile:** IF an incident closes before its email is sent, THEN Pointsman shall not send that email.
- **E10-REQ-17 (OKR-4) — Sending recorded:** WHEN the mail server accepts an email, the journal shall record the time with the kind of the email and its incident.
- **E10-REQ-18 — Waiting emails shown:** WHILE an email waits after a failed attempt, the web UI shall show the number of waiting emails.
- **E10-REQ-37 — Failure told:** WHILE an email waits after a failed attempt, the web UI shall show the reason of the last failure.

**Link to Pointsman**

- **E10-REQ-31 — Address of Pointsman:** The configurator and the TOML file shall carry an optional address under which people open Pointsman.
- **E10-REQ-32 — Link in the emails:** WHERE that address is set, each email shall hold one link to the page that shows what the email reports.
- **E10-REQ-33 (INV-14) — Link without identifier:** The link shall hold no identifier of a document or an incident.
- **E10-REQ-34 — Address refused:** IF the address is not an http or https address, THEN Pointsman shall refuse the configuration.
- **E10-REQ-38 — No secret in the address:** IF the address holds a user name or a password, THEN Pointsman shall refuse the configuration.

**Pages and upgrade**

- **Two languages:** The web UI shall show every new text in English and in French, with the help of each new setting.
- **Settings documented:** `docs/configuration.md` shall state the same facts as the help of each new setting.
- **Settings at the opening:** Pointsman shall decide whether an incident sends an email from the settings in force when the incident opens.
- **Mail server removed:** WHEN the mail server leaves the configuration, Pointsman shall drop the emails that wait.
- **E10-REQ-30 — Alert settings in both forms:** The configurator and the TOML file shall carry the chosen kinds, the arrival email with its pause, the digest days and time, and the language.

## Invariants & Boundaries

- Binding invariants: `INV-12` (no secrets shipped), `INV-13` (data stays inside), `INV-14` (content-free alerts)
- Must not change: when an incident opens and closes; the incident page; what the configuration export holds today.
- Not in this story: the email about new documents (S2); the digest (S3); several recipients (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E10-REQ-01, 09 | Set the mail settings in the configurator and by import; leave out the sender | Same values in both forms; the incomplete settings are refused at their field | Automated test, browser |
| E10-REQ-02, 03 | Set the password, export the configuration, read the revisions and the journal | No password anywhere but its own table; the page never shows it | Automated test |
| E10-REQ-04, 05, 36 | Test email with a server that accepts, one that refuses, one that does not answer | Arrival told, or the reason shown | Automated test with a local mail server, NAS trial |
| E10-REQ-06 | No mail server set; an incident opens | Nothing sent, nothing waits | Automated test |
| E10-REQ-07 | Run with alerts on and watch the connections | Only the mail server is reached | Container trial |
| E10-REQ-08 | Set French, then English | The email is in the chosen language | Automated test |
| E10-REQ-10, 11, 12 | One incident of a chosen kind, one of another kind; the same problem seen at every cycle | One email for the first, none for the second, never a second one | Automated test |
| E10-REQ-13 | Capture every kind of email with documents, queues and destinations named "secret" | No such word in the subject or the body | Automated test |
| E10-REQ-14, 15 | Server down for three minutes; Pointsman restarted meanwhile | The email leaves once, after the server is back | Automated test |
| E10-REQ-16 | Incident closed while the server is down | No email | Automated test |
| E10-REQ-17 (OKR-4) | An incident, then its email | The journal holds both times; their difference is under 15 minutes on the NAS | Automated test, NAS trial |
| E10-REQ-18, 37 | Server down with two emails waiting | The count and the reason show, and leave once sent | Automated test, browser |
| E10-REQ-31, 32, 33 | Address set, then removed; an incident email and a test email | A link to the incident page, without any identifier; no link without the address | Automated test, NAS trial |
| E10-REQ-34, 38 | An address with a password, one that is no http or https address | Refused at its field | Automated test, browser |
| E10-REQ-30 | Set the kinds and the language in the configurator and by import | Same values in both forms | Automated test, browser |
| Settings at the opening | Database of 0.9.0 with open incidents; a kind turned on while such an incident is open; a kind turned off while its email waits | No email for the first two; the third one leaves | Automated test, container trial |
| Mail server removed | Remove the mail server while an email waits, then set it again | Nothing waits, nothing leaves | Automated test |
| Two languages, settings documented | Open each new page in English and in French; read `docs/configuration.md` | Every text and help in both languages; each new setting described | Automated test, reading |

Verify: On the NAS, set the mail server, the password and the address of Pointsman, and send a test email: it arrives, and its link opens Pointsman. Export the configuration: no password in it. Make a destination unreachable and route to it: one email arrives within 15 minutes, names nothing, and a second attempt sends no second email. Stop the mail server, cause another incident, start the server again: the email arrives.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-3, AD-5, AD-16
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md

## Notes

- Assumption: the person enters the password on the NAS trial; that is the step done by hand.
- Assumption: the automated tests send to a mail server that runs inside the test, never to a real one.
- Decision (2026-12-24): a refused test email opens no incident.
- Assumption: this story amends `contract.yaml` in the same change: the shape of `[smtp]` and `[alerts]`, and the event `alert.sent`.
- Assumption: Pointsman sends no email without encryption.
- Decision (2026-12-24): without another choice, the kinds "route not completed", "undo incomplete", "snapshot failed" and "copy not taken" send an email.
- Decision (2026-12-24): no mock-up of the mail settings; the plan of this story places the fields in the settings form of E02.
- Assumption: the link of an incident email leads to the incident page, and the one of a test email to the overview.
