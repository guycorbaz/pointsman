---
type: epic
title: "E10: Alerts"
parent: initiative-pointsman-v1
covers: [E10, CAP-9]
okrs: [OKR-4]
invariants: [INV-13, INV-14]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: low
---

# E10: Alerts

## Description

Delivers content-free error emails and a digest of pending work that state only the kind and count of pending work; the age of waiting documents shows in the interface only. Split from E06 on 2026-12-12. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

The administrator learns of a failed route by email while nobody watches, and no email names a document.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-4 | Time from a failed route to the administrator's email | n/a | < 24 h | < 1 h | < 15 min | Journal timestamp against email timestamp; at each incident | — |

## Invariants

- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.
- **INV-14 — Content-free alerts:** Pointsman's alert emails and digests shall state only the kind and count of pending work, never a document name or content.

## Done when

- A failed route while nobody watches reaches the administrator by email within the OKR-4 band.
- A captured error email and digest name no document and carry no age (INV-14), and nothing else leaves the local network (INV-13).
- One email goes out per incident, not one per scan cycle; the digest frequency is configurable.

## Boundaries

- Non-goal: users, roles and access rights; E06 owns them.
- Non-goal: the age of waiting documents in emails; it shows in the interface only (OQ-18).

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E10 (saved notes)

## Notes

- Decision (2026-12-12): split from E06 (OQ-14); builds after E06 and before E07, which documents SMTP.
