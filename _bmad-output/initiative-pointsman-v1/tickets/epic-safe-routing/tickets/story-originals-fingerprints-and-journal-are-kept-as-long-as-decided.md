---
id: 4
type: story
title: "Originals, fingerprints and journal are kept as long as decided"
parent: epic-safe-routing
covers: [E03-REQ-41, E03-REQ-42, E03-REQ-43, E03-REQ-44, E03-REQ-45, E03-REQ-46, E03-REQ-47, E03-REQ-48, E03-REQ-49, E03-REQ-50, E03-REQ-51, E03-REQ-52, E03-REQ-53, E03-REQ-54, E03-REQ-55, E03-REQ-56, E03-REQ-57, E03-REQ-58, E03-REQ-59, E03-REQ-67, E03-REQ-68, E03-REQ-74]
okrs: [OKR-2]
invariants: [INV-3, INV-10]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [2, 3]
refined: true
hitl: false
risk: high
---

# Originals, fingerprints and journal are kept as long as decided

## Description

Each night Pointsman deletes the originals, fingerprints and journal events whose period is over, once the administrator has switched this on. The three periods are set in the configurator, and everything that a waiting document or an open incident still needs is kept.

## Requirements

**Switch**

- **Off by default:** WHILE the administrator has not switched the purges on, Pointsman shall delete no original, no fingerprint and no journal event.
- **Switch confirmed:** WHEN a configuration switches the purges on, Pointsman shall ask for a confirmation that tells how many originals the next purge would delete, also for an import.

**Originals**

- **E03-REQ-41 — Retention of originals (INV-10):** Pointsman shall keep the original of a routed or discarded document for 90 days unless the administrator sets another period.
- **E03-REQ-42 — Retention start:** WHEN a routing or a discard ends, Pointsman shall start the retention period of the original.
- **E03-REQ-43 — Waiting originals kept:** WHILE a document waits in a queue or is held, Pointsman shall keep its original.
- **E03-REQ-44 — Retention end:** WHEN the retention period of an original is over, Pointsman shall delete the original and keep the document in the history.
- **E03-REQ-45 — Retention shown:** The history shall show until when each original is kept, or that it has expired.
- **E03-REQ-46 — Original retrievable:** WHILE an original is retained, the history shall let a person open or download it.
- **E03-REQ-47 — Expired original:** IF an original has expired, THEN the history shall offer neither the undo nor the return to the queue.
- **E03-REQ-67 — Expired document and intake:** Pointsman shall not match an expired document in the reappearing-file rule (E02-REQ-98); the fingerprint index then holds the file.

**Fingerprints**

- **E03-REQ-48 — Fingerprint index (INV-3, OKR-2):** IF a new file has a fingerprint in the fingerprint index, THEN Pointsman shall hold it until a person confirms.
- **E03-REQ-49 — Index retention:** Pointsman shall keep each fingerprint for 365 days after the last routing or discard unless the administrator sets another period.
- **E03-REQ-50 — Index floor:** WHILE a document waits or its original is retained, Pointsman shall keep its fingerprint.
- **E03-REQ-51 — Undo and the index:** WHEN a routing is undone, Pointsman shall keep the fingerprint in the index.

**Journal**

- **E03-REQ-52 — Journal retention:** Pointsman shall keep each journal event for 365 days unless the administrator sets another period.
- **E03-REQ-53 — Journal outlives originals:** IF the journal period is shorter than the retention of originals, THEN Pointsman shall refuse the configuration.
- **E03-REQ-54 — Open matters kept:** WHILE a document waits, has a retained original or has an open incident, Pointsman shall keep its journal events.
- **E03-REQ-74 — History follows the journal:** WHEN the last journal event of a document is purged, Pointsman shall remove the document from the history.

**Settings**

- **E03-REQ-55 — Shortest periods:** IF a retention period is shorter than 7 days, THEN Pointsman shall refuse the configuration.
- **E03-REQ-56 — Settings in both forms:** The configurator and the TOML file shall carry the three retention periods.
- **E03-REQ-68 — Shorter period confirmed:** WHEN a configuration shortens a retention period, Pointsman shall ask for a confirmation before it saves, also for an import.

**Purge**

- **E03-REQ-57 — Purges and snapshot apart:** Pointsman shall run the purges each night after the snapshot, also when the snapshot is off, skipped or failed.
- **E03-REQ-58 — Purge recorded:** WHEN a purge ends, the journal shall record its kind and the number of items removed.
- **E03-REQ-59 — Purge failed:** IF a purge fails, THEN Pointsman shall open an incident that closes at the next successful purge.
- **Interrupted purge:** IF Pointsman stops during a purge, THEN the next purge shall end it, and no document shall show an original that is gone.
- **Uncertain matters kept:** WHILE an undo of a document is running or incomplete, or the end of one of its copies is not known, Pointsman shall keep its original.

**Pages**

- **Two languages:** The web UI shall show every new text in English and in French, with the help of the new settings.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no silent double routing), `INV-10` (retained originals)
- Must not change: what a routing, an undo, a discard and a return do while the original is there; the snapshot and its restore.
- Not in this story: deleting one document at once ("purge now"); a legal archive; alert emails (E10).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| Off by default | Database with documents of two years ago, default settings | Nothing deleted; the history offers undo and opening | Automated test, container trial |
| Switch confirmed, E03-REQ-68 | Switch on, then shorten each period, by the form, by import in the browser and by the command | Confirmation with the number of originals; nothing saved without it | Automated test, browser |
| E03-REQ-41, 42, 44 | Routed and discarded documents just before and just after the end of the period, by a test clock | File deleted on time, document still in the history | Automated test |
| E03-REQ-43, uncertain matters | Old documents queued, held, routing, with an undo running or incomplete, or an uncertain copy | Original kept | Automated test |
| E03-REQ-45, 46, 47 | History and detail pages of a kept and of an expired document; old address of the file | "Kept until" with open and download; "expired" without undo and return; a plain message | Automated test, browser |
| E03-REQ-67, 48 | The source file of an expired document comes back | Taken as a new document and held; nothing deleted | Automated test |
| E03-REQ-49, 50, 51, 48 | Same content before and after the end of the fingerprint period; after an undo | Held, then not held; held after an undo | Automated test |
| E03-REQ-52, 54, 74 | Events past their period, with and without an open incident or a retained original | Kept where needed; otherwise gone, with the document, its routings and its copies | Automated test |
| E03-REQ-53, 55, 56 | Periods below 7 days; journal below originals; round trip between both forms | Refused at the field; same values | Automated test, browser |
| E03-REQ-57, 58, 59 | Snapshot off, skipped and failed; a file that cannot be deleted | Purge runs after it; one event per kind with its number; incident opened, then closed | Automated test |
| Interrupted purge | Stop at each file operation and each write | Next purge ends it; no page offers a missing original | Automated test |
| Snapshot and restore | Snapshot with expired documents, then restore | Both work; expired documents stay expired | Automated test, container trial |

Verify: With shortened periods in a test, the original of a routed document is deleted on time, the history shows it as expired without an undo, and the same file dropped again is still held; a waiting document keeps its original. In the configurator, a journal period shorter than the retention of originals is refused at its field.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-7, AD-9, AD-10, AD-13, AD-36, AD-38, AD-39
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `reserved_keys`, `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings

## Notes

- Assumption (2026-12-14, told to the administrator): the purges ship switched off, because nothing undoes them. This narrows E03-REQ-41, 44, 49 and 52: the periods apply once the switch is on.
- Assumption: one switch for the three purges; an installation that wants only one sets the other periods high.
- Assumption: an original deleted tonight can stay in the snapshot until two more snapshots are written.
- Risk high: this is the only story that deletes the last copy of a document that Pointsman holds.
