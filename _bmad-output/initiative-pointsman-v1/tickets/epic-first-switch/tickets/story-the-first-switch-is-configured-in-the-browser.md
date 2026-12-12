---
id: 1
type: story
title: "The first switch is configured in the browser"
parent: epic-first-switch
covers: [E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-17, E02-REQ-19, E02-REQ-20, E02-REQ-21, E02-REQ-59, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-63, E02-REQ-75, E02-REQ-77, E02-REQ-78, E02-REQ-82, E02-REQ-83, E02-REQ-116, E02-REQ-117, E02-REQ-118, E02-REQ-119, E02-REQ-120, E02-REQ-122, E02-REQ-123, E02-REQ-124, E02-REQ-132, E02-REQ-133]
okrs: []
invariants: [INV-5, INV-8, INV-11]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
after: [4]
refined: true
hitl: false
risk: medium
---

# The first switch is configured in the browser

## Description

From an empty database, the administrator sets destinations, queues, inputs, entries with their routes, and the installation settings in the web configurator, without a TOML file. Each object form saves a whole revision through the validator S4 built: invalid input is refused at its field, warnings show before the save, and each save is live without a restart. Destinations carry their consumer behaviour, deletion, collision, marker and advanced settings.

## Requirements

**Empty start and first run**

- **E02-REQ-01 — Empty start:** WHEN the database holds no configuration revision, the web UI shall show only the configurator, open on an empty configuration.
- **First-run checklist:** WHILE the database holds no revision, the configurator shall show a checklist: destination, queue, input, and entry with its route.
- **Ready:** WHEN every checklist item has an object, the configurator shall say that Pointsman is ready and link to the queue.

**Forms and revisions**

- **E02-REQ-02 — Configurator scope:** The configurator shall let the administrator create, change and remove inputs, destinations, queues, entries and their routes.
- **Settings form:** The configurator shall let the administrator set the minimum free space, the nightly snapshot and its time.
- **Snapshot off warned:** WHEN the administrator turns the nightly snapshot off, the configurator shall warn and save the configuration.
- **E02-REQ-03 — Save adds a revision:** WHEN the administrator saves a valid configuration, Pointsman shall add the configuration as a new active revision with its actor and time.
- **E02-REQ-04 — Live revision:** WHEN a revision becomes active, Pointsman shall use the revision for each later scan, page and routing start, without a restart.
- **E02-REQ-60 — Stale save refused:** IF another revision became active after the configurator page loaded, THEN Pointsman shall refuse the save and show the newer revision.
- **E02-REQ-118 — Ids fixed:** The configurator shall show the id of an object as read-only after the object's first save.
- **Id proposed:** WHEN the administrator types the label of a new object, the configurator shall propose an id derived from the label.
- **E02-REQ-116 — Entry order:** The web UI shall show the entries of a queue in their configuration order.
- **E02-REQ-117 — Move entries:** The configurator shall let the administrator move an entry up or down within its queue.
- **E02-REQ-63 — Configuration only:** The web UI shall show only the inputs, queues, entries and destinations that the active revision declares.

**Validation at the form (the S4 validator)**

- **E02-REQ-06 — All or nothing:** IF a configuration has one or more validation errors, THEN Pointsman shall refuse the whole configuration and keep the active revision.
- **E02-REQ-07 — Errors at their field:** IF Pointsman refuses a configuration from the configurator, THEN the configurator shall show every error at its field.
- **E02-REQ-05, 08, 09, 10, 11, 12, 61, 62, 119, 133 — Same rules as import:** IF a form saves a configuration that breaks a rule of E02-REQ-05, 08 to 12, 61, 62, 119 or 133, THEN Pointsman shall refuse it.
- **E02-REQ-17 — Queue or entry in use:** IF a revision removes a queue holding documents, or a destination or entry a running routing uses, THEN Pointsman shall refuse the revision.
- **E02-REQ-122 — Destination with a copy:** IF a revision removes a destination that holds a present copy of a document not yet routed, THEN Pointsman shall refuse the revision.
- **E02-REQ-19 — Invalid revision shown:** IF the active revision is invalid, THEN the configurator shall show its errors.

**Warnings at the form**

- **E02-REQ-20 — Missing path:** WHEN the administrator saves a configuration, the configurator shall warn about each input or destination path that does not exist.
- **E02-REQ-82 — Staging inside destination:** IF a staging folder lies inside its destination folder, THEN the configurator shall warn the administrator.
- **Staging on another mount:** IF a staging folder and its destination are under different mounts, THEN the configurator shall warn the administrator.
- **E02-REQ-124 — Deletion on a non-taking destination:** IF the administrator allows deletion where the consumer keeps files or is unknown, THEN the configurator shall warn and save the configuration.

**Destination form**

- **E02-REQ-77 — Consumer behaviour:** The configurator shall let the administrator declare each destination's consumer as one that takes files, keeps files, or is unknown.
- **E02-REQ-123 — Unknown by default:** The configurator shall give a new destination the consumer behaviour unknown until the administrator declares another.
- **E02-REQ-78 — Deletion setting:** The configurator shall let the administrator allow, per destination, the deletion of Pointsman's own unchanged copies, off by default.
- **E02-REQ-83 — Collision policy:** The configurator shall let the administrator choose, per destination, to number a clashing file name or to refuse the copy, numbering by default.
- **E02-REQ-21 — Marker file:** WHERE a destination names a marker file, Pointsman shall treat the destination as missing while the marker file is absent.
- **Marker place shown:** WHERE the marker sits in the folder above the destination, the configurator shall show the resolved marker path.
- **E02-REQ-132 — Advanced settings:** The configurator shall offer as advanced destination settings: subfolders watched, file mode, file group and the refusal of clashing names.
- **Advanced opened:** IF an advanced setting differs from its default or carries an error, THEN the configurator shall show the advanced settings open.
- **Consumer tags:** The destination list shall show each destination's consumer behaviour and whether it removes copies without asking.

**Actor, language and requests**

- **E02-REQ-59 — Implicit actor:** WHILE no user exists, Pointsman shall record the implicit actor for every action a person takes.
- **E02-REQ-120 — Language before E06:** WHILE no user exists, the web UI shall use the browser's preferred language among English and French, English by default.
- **E02-REQ-75 — Same-site changes only:** IF a request that changes state comes from a page of another site, THEN Pointsman shall refuse the request.
- **E02-REQ-75 — Nothing changed:** IF Pointsman refuses a request from another site, THEN Pointsman shall change nothing.

## Invariants & Boundaries

- Binding invariants: `INV-5` (destination check, through the marker), `INV-8` (actor recorded), `INV-11` (configuration only)
- Must not change: the validator, the revision store and the import of S4; this story adds forms on top and reuses them.
- Must not change: no dry run, revision history, rollback or removal rules for entries; E05 owns them.
- Must not change: no retention, fingerprint index or option-list settings; E03 and E04 add them.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-01, first run | Fresh `/data`, browser on `/` | Configurator only, with the checklist and "Or import a configuration file" | Browser |
| E02-REQ-02, 03, ready | Add a destination, a queue, an input, an entry with its route | Each save adds a revision with the implicit actor (E02-REQ-59); checklist done; "Pointsman is ready" | Browser, SQLite |
| E02-REQ-04 | Change an input's quiet period, save | Next scan uses it without a restart | Automated test |
| Epic Done when | Configure the first switch in the browser, export | The export imports as the same configuration (S4) | Browser |
| E02-REQ-06, 07, rules | Enter a loop, a duplicate label, an 81-character label, a staging folder inside a watched destination | Each refused at its field; active revision unchanged | Browser, automated tests |
| E02-REQ-17, 122 | Remove a queue holding documents; a destination holding a present copy | Refused, objects and counts listed | Browser |
| E02-REQ-60 | Save in two tabs loaded on the same revision | Second save refused, newer revision shown | Browser |
| E02-REQ-20, 82, staging mount, 124, snapshot off | Missing path, staging inside destination, staging on another mount, deletion on "Not known", snapshot off | Each warning shown; the save goes through | Browser |
| E02-REQ-77, 123, 78, 83, 132, advanced opened | New destination | "Not known" preselected; removal off; "Add a number" by default; Advanced closed, open once a value differs | Browser |
| E02-REQ-21, marker place | Marker in the folder above; marker missing | Resolved path shown; routing refused (S3) | Browser |
| E02-REQ-118, id proposed | Type a label, save, reopen | Id proposed from the label; read-only after the first save | Browser |
| E02-REQ-116, 117 | Move an entry up | New order in the configurator and the queue view | Browser |
| E02-REQ-63 | Queue view after removing an entry | Only declared objects shown | Browser |
| E02-REQ-19 | Invalid active revision | Configurator shows its errors | Automated test |
| E02-REQ-120 | Browser set to French, then German | French UI; English for German | Browser |
| E02-REQ-75 | Cross-site form post to a configuration route | Refused; no revision added | Automated test |

Verify: On an empty database, configure a destination, a queue, an input and an entry with its route in the browser: each save is live and the checklist says Pointsman is ready; enter a loop: it is refused at its field and nothing changes; export: the file imports as the same configuration.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Done when, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (S1), AD-22, AD-23, AD-24, AD-28, AD-30
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections configuration schema, validation codes, `web.routes` (story S1)
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-5, AD-14, AD-20, AD-34
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#configurator
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#destination-form
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#settings
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#first-run
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html, destination form states

## Notes

- This story closes the epic's "Done when": the first switch is set in the browser without a TOML file.
- Snapshot-off warning: Sally's design shows it [ASSUMPTION in EXPERIENCE.md, no requirement behind it]; kept here as a warning that never blocks the save.
- Decision (2026-12-12): the administrator approves this story, with risk medium and the snapshot-off warning kept.
