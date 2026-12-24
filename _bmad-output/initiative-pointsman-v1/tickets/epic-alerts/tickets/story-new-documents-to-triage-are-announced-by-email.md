---
id: 2
type: story
title: "New documents to triage are announced by email"
parent: epic-alerts
covers: [E10-REQ-19, E10-REQ-20, E10-REQ-21, E10-REQ-22, E10-REQ-23, E10-REQ-30]
okrs: []
invariants: [INV-13, INV-14]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [1]
refined: true
hitl: false
risk: low
---

# New documents to triage are announced by email

## Description

When new documents arrive in a queue, the administrator gets one email that says how many documents wait, and not one email for each file of a scanned batch. It goes out through the mail server and the sending of S1.

## Requirements

**Emails about new documents**

- **E10-REQ-19 — Arrival email switched:** The configurator shall let the administrator turn the email about new documents on or off.
- **E10-REQ-20 — Arrival email:** WHEN an intake cycle ends with new documents in a queue, Pointsman shall send an email that states how many documents wait.
- **E10-REQ-21 — Pause between arrival emails:** Pointsman shall send at most one arrival email within the pause that the administrator sets.
- **E10-REQ-22 — Arrivals during the pause:** WHEN the pause ends, Pointsman shall announce in one email the documents that arrived during it.
- **E10-REQ-23 — Nothing left to announce:** IF none of the documents that arrived since the last arrival email still waits, THEN Pointsman shall send no arrival email.

**Pages**

- **E10-REQ-30 — Alert settings in both forms:** The configurator and the TOML file shall carry the chosen kinds, the arrival email with its pause, the digest days and time, and the language.
- **Link:** WHERE the address of Pointsman is set, the arrival email shall hold a link to the overview (E10-REQ-32, built in S1).
- **Two languages:** The web UI shall show every new text in English and in French, with the help of each new setting.
- **Settings documented:** `docs/configuration.md` shall state the same facts as the help of each new setting.

## Invariants & Boundaries

- Binding invariants: `INV-13` (data stays inside), `INV-14` (content-free alerts)
- Must not change: what intake takes and when; the emails about incidents (S1).
- Not in this story: the digest (S3); an email for each queue or each person (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E10-REQ-19 | Arrival email off, a file arrives; a configuration that does not name the setting | No email; the arrival email is on | Automated test |
| E10-REQ-20 | Arrival email on, one file arrives | One email with the count of waiting documents and no name | Automated test |
| Held and returned | A duplicate is held; a routed document returns after an undo | One email for the held one; none for the returned one | Automated test |
| E10-REQ-21, 22 | Five files arrive during the pause | No email during the pause, one at its end | Automated test |
| E10-REQ-23 | The new documents are routed before the email is due, while older ones wait | No email | Automated test |
| Restart | Pointsman restarts during the pause | The email leaves at the end of the pause | Automated test |
| Two languages, settings documented | Open each new page in English and in French; read `docs/configuration.md` | Every text and help in both languages; each new setting described | Automated test, reading |
| E10-REQ-30 | Set the arrival email and its pause in the configurator and by import | Same value in both forms | Automated test, browser |

Verify: Turn the arrival email on with a short pause and drop one file: one email states that one document waits. Drop five files within the pause: one more email at the end of the pause, with the count. Drop a file and route it before the pause ends: no email.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-3, AD-5, AD-16
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md

## Notes

- Decision (2026-12-24): a held document counts as a document that waits, and a document that returns to its queue after an undo is not a new document.
- Assumption: the arrival email is built when it is sent, so it shows the count of that moment; an email that is due survives a restart.
- Decision (2026-12-24): the pause is 60 minutes unless the administrator sets another one.
- Decision (2026-12-24): the arrival email is on unless the administrator turns it off.
- Decision (2026-12-24): a document held as a duplicate is announced as a new document, because it asks for a decision; a document that returns to its queue after a discard is undone is not new.
