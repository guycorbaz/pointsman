---
type: epic
title: "E10: Alerts"
parent: initiative-pointsman-v1
covers: [E10, CAP-9]
okrs: [OKR-4]
invariants: [INV-12, INV-13, INV-14]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
refined: true
risk: medium
---

# E10: Alerts

## Description

Delivers emails that name no document: one for each incident of a kind that the administrator chose, one when new documents wait to be triaged, and a digest of pending work on chosen days. The age of waiting documents shows in the interface only. Split from E06 on 2026-12-12; built before E05 and E06 since 2026-12-24, with one recipient address in the configuration until E06 brings users. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

The administrator learns by email of a failed route and of new documents to triage while nobody watches, and no email names a document.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-4 | Time from a failed route to the administrator's email | n/a | < 24 h | < 1 h | < 15 min | Journal timestamp against email timestamp; at each incident | S1 |

## Invariants

- **INV-12 — No secrets shipped:** Pointsman's repository, images and example configuration shall contain no password, token, key or personal information.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.
- **INV-14 — Content-free alerts:** Pointsman's alert emails and digests shall state only the kind and count of pending work, never a document name or content.

## Requirements

### Mail server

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

### Emails about incidents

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

### Link to Pointsman

- **E10-REQ-31 — Address of Pointsman:** The configurator and the TOML file shall carry an optional address under which people open Pointsman.
- **E10-REQ-32 — Link in the emails:** WHERE that address is set, each email shall hold one link to the page that shows what the email reports.
- **E10-REQ-33 (INV-14) — Link without identifier:** The link shall hold no identifier of a document or an incident.
- **E10-REQ-34 — Address refused:** IF the address is not an http or https address, THEN Pointsman shall refuse the configuration.
- **E10-REQ-38 — No secret in the address:** IF the address holds a user name or a password, THEN Pointsman shall refuse the configuration.

### Emails about new documents

- **E10-REQ-19 — Arrival email switched:** The configurator shall let the administrator turn the email about new documents on or off.
- **E10-REQ-20 — Arrival email:** WHEN an intake cycle ends with new documents in a queue, Pointsman shall send an email that states how many documents wait.
- **E10-REQ-21 — Pause between arrival emails:** Pointsman shall send at most one arrival email within the pause that the administrator sets.
- **E10-REQ-22 — Arrivals during the pause:** WHEN the pause ends, Pointsman shall announce in one email the documents that arrived during it.
- **E10-REQ-23 — Nothing left to announce:** IF none of the documents that arrived since the last arrival email still waits, THEN Pointsman shall send no arrival email.

### Digest

- **E10-REQ-24 — Days and time:** The configurator shall let the administrator choose the days of the week and the time of the digest.
- **E10-REQ-35 — No day chosen:** WHERE no day is chosen, Pointsman shall send no digest.
- **E10-REQ-25 — Digest sent:** WHEN a chosen day reaches the chosen time, Pointsman shall send one digest to the recipient.
- **E10-REQ-26 (INV-14) — Digest content:** The digest shall state the number of waiting documents, of files present but not taken, and of open incidents of each kind.
- **E10-REQ-27 — Nothing waits:** WHEN a digest is due and nothing waits, Pointsman shall send a digest that says so.
- **E10-REQ-28 (INV-14) — No age:** The digest shall carry no age of a waiting document.
- **E10-REQ-29 — Missed digest:** IF Pointsman was stopped at the time of one or more digests, THEN Pointsman shall send one digest after the start.
- **E10-REQ-30 — Alert settings in both forms:** The configurator and the TOML file shall carry the chosen kinds, the arrival email with its pause, the digest days and time, and the language.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | A failed route reaches the administrator by email | E10-REQ-01, E10-REQ-02, E10-REQ-03, E10-REQ-04, E10-REQ-05, E10-REQ-06, E10-REQ-07, E10-REQ-08, E10-REQ-09, E10-REQ-10, E10-REQ-11, E10-REQ-12, E10-REQ-13, E10-REQ-14, E10-REQ-15, E10-REQ-16, E10-REQ-17, E10-REQ-18, E10-REQ-30, E10-REQ-31, E10-REQ-32, E10-REQ-33, E10-REQ-34, E10-REQ-36, E10-REQ-37, E10-REQ-38 | INV-12, INV-13, INV-14 | OKR-4 |
| **S2** | New documents to triage are announced by email | E10-REQ-19, E10-REQ-20, E10-REQ-21, E10-REQ-22, E10-REQ-23, E10-REQ-30 | INV-13, INV-14 | — |
| **S3** | A digest states what waits | E10-REQ-24, E10-REQ-25, E10-REQ-26, E10-REQ-27, E10-REQ-28, E10-REQ-29, E10-REQ-30, E10-REQ-35 | INV-13, INV-14 | — |

## Done when

- A failed route while nobody watches reaches the administrator by email within the OKR-4 band.
- A captured incident email, arrival email and digest name no document and carry no age (INV-14), and nothing else leaves the local network (INV-13).
- One email goes out per incident, not one per scan cycle; the days and the time of the digest are configurable.
- With the address of Pointsman set, the link of an email opens the page that shows what the email reports.
- The exported configuration and the journal hold no mail password (INV-12).
- A mail server that is down delays the emails and loses none.

## Boundaries

- Non-goal: users, roles and access rights; E06 owns them, and gives the emails their recipients.
- Non-goal: the age of waiting documents in emails; it shows in the interface only (OQ-18).
- Non-goal: more than one recipient before E06.
- Non-goal: a link to one document or one incident, or any name in an email.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E10 (saved notes)
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-3, AD-5, AD-16
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings

## Notes

- Decision (2026-12-12): split from E06 (OQ-14); builds after E06 and before E07, which documents SMTP.
- Decision (2026-12-24): E10 is built next, before E05 and E06; version 0.9.0 ran for ten days without a problem, and a failure can pass unseen while nobody opens Pointsman. Replaces the order of 2026-12-12.
- Decision (2026-12-24): one recipient address, in the configuration, until E06 brings users; E06 then decides who receives the emails.
- Decision (2026-12-24): only the kinds of incident that the administrator chose send an email.
- Decision (2026-12-24): an email also tells that new documents wait to be triaged. This adds to CAP-9 as the PRD states it; the email carries a count only (INV-14).
- Decision (2026-12-24): the digest is sent on chosen days of the week, twice a week to begin with, also when nothing waits.
- Decision (2026-12-24): the mail settings page has a button that sends a test email.
- Decision (2026-12-24): the language of the emails is a setting, English or French.
- Decision (2026-12-24): the administrator approves a split into stories in the order S1, S2, S3; S2 was added the same day.
- Decision (2026-12-24): without another choice, an incident sends an email when a route did not complete, an undo is incomplete, the nightly snapshot failed or a copy was not taken in time; the other three kinds are off until the administrator turns them on.
- Decision (2026-12-24): the pause between two arrival emails is 60 minutes unless the administrator sets another one.
- Decision (2026-12-24): the digest goes out on Monday and Thursday at 07:00 unless the administrator chooses other days or another hour.
- Decision (2026-12-24): an optional setting holds the address of Pointsman; with it, each email holds a link to the incident page or to the overview, never to one document. A link names nothing, so INV-14 holds. The address itself leaves the network inside the email.
- Decision (2026-12-24): the administrator confirms that an incident closed before its email left sends nothing (E10-REQ-16).
- Decision (2026-12-24): the administrator confirms that the digest also counts the open incidents, per kind (E10-REQ-26); S3 amends spine AD-16 in the same change.
- Decision (2026-12-24): the administrator confirms one digest after a stop, for all the missed times (E10-REQ-29).
- Decision (2026-12-24): a held document counts as waiting, and a document that returns after an undo is not new.
- Decision (2026-12-24): a document held as a duplicate is announced as a new document, because it asks for a decision; a document that returns to its queue after a discard is undone is not new.
- Decision (2026-12-24): the email about new documents is on unless the administrator turns it off; without a mail server it sends nothing (E10-REQ-06).
- Decision (2026-12-24): a refused test email opens no incident; the page shows the reason (E10-REQ-05).
- Decision (2026-12-24): the administrator approves the requirements and the three stories; the build of S1 waits for a separate agreement.
- Decision (2026-12-24): no epic PRD, UX or architecture run for E10, and no mock-up of the mail settings; the initiative PRD, the spine (AD-3, AD-5, AD-16) and E02's settings form settle the behaviour, and each story's plan settles its screens and its migration.
- Decision (2026-12-24): the time of the digest is read in the time zone of the nightly snapshot, the one of the system.
- Assumption: Pointsman sends no email without encryption; the security is TLS or STARTTLS (E10-REQ-01).
- Assumption: an arrival email goes out at the end of an intake cycle, so that a scanned batch taken in one cycle is announced once (E10-REQ-20).
- Assumption: several stories carry E10-REQ-30, each for its own settings.
- Assumption: S1 amends the spine in the same change: the recipient is a setting until E06 (AD-5, AD-16), and the mail builder also takes the count of an arrival email. S1 also sets the shape of `[smtp]`, of `[alerts]` and of the event `alert.sent` in `contract.yaml`.
