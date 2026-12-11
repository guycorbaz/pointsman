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

Delivers the route editor in the web UI, validation, and a dry run on a queued document. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

The administrator creates, changes and removes routes from the web UI, without importing a TOML file.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | — |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | — |

## Invariants

- **INV-5 — Destination check:** IF a destination folder is missing at routing time, THEN Pointsman shall refuse the route before the first copy.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.

## Done when

- Every route in use today can be created, changed and removed from the web UI, without importing a TOML file.
- An invalid configuration (loop, missing destination, duplicate name) is refused with the line to fix.
- A dry run on a queued document shows what the route would do, without effect.
- An entry whose queue holds documents cannot be removed, and the history keeps past routings readable.

## Boundaries

- Non-goal: role-based access to the editor; E06 adds it.
- Non-goal: settings added by later epics; each later epic extends the editor and its validation.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E05 (saved notes)
