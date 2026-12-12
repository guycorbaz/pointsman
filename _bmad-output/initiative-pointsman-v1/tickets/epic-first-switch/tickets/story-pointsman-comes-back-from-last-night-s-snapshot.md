---
id: 6
type: story
title: "Pointsman comes back from last night's snapshot"
parent: epic-first-switch
covers: [E02-REQ-100, E02-REQ-101, E02-REQ-102, E02-REQ-103, E02-REQ-130]
okrs: [OKR-2]
invariants: [INV-3]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
after: [2]
refined: true
hitl: true
risk: medium
---

# Pointsman comes back from last night's snapshot

## Description

Each night Pointsman writes a consistent snapshot of its database and documents into one folder that the NAS backup copies; a failed snapshot shows on every page until the next one succeeds. The administrator restores Pointsman from a snapshot by following the written procedure, and every document not yet routed comes back held, with "Verify before routing". Confirming a held document to route it arrives with S3. The administrator rehearses the restore once on the NAS.

## Requirements

**Snapshot**

- **E02-REQ-100 — Nightly snapshot:** Pointsman shall write each night a consistent snapshot of its database and of the document files it holds into one snapshot folder.
- **E02-REQ-130 — Time default:** Pointsman shall write the nightly snapshot at 02:30, local time of the container, unless the administrator sets another time.
- **Snapshot at start:** WHEN Pointsman starts and the last good snapshot is missing or older than 36 hours, Pointsman shall write a snapshot.
- **Previous snapshot kept:** IF a snapshot fails, THEN Pointsman shall leave the last good snapshot folder untouched.
- **Leftover removed:** WHEN Pointsman starts, Pointsman shall delete an unfinished snapshot folder.
- **Low space:** IF free space on the data volume is below the free-space floor, THEN Pointsman shall skip the snapshot and report it as failed.
- **Snapshot journaled:** WHEN a snapshot completes or fails, Pointsman shall record a snapshot-written or snapshot-failed event.
- **E02-REQ-101 — Failure shown:** IF a nightly snapshot fails, THEN the web UI shall show the failure on every page until a later snapshot succeeds.
- **Health:** WHILE the snapshot is enabled and no snapshot has succeeded for more than 36 hours, `/health` shall report `degraded`.

**Restore**

- **E02-REQ-102 — Restore procedure:** The documentation shall give a written procedure that restores Pointsman from a snapshot.
- **Backup duty stated:** The documentation shall state that the installer's backup copies the snapshot folder and chooses its destination and encryption.
- **E02-REQ-103 (OKR-2) — Held after restore:** WHEN Pointsman starts from a restored snapshot, Pointsman shall hold every document not yet routed until a person confirms it.
- **Restore journaled:** WHEN Pointsman holds documents after a restore, Pointsman shall record a system-restored event with the snapshot time and the number held.
- **Live database unmarked:** Pointsman shall hold documents after a restore only when it starts from a snapshot copy, never on a normal restart.
- **Restore notice:** WHILE documents are held after a restore, the web UI shall show on every page how many need a check.
- **Restore reason shown:** WHILE a document is held after a restore, the web UI shall show the snapshot time and ask to check its destinations.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no silent double routing), through the hold after a restore
- Must not change: no confirmation or routing of a held document; S3 builds the route request with `confirm_hold`, which also releases a restore hold.
- Must not change: no snapshot settings form; S1 adds it. Until S1, the `[snapshot]` keys are set by TOML import.
- Must not change: the NAS backup itself, its destination and its encryption; they are the installer's.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-100, 130 | Let the 02:30 snapshot run with queued documents | `snapshot/` holds a database copy and every document file; a `snapshot.written` event | NAS, SQLite |
| E02-REQ-100 | Snapshot while intake writes a new document | The copy's database and files agree (every referenced file present) | Automated test |
| Snapshot at start | Start with no snapshot | One snapshot written at start | Automated test |
| E02-REQ-101, previous kept | Make the snapshot fail (read-only target in a test) | `snapshot-failed` on every page; `snapshot/` unchanged; notice gone after the next success | Automated test, browser |
| Low space | Free space below the floor at snapshot time | Snapshot skipped and reported failed | Automated test |
| Leftover removed | Start with a `snapshot.new/` folder | Folder deleted | Automated test |
| Health | No successful snapshot for 37 h | `/health` reports `degraded` | Automated test |
| E02-REQ-103, restore notice and reason | Copy `snapshot/` over `/data`, start | Every queued document held with reason `restored`; one `system.restored` event; notice "N documents are held after a restore"; panel "Verify before routing" | NAS rehearsal, browser |
| Live database unmarked | Normal restart with queued documents | Nothing held | Automated test |
| E02-REQ-102, backup duty | Read `docs/backup-and-restore.md` | What to back up, that destination and encryption are the installer's, and the restore steps | Review, NAS rehearsal |

Verify: On the NAS, let a nightly snapshot run, then follow the written procedure to restore it: Pointsman starts with every document not yet routed held as "Verify before routing"; make a snapshot fail: every page shows it until the next one succeeds.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (S6), AD-30, AD-40, AD-42
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `snapshot`, `[snapshot]` keys, `snapshot.written`, `snapshot.failed`, `system.restored`, `/health` body
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, section AD-36
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#held-after-a-restore
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#queue-overview
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html, snapshot failed and held after restore states

## Notes

- Person step: the administrator rehearses the restore once on the NAS, following `docs/backup-and-restore.md`, and checks the documents come back held.
- Person step: the administrator adds the snapshot folder to the NAS backup.
- Real documents wait in Pointsman from S2; this story ships before S3 so that a snapshot exists before the first real routing (decision of 2026-12-12).
- Risk medium: a snapshot that looks complete but is not would fail only at restore time; the rehearsal on the NAS is the check beyond the criteria.
- Decision (2026-12-12): the administrator approves this story, with risk medium.
