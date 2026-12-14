---
id: 2
type: story
title: "A document goes into a folder chosen from the disk"
parent: epic-dynamic-queues
covers: [E04-REQ-20, E04-REQ-21, E04-REQ-22, E04-REQ-23, E04-REQ-24, E04-REQ-25, E04-REQ-26, E04-REQ-27, E04-REQ-28, E04-REQ-29, E04-REQ-30, E04-REQ-31, E04-REQ-32, E04-REQ-33, E04-REQ-34, E04-REQ-35, E04-REQ-36, E04-REQ-37, E04-REQ-38, E04-REQ-39, E04-REQ-40]
okrs: [OKR-1]
invariants: [INV-3, INV-6, INV-8, INV-11]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [1]
refined: true
hitl: false
risk: high
---

# A document goes into a folder chosen from the disk

## Description

A person picks one of the folders that a destination holds at that moment, by search or among the recent ones, and the document is copied into it, or into its configured subfolder.

## Requirements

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
- **Two languages:** The web UI shall show every new text in English and in French, with the help of the new settings.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no silent double routing), `INV-6` (only the configured subfolder), `INV-8` (actor recorded), `INV-11` (settings only, no application name)
- Must not change: every destination without folders to choose, and every copy, undo and incident recorded before.
- Not in this story: creating a chosen folder; folders deeper than one level; patterns that Pointsman excludes by itself.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E04-REQ-20, 36, 37, 38 | Settings in both forms; two such destinations in a route; subfolder `a/b`, `..`, `.x`; a wrong pattern | Round trip; refused at the field | Automated test, browser |
| E04-REQ-22, 23, 26 | Folders, a file, a link, `.x`, an excluded one, a name that is not UTF-8; a folder created afterwards | Only the plain folders; the new one after a refresh | Automated test, browser |
| E04-REQ-24, 25, 40 | 62 folders, search with accents, capitals and several words; recents with one deleted | Right matches, recents first; the same without scripts | Automated test, browser |
| E04-REQ-21, 27, 28 | Choose a folder without, then with the subfolder | Copy in the subfolder, verified; rights and group as set | Automated test, container trial |
| E04-REQ-29, 30 | Folder deleted after the page was shown; a forged name with `/`, `..`, hidden, excluded or a link | Refused and named; nothing created or copied | Automated test |
| E04-REQ-31 | Marker missing, no answer | Message in place of the list; other entries work; the page answers within its deadline | Automated test, browser |
| E04-REQ-32, 33 | Copy fails elsewhere after one folder received its copy; then the same folder, then another | Not delivered twice in the same one; question for the other | Automated test |
| E04-REQ-34 | Result, history, undo, incidents, journal | Folder named | Automated test, browser |
| E04-REQ-35 | Delete the chosen folder, then undo, with and without a marker | Copy gone and an incident; refused without a marker | Automated test |
| E04-REQ-39 | Delay with copies in two folders | One incident each, closed when taken | Automated test |
| Stop at any point | Stop at each file operation and write of such a routing | As for another destination; no chosen folder created | Automated test |
| Upgrade | Database of 0.8.0 with copies in every state | Same rows, same behaviour | Automated test, container trial |

Verify: Create a folder among the folders of the destination, open a document: the new folder is in the list without a configuration change. Search it with a part of its name, choose it: the copy is in its configured subfolder, which Pointsman created. Undo: the copy is gone. Unmount the destination: the list says so, and the other entries still work.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-dynamic-queues/epic-dynamic-queues.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-5, AD-6, AD-10, AD-11, AD-15, AD-34, AD-35
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#reserved-for-later-epics

## Notes

- Assumption: the list shows every folder, with no limit; 62 exist in the reference installation.
- Assumption: without a marker, a chosen folder that is gone cannot be told from a share that is not mounted: an undo is refused, as today.
- Assumption: `@eaDir` or a recycle folder needs an exclusion pattern; the help gives it as an example.
- Risk high: the place of a copy is no longer its destination alone.
