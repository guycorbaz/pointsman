---
type: epic
title: "E02: First switch"
parent: initiative-pointsman-v1
covers: [E02, CAP-1, CAP-2, CAP-5, CAP-6, CAP-7]
okrs: [OKR-1]
invariants: [INV-1, INV-2, INV-4, INV-5, INV-7, INV-8, INV-11, INV-13]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
refined: false
risk: high
---

# E02: First switch

## Description

Delivers intake from one or more inputs, a queue per input and routes from a configuration imported as TOML on the web UI's configuration page (AD-20), triaged in the web UI with a preview. It sets the queue model, the configuration format and the journal that later epics extend. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person routes a scanned invoice to Kesh and Paperless with one choice, copies verified, instead of copying it by hand.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | — |

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall keep the document in its queue.
- **INV-2 — Verified release:** Pointsman shall release the original of a document only after it verifies every copy against the fingerprint.
- **INV-4 — When in doubt, nothing:** IF no actor has chosen an entry for a document, THEN Pointsman shall keep the document in its queue.
- **INV-5 — Destination check:** IF a destination folder is missing at routing time, THEN Pointsman shall refuse the route before the first copy.
- **INV-7 — Stable files only:** IF a file in an input is still being written, THEN Pointsman shall not take the file.
- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.

## Done when

- A scanned invoice reaches Kesh and Paperless from one choice, copies verified (INV-1, INV-2).
- A file still being written in the input is not taken (INV-7).
- A route to a missing destination is refused before the first copy and the document stays queued (INV-5).
- Each routing appears in the journal with its actor (INV-8).

## Boundaries

- Non-goal: the configuration editor; until E05 the configuration page imports and exports TOML only (AD-20).
- Non-goal: retention, undo and the fingerprint index; E03 owns them.
- Non-goal: nested queues and option lists; E04 owns them.
- Non-goal: real use; Pointsman enters real use only after E06.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E02 (saved notes)

## Notes

- Decision (2026-12-11): configuration and intake follow the architecture spine: AD-5 and AD-20 (OQ-3), AD-7 (OQ-4); exact keys are settled at E02 refinement.
- Open question: do Paperless and Kesh ignore `.pointsman-*.part` files in their folders, and does the iPad preview show a whole PDF? Owners per the architecture spine, Open questions; before E02 is refined.
- Assumption: until E06, the journal records one implicit actor for every routing (INV-8).
