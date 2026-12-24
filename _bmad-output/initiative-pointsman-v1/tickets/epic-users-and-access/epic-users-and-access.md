---
type: epic
title: "E06: Users and access"
parent: initiative-pointsman-v1
covers: [E06, CAP-6, CAP-8, CAP-10, CAP-15]
okrs: [OKR-1, OKR-5]
invariants: [INV-8, INV-13]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: medium
---

# E06: Users and access

## Description

Delivers configurable users with login and two roles, per-queue access rights, security events, the journal export, two triagers at once, and an English and French UI. OKR readings start when this epic ships. Alert emails and the digest moved to E10 on 2026-12-12. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

Each user triages under their own login, sees only the queues the administrator granted, and every login and routing is on record.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | — |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | — |

## Invariants

- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.

## Done when

- Two users log in, each sees and triages only the queues the administrator granted, their logins are recorded as security events, and the journal export carries their routings.
- Security events cover user created, role changed, logins and opening a retained original.
- Trash is reserved to the administrator role.
- Nothing leaves the local network (INV-13).
- Two triagers working at the same time see different documents.
- The journal records each routing under the user who made it (INV-8).

## Boundaries

- Non-goal: Internet access; remote access is the installer's VPN or proxy.
- Non-goal: alert emails and the digest; E10 owns them.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E06 (saved notes)

## Notes

- Decision (2026-12-11): per-queue access rights are in v1 (OQ-7 settled).
- Decision (2026-12-12): E06 is split; it keeps users, roles, per-queue rights, security events and the journal export, and E10 takes alerts (OQ-14, OQ-15). The Done when is John's proposal, adopted at Sofia's replan.
- Decision (2026-12-24): E10 is built before this epic, with one recipient address in the configuration; this epic decides who receives the alert emails once users exist.
