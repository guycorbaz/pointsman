---
id: 5
type: story
title: "A document seen twice waits for a person"
parent: epic-first-switch
covers: [E02-REQ-93, E02-REQ-94, E02-REQ-98, E02-REQ-129]
okrs: [OKR-2]
invariants: [INV-3]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
after: [2]
refined: true
hitl: false
risk: low
---

# A document seen twice waits for a person

## Description

A file whose content Pointsman already took is held instead of queued: the triage page shows why, with a link to the earlier document. A file that comes back into the input after Pointsman took it is deleted again and journaled. Confirming a held document to route it arrives with S3, which owns routing.

## Requirements

- **E02-REQ-93 (OKR-2) — Duplicate held:** IF a new document's fingerprint equals the fingerprint of a document Pointsman took before, THEN Pointsman shall hold the new document.
- **Hold journaled:** WHEN Pointsman holds a document, Pointsman shall record a document-held event with the reason and the earlier document.
- **E02-REQ-94 — Reason shown:** WHILE a document is held, the web UI shall show the reason for the hold.
- **E02-REQ-94 — Earlier document shown:** WHILE a document is held as a duplicate, the web UI shall link to the earlier document, or to its routing once routed.
- **Held in order:** Pointsman shall keep a held document in its queue in intake order.
- **Skip a held document:** WHEN a person skips a held document, the web UI shall show the next unclaimed document of the queue.
- **No routing before confirmation:** WHILE a document is held, Pointsman shall route it through no path other than a person's confirmation.
- **E02-REQ-98 — Reappearing file:** IF a file reappears with the path, size, time and fingerprint of a source deleted within the reappearance window, THEN Pointsman shall delete it again.
- **Reappearance journaled:** WHEN Pointsman deletes a reappearing file, Pointsman shall record a source-reappeared event with the document it matches.
- **E02-REQ-129 — Window default:** Pointsman shall use a reappearance window of 7 days unless the administrator sets another for the input.
- **No discard exit:** The web UI shall offer no action that discards a held document.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no silent double routing)
- Must not change: no confirmation or routing of a held document; S3 builds the route request with `confirm_hold` and covers E02-REQ-95, 96 and 97.
- Must not change: no fingerprint index with its own retention, no trash and no held-document settings; E03 owns them.
- Must not change: the intake rules of S2, apart from the hold and the reappearance check.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-93 | Drop a PDF, let it be taken, drop the same PDF again | Second document held with reason `duplicate` and `duplicate_of` the first; a `document.held` event | Browser, SQLite |
| E02-REQ-93 | Same content under another file name | Held | Automated test |
| E02-REQ-94 | Open the held document | Panel "Held: same content already routed" or its never-routed variant, linking to the earlier document | Browser |
| Held in order, skip | Queue with an older queued document, then a held one | Held document keeps its place; skip moves to the next | Browser |
| No routing before confirmation | Held document; any request other than a confirmed route | Document stays held | Automated test |
| No discard exit | Held document's page | No discard or delete action | Browser |
| E02-REQ-98 | Put a taken file back in the input, unchanged, within 7 days | Deleted again; a `document.source_reappeared` event; no new document | Automated test |
| E02-REQ-98 | Same file name, different content | Taken as a new document (held only if its content was seen) | Automated test |
| E02-REQ-129 | Input with no `reappear_days`; input with `reappear_days = 0` | 7-day window; no reappearance check | Automated tests |

Verify: Drop the same PDF twice: the second is held and shows why, with a link to the first; put a taken file back in the input within the window: it is deleted again and the journal records it.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (S5), AD-26, AD-40
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `document.held`, `document.source_reappeared`, input key `reappear_days`
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-7, AD-9
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#held-duplicate-minimal-guard-in-e02
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md, condition panel
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html, held duplicate states

## Notes

- Decision (2026-12-12, Sofia): E02-REQ-95, 96 and 97 (confirm, journal, person only) move from S5 to S3, because the confirmation travels in S3's route request (AD-40); S5 keeps the hold and the reappearance check, and S3 binds INV-3 as well.
- The administrator stated on 2026-12-12 that the input is not, in principle, fed by Synology Drive; the reappearance check stays as a safeguard.
- Decision (2026-12-12): the administrator approves this story, with risk low.
