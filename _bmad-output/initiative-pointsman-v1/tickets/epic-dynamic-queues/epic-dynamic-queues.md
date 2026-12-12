---
type: epic
title: "E04: Dynamic queues"
parent: initiative-pointsman-v1
covers: [E04, CAP-5, CAP-6]
okrs: [OKR-1, OKR-3]
invariants: [INV-4, INV-6, INV-11]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: medium
---

# E04: Dynamic queues

## Description

Delivers nested queues and option lists read from disk, with the configured `input` subfolder created when missing. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person files a document into a project created the same day, without a configuration change.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | — |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | — |

## Invariants

- **INV-4 — When in doubt, nothing:** IF no actor has chosen an entry for a document, THEN Pointsman shall keep the document in its queue.
- **INV-6 — Only the configured subfolder:** Pointsman shall create no folder except the configured subfolder inside an existing option folder.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.

## Done when

- A project created this morning can receive a document this afternoon without a configuration change.
- The configured subfolder is created when missing, and never the project folder itself (INV-6).
- A person finds one project among 62 through search, recents and refresh.

## Boundaries

- Non-goal: dry run, revision history and removal rules; E05 owns them. E04 adds its option lists and exclusions to the web configurator.
- Non-goal: exclusion defaults; exclusions are configured patterns only (INV-11).

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E04 (saved notes)
