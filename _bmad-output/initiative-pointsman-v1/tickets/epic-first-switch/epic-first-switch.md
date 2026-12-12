---
type: epic
title: "E02: First switch"
parent: initiative-pointsman-v1
covers: [E02, CAP-1, CAP-2, CAP-4, CAP-5, CAP-6, CAP-7, CAP-14]
okrs: [OKR-1, OKR-2]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-7, INV-8, INV-9, INV-11, INV-13]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/prd-epic-first-switch/prd-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/ux-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
refined: false
risk: high
---

# E02: First switch

## Description

Delivers intake from one or more inputs, a queue per input, and a web configurator for the inputs, destinations, queues, entries and routes it introduces, with TOML import and export on the same page (AD-20); documents are triaged in the web UI with a preview. Destinations declare their consumer's behaviour and whether Pointsman may delete copies there; partly delivered documents keep their delivered copies and a re-route delivers only the missing ones. Routings are real from E02, so it also carries the minimal duplicate guard and the nightly snapshot of `/data` with its restore procedure. It sets the queue model, the configuration format and the journal that later epics extend. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person routes a scanned invoice to Kesh and Paperless with one choice, copies verified, instead of copying it by hand.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | — |
| OKR-2 | Documents found missing downstream (Kesh reconciliation, project review) per month | "regularly" | ≤ 1 | 0 over 3 months | 0 over 6 months | The administrator's note at each Kesh reconciliation and project review | — |

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall remove the copies it may remove, keep the document queued, and track copies left downstream.
- **INV-2 — Verified release:** Pointsman shall release the original of a document only after it verifies every copy against the fingerprint.
- **INV-3 — No silent double routing:** IF the fingerprint of a document is in the fingerprint index, THEN Pointsman shall hold the document until a person confirms the routing.
- **INV-4 — When in doubt, nothing:** IF no actor has chosen an entry for a document, THEN Pointsman shall keep the document in its queue.
- **INV-5 — Destination check:** IF a destination folder is missing at routing time, THEN Pointsman shall refuse the route before the first copy.
- **INV-7 — Stable files only:** IF a file in an input is still being written, THEN Pointsman shall not take the file.
- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-9 — No hidden half route:** IF Pointsman restarts during a route, THEN Pointsman shall report the route as incomplete.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.

## Done when

- A scanned invoice reaches Kesh and Paperless from one choice, copies verified (INV-1, INV-2).
- A file dropped twice is held until a person confirms (INV-3).
- A restore from the nightly snapshot holds every document not yet routed.
- A route that fails after some copies are delivered keeps the document queued as partly delivered, and a re-route delivers only the missing copies (INV-1).
- A restart during a route reports it as incomplete (INV-9).
- A file still being written in the input is not taken (INV-7).
- A route to a missing destination is refused before the first copy and the document stays queued (INV-5).
- Each routing appears in the journal with its actor (INV-8).
- On an empty database, the web UI opens the configurator; the administrator sets an input, two destinations, a queue, an entry and its route there, without a TOML file.
- An invalid configuration (a destination or staging folder nested with an input, a missing destination, a duplicate name) is refused, from the configurator or an import, with each error and its field or line.
- A configuration exported as TOML and imported again gives the same configuration.

## Boundaries

- Non-goal: dry run, revision history with rollback, and removal rules for entries; E05 owns them.
- Non-goal: settings of retention, fingerprints, option lists and exclusions; E03 and E04 add them to the configurator.
- Non-goal: retention, undo, trash, incidents and the fingerprint index with its retention; E03 owns them (E02 carries only the minimal guard).
- Non-goal: nested queues and option lists; E04 owns them.
- Non-goal: OKR readings; they start after E06. Routings in E02 are real copies, not trials.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E02 (saved notes)

## Notes

- Decision (2026-12-11): the administrator accepts the joint recommendations of John, Sally and Winston on E02-OQ-1, 4, 5, 6, 8, 9, 10, 12, 13, 16, 17, 18, 19 and 20, as written in the epic PRD.
- Decision (2026-12-11): zero-byte files are not taken; they carry no information (E02-OQ-7).
- Decision (2026-12-11): scanners write to their own folders, outside `A_traiter`; intake takes top-level files only and ignores subfolders (E02-OQ-11, E02-REQ-25).
- Decision (2026-12-11): anyone on the local network may configure Pointsman during the trial period before E06 (E02-OQ-14).
- Decision (2026-12-11): entries show in configuration order, with move up and move down in the configurator (E02-OQ-15).
- Decision (2026-12-11): iPad Safari shows the whole PDF in the preview (E02-OQ-3).
- Waits on the administrator's NAS trial on 2026-12-12 because: whether Paperless ignores `.pointsman-*.part` files and whether the shares accept hard links decides S3 (E02-OQ-2).
- Decision (2026-12-11): configuration and intake follow the architecture spine: AD-5 and AD-20 (OQ-3), AD-7 (OQ-4); exact keys are settled at E02 refinement.
- Open question: do Paperless and Kesh ignore `.pointsman-*.part` files in their folders, and does the iPad preview show a whole PDF? Owners per the architecture spine, Open questions; before E02 is refined.
- Decision (2026-12-11): until E06, the journal records one implicit actor for every routing (AD-14, INV-8).
- Decision (2026-12-12): the administrator accepts the joint recommendations on E02-OQ-21..29: staging and verifying every copy before publishing, with keeping and unknown destinations published last (AD-11, E02-OQ-23b); for another entry on a partly delivered document, a choice per copy with "leave" preselected and one confirmation (E02-OQ-23a); "same entry" compares by destination (E02-OQ-23c); allowing deletion on a non-taking destination warns, never refuses, and confirmed removal of a copy left downstream is in E02 (E02-OQ-21).
- Decision (2026-12-12): the pending destination settings are kept as advanced settings: `watches_subfolders`, `file_mode` and `file_group`, `on_name_taken = "refuse"`, and retention floors (E02-OQ-29, WF-C3, RM-M2).
- Decision (2026-12-12): default values: 1 GiB minimum free space on `/data`, 5 minutes per copy, 7-day reappearance window, nightly snapshot at 02:30, journal kept 365 days (E02-OQ-26).
- Decision (2026-12-12): no discard exit for a held duplicate in E02; it waits until a person confirms (E02-OQ-24). No "take it anyway" for a possibly incomplete file; it is fixed at the source (E02-OQ-25).
- Decision (2026-12-12): story order S4, S2, S5, S6, S3, S1, so that the snapshot exists before the first real routing and routing runs on an imported configuration first (E02-OQ-27, E02-OQ-28).
- Decision (2026-12-12): open configuration and one-tap routing without confirmation still hold before E06 (E02-OQ-22); the success banner stays until the next action (UX Q-13).
