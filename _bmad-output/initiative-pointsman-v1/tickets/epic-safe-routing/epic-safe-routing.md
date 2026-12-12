---
type: epic
title: "E03: Safe routing"
parent: initiative-pointsman-v1
covers: [E03, CAP-2, CAP-3, CAP-4, CAP-15]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-8, INV-9, INV-10]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: medium
---

# E03: Safe routing

## Description

Delivers retention (90 days by default), undo, trash reserved to the administrator with confirmation, the fingerprint index with its retention (extending E02's minimal guard), journal retention, and incidents. Failed, refused and interrupted routes, copies left downstream, and copies to a destination that takes files still there after the configured delay become incidents in the journal, which E10 alerts on. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person corrects a wrong routing from the history, and a document dropped twice is held instead of routed twice.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-2 | Documents found missing downstream (Kesh reconciliation, project review) per month | "regularly" | ≤ 1 | 0 over 3 months | 0 over 6 months | The administrator's note at each Kesh reconciliation and project review | — |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | — |

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall remove the copies it may remove, keep the document queued, and track copies left downstream.
- **INV-2 — Verified release:** Pointsman shall release the original of a document only after it verifies every copy against the fingerprint.
- **INV-3 — No silent double routing:** IF the fingerprint of a document is in the fingerprint index, THEN Pointsman shall hold the document until a person confirms the routing.
- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-9 — No hidden half route:** IF Pointsman restarts during a route, THEN Pointsman shall report the route as incomplete.
- **INV-10 — Retained originals:** Pointsman shall keep each released original for the configured retention period.

## Done when

- A routing undone from the history puts the document back in its queue, and a dropped duplicate is held through the fingerprint index (INV-3).
- Undo removes an unchanged copy only where the administrator allowed deletion or a person confirms it, reports every copy left downstream, and says each consumer's own records are corrected by their owner.
- A route interrupted by a restart is reported as incomplete (INV-9).
- A released original stays retrievable for the configured retention period (INV-10).

## Boundaries

- Non-goal: undo inside Paperless through its API (v2).
- Non-goal: alert emails for incidents; E10 owns them.
- Non-goal: Pointsman is not an archive; legal retention belongs downstream.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E03 (saved notes)

## Notes

- Open question: OQ-8 — OKR-3 has no baseline ("unknown"); who records the current rate of corrected routings, and when? Owner: administrator; before the first monthly reading.
