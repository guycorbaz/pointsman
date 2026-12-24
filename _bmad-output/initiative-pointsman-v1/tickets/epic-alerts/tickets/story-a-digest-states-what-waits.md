---
id: 3
type: story
title: "A digest states what waits"
parent: epic-alerts
covers: [E10-REQ-24, E10-REQ-25, E10-REQ-26, E10-REQ-27, E10-REQ-28, E10-REQ-29, E10-REQ-30, E10-REQ-35]
okrs: []
invariants: [INV-13, INV-14]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [1, 2]
refined: true
hitl: false
risk: low
---

# A digest states what waits

## Description

On the days and at the hour that the administrator chose, one email states, per kind, how many documents, files and incidents wait, and says so when nothing waits. It goes out through the mail server and the sending of S1.

## Requirements

**Digest**

- **E10-REQ-24 — Days and time:** The configurator shall let the administrator choose the days of the week and the time of the digest.
- **E10-REQ-35 — No day chosen:** WHERE no day is chosen, Pointsman shall send no digest.
- **E10-REQ-25 — Digest sent:** WHEN a chosen day reaches the chosen time, Pointsman shall send one digest to the recipient.
- **E10-REQ-26 (INV-14) — Digest content:** The digest shall state the number of waiting documents, of files present but not taken, and of open incidents of each kind.
- **E10-REQ-27 — Nothing waits:** WHEN a digest is due and nothing waits, Pointsman shall send a digest that says so.
- **E10-REQ-28 (INV-14) — No age:** The digest shall carry no age of a waiting document.
- **E10-REQ-29 — Missed digest:** IF Pointsman was stopped at the time of one or more digests, THEN Pointsman shall send one digest after the start.
- **E10-REQ-30 — Alert settings in both forms:** The configurator and the TOML file shall carry the chosen kinds, the arrival email with its pause, the digest days and time, and the language.

**Pages**

- **Link:** WHERE the address of Pointsman is set, the digest shall hold a link to the overview (E10-REQ-32, built in S1).
- **One digest waits:** WHILE a digest waits for the mail server, Pointsman shall not add a second one.
- **First start:** WHEN Pointsman first starts with a digest setting, Pointsman shall send no digest for a time before that start.
- **Two languages:** The web UI shall show every new text in English and in French, with the help of each new setting.
- **Settings documented:** `docs/configuration.md` shall state the same facts as the help of each new setting.

## Invariants & Boundaries

- Binding invariants: `INV-13` (data stays inside), `INV-14` (content-free alerts)
- Must not change: the emails about incidents (S1) and about new documents (S2); the overview.
- Not in this story: the age of waiting documents; a digest for each person (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E10-REQ-24, 30, 35 | Choose days and an hour in the configurator and by import; choose no day | Same values in both forms; without a day, no digest | Automated test, browser |
| E10-REQ-25 | A chosen day reaches the hour; another day does | One digest; none | Automated test |
| E10-REQ-26, 28 | Waiting and held documents, files not taken, open incidents | Counts per kind equal to the overview; no name, no age | Automated test |
| E10-REQ-27 | Nothing waits | A digest that says so | Automated test |
| E10-REQ-29 | Stopped over two digest times | One digest after the start | Automated test |
| One digest waits, first start | Mail server down over two digest times; first start after the upgrade | One digest once the server is back; none for the past | Automated test |
| Two languages, settings documented | Open each new page in English and in French; read `docs/configuration.md` | Every text and help in both languages; each new setting described | Automated test, reading |

Verify: Choose today and the next minute: the digest arrives, with the counts that the overview shows and no name or age. Empty the queues and repeat: the digest says that nothing waits. Stop Pointsman over two digest times and start it: one digest arrives.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-alerts/epic-alerts.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-3, AD-5, AD-16
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md

## Notes

- Decision (2026-12-24): the digest goes out on Monday and Thursday at 07:00 unless the administrator chooses otherwise.
- Decision (2026-12-24): the time of the digest is read in the time zone of the system, as the nightly snapshot does.
- Assumption: the digest is built at the time it is sent, so a late one shows the present counts.
