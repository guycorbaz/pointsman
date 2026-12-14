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
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
refined: true
risk: high
---

# E04: Dynamic queues

## Description

Delivers nested queues and option lists read from disk, with the configured `input` subfolder created when missing. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person files a document into a project created the same day, without a configuration change.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | S1, S2 |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | S1 |

## Invariants

- **INV-4 — When in doubt, nothing:** IF no actor has chosen an entry for a document, THEN Pointsman shall keep the document in its queue.
- **INV-6 — Only the configured subfolder:** Pointsman shall create no folder except the configured subfolder inside an existing option folder.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.

## Requirements

### A queue behind an entry

- **E04-REQ-01 — Entry that opens a queue:** The configuration shall let an entry either follow a route or open a queue, never both.
- **E04-REQ-02 — Document moved (INV-4):** WHEN a person chooses an entry that opens a queue, Pointsman shall move the document to that queue and copy nothing.
- **E04-REQ-03 — Same document next:** WHEN a document has moved, the web UI shall show that document in its new queue.
- **E04-REQ-04 — Hold and copies kept:** Pointsman shall keep the hold and the delivered copies of a document that moves.
- **E04-REQ-05 — Way back:** WHILE a document waits in a queue that an entry opened for it, the web UI shall offer to send it back to the queue it came from.
- **E04-REQ-06 — Queue before gone:** IF the queue that a document came from no longer exists, THEN the web UI shall not offer the way back.
- **E04-REQ-07 — Move recorded:** WHEN a document moves or goes back, the journal shall record the person, both queues and the entry.
- **E04-REQ-08 — Choice out of date:** IF the document left its queue or is being routed when a person chooses, THEN Pointsman shall change nothing and show the current state.
- **E04-REQ-09 — Undo after a move:** WHEN a routing is undone, Pointsman shall return the document to the queue where its entry was chosen, with its way back.
- **E04-REQ-10 — Opened queue checked:** IF an entry opens an unknown queue or its own queue, THEN Pointsman shall refuse the configuration.
- **E04-REQ-11 — Queue in use:** IF a configuration removes a queue where documents wait, THEN Pointsman shall refuse it, also when the queue is fed by entries only.
- **E04-REQ-12 — Back to the queue before:** WHEN a document that came by a move was routed or discarded and its queue offers no other document, the web UI shall go on with the queue that the document came from.

### A folder chosen for each document

- **E04-REQ-20 — Destination with folders to choose:** The configuration shall let a destination deliver into one of the folders that its own folder contains, chosen by a person for each document.
- **E04-REQ-21 — Subfolder:** WHERE such a destination names a subfolder, Pointsman shall deliver into that subfolder of the chosen folder.
- **E04-REQ-22 — Read when shown (OKR-1):** WHEN a person opens a document, the web UI shall list the folders that exist at that moment.
- **E04-REQ-23 — What is listed:** The list shall hold the folders directly inside the destination, without links, names that start with a dot, and names that match an exclusion pattern.
- **E04-REQ-24 — Search:** WHEN a person types in the search field, the web UI shall show the folders whose name contains every typed word, whatever the case, the accents, and the hyphens or underscores.
- **E04-REQ-25 — Recent folders:** The web UI shall show first the five folders chosen most recently that still exist.
- **E04-REQ-26 — Refresh:** The web UI shall offer to read the folders again.
- **E04-REQ-27 — One choice:** WHEN a person chooses a folder, Pointsman shall start the routing of the entry with that folder.
- **E04-REQ-28 — Subfolder created (INV-6):** IF the subfolder is missing in the chosen folder, THEN Pointsman shall create it with the group and the rights that the destination sets for its files.
- **E04-REQ-29 — Chosen folder never created (INV-6):** IF the chosen folder no longer exists, THEN Pointsman shall refuse the routing, name the folder and copy nothing.
- **E04-REQ-30 — Only a listed folder:** IF the chosen name is not in the list at the start of the routing, THEN Pointsman shall refuse it.
- **E04-REQ-31 — List not readable:** IF the destination does not answer or its marker is missing, THEN the web UI shall say so in place of the list and keep the other entries usable.
- **E04-REQ-32 — One copy per folder (INV-3):** Pointsman shall count a delivered copy for its chosen folder only, so that another folder is another place.
- **E04-REQ-33 — Other folder chosen:** IF a document has a copy in one folder and a person chooses another, THEN the web UI shall ask what becomes of the first copy, as for another entry.
- **E04-REQ-34 — Folder named (INV-8):** The result, the history, the undo, the incidents and the journal shall name the chosen folder.
- **E04-REQ-35 — Folder gone since:** IF the chosen folder no longer exists while the destination is available, THEN Pointsman shall treat its copy as gone.
- **E04-REQ-36 — One such destination per route:** IF a route has two destinations with folders to choose, THEN Pointsman shall refuse the configuration.
- **E04-REQ-37 — Settings in both forms:** The configurator and the TOML file shall carry the choice, the subfolder and the exclusion patterns, with their help.
- **E04-REQ-38 — Subfolder name:** IF the subfolder is not one plain folder name, THEN Pointsman shall refuse the configuration.
- **E04-REQ-39 — Delay in chosen folders:** WHERE such a destination has a delay, Pointsman shall watch the copies in every chosen folder.
- **E04-REQ-40 — Without scripts:** The web UI shall let a person search, refresh and choose without scripts.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | An entry opens another queue | E04-REQ-01, E04-REQ-02, E04-REQ-03, E04-REQ-04, E04-REQ-05, E04-REQ-06, E04-REQ-07, E04-REQ-08, E04-REQ-09, E04-REQ-10, E04-REQ-11, E04-REQ-12 | INV-4, INV-11 | OKR-3 |
| **S2** | A document goes into a folder chosen from the disk | E04-REQ-20, E04-REQ-21, E04-REQ-22, E04-REQ-23, E04-REQ-24, E04-REQ-25, E04-REQ-26, E04-REQ-27, E04-REQ-28, E04-REQ-29, E04-REQ-30, E04-REQ-31, E04-REQ-32, E04-REQ-33, E04-REQ-34, E04-REQ-35, E04-REQ-36, E04-REQ-37, E04-REQ-38, E04-REQ-39, E04-REQ-40 | INV-3, INV-6, INV-8, INV-11 | OKR-1 |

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

## Notes

- Decision (2026-12-14): the administrator confirms successive filing, "entries, then the projects queue, then the exact project", and asks for the next release once this epic is built.
- Assumption (2026-12-14): the folders to choose belong to a destination, not to a separate `[[option_list]]` object. The destination already says how its files are treated: consumer, removal, marker, staging, rights, time limit. S2 replaces the reserved key in the spine and the contract.
- Assumption (2026-12-14): the administrator asked to go on without questions up to this epic; the split in two stories, in the order S1, S2, was told to them.
- Assumption: a subfolder that Pointsman created stays after an undo, also when it is empty. Pointsman deletes only its own copies.
- Open question: does the synchronisation tool of the reference installation pass on the files that a container writes into a project? It misses the deletions of a container. Owner: administrator; to be tried with the first document filed into a project.
