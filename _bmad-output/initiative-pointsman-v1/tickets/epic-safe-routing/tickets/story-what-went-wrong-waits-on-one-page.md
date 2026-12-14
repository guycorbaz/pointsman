---
id: 3
type: story
title: "What went wrong waits on one page"
parent: epic-safe-routing
covers: [E03-REQ-30, E03-REQ-31, E03-REQ-32, E03-REQ-33, E03-REQ-34, E03-REQ-35, E03-REQ-36, E03-REQ-37, E03-REQ-38, E03-REQ-39, E03-REQ-40, E03-REQ-69]
okrs: [OKR-2]
invariants: [INV-8, INV-9]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [1, 2]
refined: true
hitl: false
risk: medium
---

# What went wrong waits on one page

## Description

Routes that did not complete, a routing that does not end, a failed snapshot and copies not taken within the delay of their destination join the incident page, and leave it by themselves once the cause is gone.

## Requirements

**Routings**

- **E03-REQ-30 — Route not completed (OKR-2):** WHEN a routing is refused, failed or incomplete, Pointsman shall open an incident for the document.
- **E03-REQ-31 — One incident per problem:** WHILE an incident is open, Pointsman shall not open a second one for the same problem.
- **E03-REQ-32 — Route completed at last:** WHEN the document of a routing incident is routed or discarded, Pointsman shall close the incident.
- **E03-REQ-33 — Routing that does not end:** WHEN a routing runs longer than the routing alarm time, Pointsman shall open an incident that closes when the routing ends.
- **Cause told:** The incident page shows why the latest attempt of the document did not complete, and the destination concerned.

**Snapshot**

- **E03-REQ-34 — Snapshot failed:** WHEN a nightly snapshot fails or is skipped, Pointsman shall open an incident that closes at the next successful snapshot or when snapshots are turned off.

**Copies not taken**

- **E03-REQ-35 — Delay per destination:** WHERE a destination takes files, the configurator shall offer a delay within which each copy is expected to be taken.
- **E03-REQ-36 — No delay set:** WHERE a destination has no such delay, Pointsman shall not open an incident for a copy still present.
- **E03-REQ-69 — Delay in both forms:** The configurator and the TOML file shall carry the delay of each destination.
- **E03-REQ-37 (OKR-2) — Copy not taken:** WHEN a copy is still present after the delay of its destination, Pointsman shall open an incident.
- **E03-REQ-38 — Copy taken late:** WHEN Pointsman finds that the copy of such an incident is gone, Pointsman shall close the incident.
- **E03-REQ-39 — Nothing deleted:** Pointsman shall not delete or move a copy because it was not taken.
- **E03-REQ-40 — Destination unreachable:** IF a destination is unreachable when Pointsman looks for a copy, THEN Pointsman shall leave the copy and its incident unchanged.
- **Answer of a person:** WHEN a person answers that a copy not taken stays there, Pointsman shall close the incident and not report that copy again.
- **Delay withdrawn:** WHEN the delay of a destination no longer applies to a copy, Pointsman shall close its incident.
- **Destination that hangs:** WHILE a destination does not answer, Pointsman shall go on taking files, routing to other destinations and writing snapshots.

**Pages**

- **Visible everywhere:** The number of open incidents in the navigation shall count every kind.
- **Two languages:** The web UI shall show every new text in English and in French, with the help of the new setting.

## Invariants & Boundaries

- Binding invariants: `INV-8` (actor recorded), `INV-9` (no hidden half route); `INV-11` (settings only, no application name)
- Must not change: what a routing, an undo and a discard do; the notices of a failed snapshot and of a stalled routing on every page; the answers to a "correction needed" incident.
- Not in this story: alert emails (E10); the purges and their incident (S4); incidents for intake.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-30, 31, cause told | Route to a destination that is missing, twice; make a copy fail; stop during a routing | One incident per document, with the cause of the latest attempt | Automated test, browser |
| E03-REQ-32 | Then route the document; discard another one | Incident closed, event without answer | Automated test |
| E03-REQ-33 | A routing past its alarm time, then ended; then one cut by a restart | One incident, closed at the end or at the restart | Automated test |
| E03-REQ-34 | Snapshot fails twice, then succeeds; fails, then snapshots are turned off | One incident without document, closed each time | Automated test |
| E03-REQ-35, 69 | Set the delay in the configurator and by import, also on a destination that does not take files | Same value in both forms; a warning for the latter | Automated test, browser |
| E03-REQ-37, 38, 39 | Delay over with the copy there, then the file removed by hand | Incident; nothing deleted or moved; closed and the copy recorded as taken | Automated test, container trial |
| E03-REQ-36 | No delay | No incident, the destination is not looked at | Automated test |
| E03-REQ-40 | Marker missing, folder missing, no answer | Copy and incident unchanged, in both directions | Automated test |
| Answer of a person | Answer that the copy stays there | Closed, never reported again; the copy counts as delivered | Automated test, browser |
| Delay withdrawn | Remove the delay, the destination, or change its folder or behaviour | Incident closed | Automated test |
| Destination that hangs | A destination that never answers | Snapshot and routing elsewhere go on; no pile of threads | Automated test |
| Upgrade | Database of 0.8.0 with incidents | Same rows; nothing opened for the past except copies past a delay set later | Automated test, container trial |

Verify: Refuse a routing by making a destination unreachable: an incident opens, and closes when the document is routed. Set a short delay on a destination that takes files and leave a copy there: an incident opens and nothing is deleted; remove the file by hand: the incident closes. Make a snapshot fail: an incident opens, and closes at the next successful one.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-11, AD-12, AD-18, AD-34, AD-35, AD-36, AD-38
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#destination-form

## Notes

- Assumption: the delay is in minutes (contract), from 1 to 43200 (30 days); without it, nothing is watched.
- Assumption: "removed there" is no answer for a copy not taken: removing the file closes the incident by itself.
- Assumption: no incident is opened for failures before the upgrade.
- Decision (2026-12-14): the administrator asks for the stories up to E04 without a release in between; the next published version holds E04.
