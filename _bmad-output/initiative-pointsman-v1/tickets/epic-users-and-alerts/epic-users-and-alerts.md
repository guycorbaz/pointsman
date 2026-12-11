---
type: epic
title: "E06: Users and alerts"
parent: initiative-pointsman-v1
covers: [E06, CAP-6, CAP-8, CAP-9, CAP-10]
okrs: [OKR-1, OKR-4, OKR-5]
invariants: [INV-8, INV-13, INV-14]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: medium
---

# E06: Users and alerts

## Description

Delivers configurable users with login and two roles, two triagers at once, error emails and a digest without document detail, and an English and French UI. Real use of Pointsman starts when this epic ships. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

Each user triages under their own login, and the administrator learns of a failed route by email while nobody watches.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | — |
| OKR-4 | Time from a failed route to the administrator's email | n/a | < 24 h | < 1 h | < 15 min | Journal timestamp against email timestamp; at each incident | — |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | — |

## Invariants

- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.
- **INV-14 — Content-free alerts:** Pointsman's alert emails and digests shall state only the kind and count of pending work, never a document name or content.

## Done when

- A failed route while nobody watches reaches the administrator by email within the OKR-4 band.
- A captured error email and digest name no document (INV-14), and nothing else leaves the local network (INV-13).
- Two triagers working at the same time see different documents.
- The journal records each routing under the user who made it (INV-8).

## Boundaries

- Non-goal: Internet access; remote access is the installer's VPN or proxy.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E06 (saved notes)

## Notes

- Open question: OQ-7 — are per-user or per-group access rights on paths (inputs, queues, destinations) in v1, and which epic owns them? Owner: administrator, with John; before E06 starts.
