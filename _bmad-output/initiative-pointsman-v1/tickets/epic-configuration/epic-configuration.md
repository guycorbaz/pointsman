---
type: epic
title: "E05: Configuration"
parent: initiative-pointsman-v1
covers: [E05, CAP-7]
okrs: [OKR-3, OKR-5]
invariants: [INV-5, INV-11]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
refined: false
risk: high
---

# E05: Configuration

## Description

Completes the web configurator started in E02: a dry run of a route on a queued document, the history of configuration revisions with rollback, and the removal rules for entries. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

The administrator tries a route before trusting it, and recovers from a wrong configuration by making an earlier revision active again.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | — |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | — |

## Invariants

- **INV-5 — Destination check:** IF a destination folder is missing at routing time, THEN Pointsman shall refuse the route before the first copy.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.

## Done when

- An earlier configuration revision is made active again from the web UI, and routings record the revision that ran them.
- A dry run on a queued document shows what the route would do, without effect.
- An entry whose queue holds documents cannot be removed, and the history keeps past routings readable.

## Boundaries

- Non-goal: role-based access to the configurator; E06 adds it.
- Non-goal: creating and changing inputs, destinations, queues, entries and routes; the configurator does it from E02, and each epic adds its own settings.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E05 (saved notes)
