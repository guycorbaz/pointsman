---
id: 4
type: story
title: "The configuration travels as TOML"
parent: epic-first-switch
covers: [E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19, E02-REQ-20, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-73, E02-REQ-82, E02-REQ-119, E02-REQ-124, E02-REQ-133]
okrs: []
invariants: [INV-11, INV-12]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/pointsman.example.toml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html
after: ['1.2']
refined: true
hitl: false
risk: medium
---

# The configuration travels as TOML

## Description

The administrator imports a TOML configuration on the `/config` page, checked by the one validator the browser configurator (S1) will reuse, and exports the active revision again; an invalid file is refused with every error and its line, and nothing changes. The story builds the configuration core every later E02 story runs on: configuration types, the validator, the path check, the revision store with migration 0001, the journal writer and the implicit actor.

## Requirements

**Import and export**

- **E02-REQ-13 — Export:** WHEN the administrator asks for an export, Pointsman shall give the active revision as a TOML file.
- **E02-REQ-14 — Check before adding:** WHEN the administrator imports a TOML file, Pointsman shall validate the file before it adds a revision.
- **E02-REQ-14 — Import adds a revision:** WHEN the administrator confirms a valid import, Pointsman shall add the file as the new active revision with the actor and the time.
- **E02-REQ-15 — Round trip:** WHEN the administrator imports an unchanged export, Pointsman shall make the active configuration equal to the exported revision.
- **E02-REQ-73 — Identical import:** IF an imported file equals the active revision, THEN Pointsman shall report that nothing changed.
- **E02-REQ-73 — No empty revision:** IF an imported file equals the active revision, THEN Pointsman shall add no revision.
- **E02-REQ-16 — Syntax error:** IF an imported file has a TOML syntax error, THEN Pointsman shall refuse the file.
- **E02-REQ-16 — Unknown key:** IF an imported file has an unknown key, THEN Pointsman shall refuse the file.
- **E02-REQ-16 — Schema:** IF an imported file has a missing or unknown `schema`, THEN Pointsman shall refuse the file.
- **Size limit:** IF an imported file exceeds 1 MiB, THEN Pointsman shall refuse the file before validation.
- **E02-REQ-18 — Repair import:** Pointsman shall offer a command-line import that uses the same validation as the web import.
- **E02-REQ-60 — Stale import:** IF another revision became active after the import was checked, THEN Pointsman shall refuse the import and show the newer revision.

**Validation**

- **E02-REQ-06 — All or nothing:** IF a configuration has one or more validation errors, THEN Pointsman shall refuse the whole configuration.
- **E02-REQ-06 — Active revision kept:** IF Pointsman refuses a configuration, THEN Pointsman shall keep the active revision unchanged.
- **E02-REQ-07 — Every error located:** IF Pointsman refuses an imported file, THEN Pointsman shall list every error with its line and key path.
- **E02-REQ-05 — No copy loop:** IF an input path and a destination or staging path are equal or nested in either direction, THEN Pointsman shall refuse the configuration.
- **E02-REQ-61 — Separate inputs:** IF two inputs have the same path, or one input path lies inside another, THEN Pointsman shall refuse the configuration.
- **E02-REQ-62 — Absolute paths:** IF an input or destination path is not absolute, THEN Pointsman shall refuse the configuration.
- **E02-REQ-62 — Outside the store:** IF an input or destination path lies inside the internal store, THEN Pointsman shall refuse the configuration.
- **E02-REQ-08 — Unique ids:** IF two objects of the same kind have the same id, THEN Pointsman shall refuse the configuration.
- **E02-REQ-09 — Known references:** IF an input, entry or route refers to an undeclared queue or destination, THEN Pointsman shall refuse the configuration.
- **E02-REQ-10 — Unique labels:** IF two entries of the same queue have the same label, THEN Pointsman shall refuse the configuration.
- **E02-REQ-11 — Described entries:** IF an entry has no label, no description, or a description longer than one line, THEN Pointsman shall refuse the configuration.
- **E02-REQ-12 — Route copies something:** IF a route holds no copy action, THEN Pointsman shall refuse the configuration.
- **E02-REQ-119 — Text limits:** IF a label exceeds 80 characters, a description 200 characters or an id 48 characters, THEN Pointsman shall refuse the configuration.
- **E02-REQ-133 — Watched subfolders:** IF a destination watches subfolders and its staging folder lies inside it, THEN Pointsman shall refuse the configuration.

**Warnings, shown before the administrator confirms an import**

- **E02-REQ-20 — Missing path:** WHEN Pointsman checks an import, Pointsman shall warn about each input or destination path that does not exist.
- **E02-REQ-82 — Staging inside destination:** IF a staging folder lies inside its destination folder, THEN Pointsman shall warn the administrator.
- **Staging on another mount:** IF a staging folder and its destination are under different mounts, THEN Pointsman shall warn the administrator.
- **E02-REQ-124 — Deletion on a non-taking destination:** IF deletion is allowed where the consumer keeps files or is unknown, THEN Pointsman shall warn and accept the configuration.

**Start and empty database**

- **E02-REQ-19 — Invalid at start:** IF the active revision is invalid at start, THEN Pointsman shall show the configuration page with the errors.
- **Empty database:** WHILE no revision exists, Pointsman shall redirect every page except `/config`, `/health` and the assets to `/config`.
- **Example configuration:** The repository shall ship an example configuration that imports without error and holds placeholders only.

## Invariants & Boundaries

- Binding invariants: `INV-11` (configuration only), `INV-12` (no secrets shipped)
- Must not change: no browser forms for inputs, destinations, queues, entries or routes; S1 owns them and reuses this validator.
- Must not change: no intake, queue or routing; S2 and S3 own them. The checks that a removed queue, destination or entry holds no documents (E02-REQ-17, E02-REQ-122) are verified in S2, S3 and S1, once documents and routings exist.
- Must not change: the release pipeline of E01.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| Empty database | Fresh `/data`, browser on `/` | Redirect to `/config`, which offers the import | Browser |
| E02-REQ-14 | Import the example configuration, confirm | "Imported. Active revision is now 1."; journal holds the revision with the implicit actor | Browser, SQLite |
| E02-REQ-13, 15 | Export, then import the exported file | Same configuration; "No change from the active configuration"; no revision added (E02-REQ-73) | Browser, SQLite count |
| E02-REQ-05, 08, 09 | File with a loop, a duplicate id and an unknown destination | Three errors, each with its line and key path; nothing saved; active revision unchanged (E02-REQ-06, 07) | Browser |
| E02-REQ-10, 11, 12, 61, 62, 119, 133 | One file per rule breaking it | Each refused with the matching `config-<code>` message and line | Automated tests |
| E02-REQ-16 | Syntax error; unknown key; no `schema`; `schema = 99` | Each refused, located | Automated tests |
| Size limit | 2 MiB file | Refused before validation | Automated test |
| E02-REQ-20, 82, 124, staging mount | Valid file with a missing path, staging inside its destination, deletion on an unknown consumer, staging on another mount | Four warnings listed; the import can still be confirmed | Browser |
| E02-REQ-60 | Check a file in two tabs, confirm in one, then in the other | Second confirmation refused, newer revision shown | Browser |
| E02-REQ-18 | `pointsman config import -` with a valid, then an invalid file | Valid one becomes active; invalid one prints every error with its line and exits non-zero | CLI |
| E02-REQ-19 | Start with an invalid active revision (made through the database) | `/config` shows the errors | Browser |
| INV-12 | Read the example configuration and the export | Placeholders only; no password, token or personal path | Review |

Verify: Import the example configuration on an empty database: it becomes revision 1; export it and import it again: nothing changes; import a file with a loop, a duplicate id and a missing destination: three located errors and the active revision unchanged.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (configuration core, S4), Data schema and migrations, AD-21, AD-22, AD-23, AD-24, AD-28, AD-30, AD-33
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections configuration schema, validation codes, `/config` routes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-5, AD-14, AD-20
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#import-and-export
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html, section "Import and export"

## Notes

- Decision (2026-12-12, Sofia): E02-REQ-17 and E02-REQ-122 move out of S4 into S2 and S3, where documents and routings first exist, and stay in S1; E02-REQ-19 is also verified by S2 (no intake) and S3 (no routing) while the active revision is invalid.
- The configuration core (validator, path check, revision store, journal writer, implicit actor, `auth::may` stub) is shared by every later story; S1 adds only forms on top of it.
- Decision (2026-12-12): the administrator approves this story, with risk medium.
