---
id: 3
type: story
title: "One choice copies to every destination, verified"
parent: epic-first-switch
covers: [E02-REQ-17, E02-REQ-19, E02-REQ-38, E02-REQ-41, E02-REQ-42, E02-REQ-43, E02-REQ-44, E02-REQ-45, E02-REQ-46, E02-REQ-47, E02-REQ-48, E02-REQ-49, E02-REQ-50, E02-REQ-51, E02-REQ-52, E02-REQ-53, E02-REQ-54, E02-REQ-55, E02-REQ-56, E02-REQ-57, E02-REQ-58, E02-REQ-66, E02-REQ-67, E02-REQ-68, E02-REQ-72, E02-REQ-74, E02-REQ-79, E02-REQ-80, E02-REQ-81, E02-REQ-84, E02-REQ-85, E02-REQ-86, E02-REQ-87, E02-REQ-88, E02-REQ-89, E02-REQ-90, E02-REQ-91, E02-REQ-92, E02-REQ-95, E02-REQ-96, E02-REQ-97, E02-REQ-109, E02-REQ-110, E02-REQ-111, E02-REQ-114, E02-REQ-122, E02-REQ-125, E02-REQ-126, E02-REQ-128, E02-REQ-134, E02-REQ-135]
okrs: [OKR-1, OKR-2]
invariants: [INV-1, INV-2, INV-3, INV-5, INV-8, INV-9]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
after: [2, 5, 6]
refined: true
hitl: true
risk: high
---

# One choice copies to every destination, verified

## Description

A person chooses one entry and Pointsman checks every destination, stages and verifies each copy, publishes it under its final name by rename without replace, releases the original and journals the routing with its actor. A refusal, a failure, a restart or a hung share leaves nothing untracked: copies left downstream make the document partly delivered, and the same destinations get only their missing copies on re-route. Held documents route only after a person confirms. The administrator runs the first real routing on the NAS, to Kesh and Paperless.

## Requirements

**Choosing an entry**

- **E02-REQ-42 — One choice:** WHEN a person chooses an entry for a claimed document, Pointsman shall run the entry's route on that document.
- **E02-REQ-41 — Moved document refused:** IF a person chooses an entry for a document no longer queued, THEN Pointsman shall refuse the choice.
- **E02-REQ-41 — State shown:** IF Pointsman refuses a choice on a document no longer queued, THEN the web UI shall show the document's state.
- **E02-REQ-95 — Confirm before routing:** IF a person chooses an entry for a held document, THEN Pointsman shall route the document only after the person confirms.
- **E02-REQ-96 (OKR-2) — Confirmation journaled:** WHEN a person confirms a held document, Pointsman shall record the confirmation and its actor in the journal.
- **E02-REQ-97 — Person only:** Pointsman shall accept the confirmation of a held document only from a person.
- **E02-REQ-55 — One routing at a time:** WHILE a routing runs, Pointsman shall hold each further chosen routing until the running routing ends.
- **E02-REQ-19 — No routing on an invalid revision:** IF the active revision is invalid, THEN Pointsman shall run no routing until a valid revision is active.

**Destination check (INV-5)**

- **E02-REQ-43 — Check first:** WHEN a routing starts, Pointsman shall check that every destination of the route exists and accepts writes, before the first copy.
- **E02-REQ-85 — Marker above:** WHERE a destination places its marker file in the destination's parent folder, Pointsman shall check the marker file in that parent folder.
- **Staging on the destination's mount:** IF a staging folder and its destination are under different mounts, THEN Pointsman shall refuse the routing.
- **E02-REQ-44 — Refusal:** IF a destination check fails, THEN Pointsman shall refuse the routing before the first copy.
- **E02-REQ-44 — Document kept:** IF Pointsman refuses a routing, THEN Pointsman shall keep the document in its queue.

**Copies**

- **E02-REQ-46 — Ordered preparation:** Pointsman shall prepare and verify the copies of a route in their configured order.
- **E02-REQ-47 — Temporary name:** Pointsman shall write each copy under a temporary name.
- **E02-REQ-74 — Staging folder:** WHERE a destination names a staging folder, Pointsman shall write that destination's temporary copies in the staging folder.
- **E02-REQ-134 — File mode and group:** WHERE a destination sets a file mode or a file group, Pointsman shall give each copy that mode and group before it publishes the copy.
- **E02-REQ-48 — Verified copy:** Pointsman shall verify each copy by comparing the copy's SHA-256 with the document's fingerprint.
- **E02-REQ-125 — Publish order:** WHEN every copy of a routing is verified, Pointsman shall publish copies for consumers that take files first, then the others.
- **Publish by rename:** Pointsman shall give a verified copy its final name by a rename that never replaces an existing file.
- **E02-REQ-49 — Same file present:** IF the final name exists in a destination with the document's fingerprint, THEN Pointsman shall count the copy as done.
- **E02-REQ-91 — Already there shown:** IF a copy step found the same file already present, THEN Pointsman shall report the file as already there.
- **E02-REQ-91 — Already there kept:** Pointsman shall exclude a file found already present from every deletion.
- **E02-REQ-50 — Never overwrite:** IF the final name exists with other content, THEN Pointsman shall add ` (2)`, ` (3)` or the next free number before the extension.
- **E02-REQ-84 — Name taken:** WHERE a destination refuses clashing names, IF the final name exists with other content, THEN Pointsman shall fail the copy.
- **E02-REQ-109 — Step deadline:** IF a copy step runs longer than the step deadline, THEN Pointsman shall fail the step.
- **E02-REQ-128 — Deadline default:** Pointsman shall use a step deadline of 5 minutes per copy unless the administrator sets another for the destination.
- **Rename unsupported:** IF the rename without replace fails as unsupported, THEN Pointsman shall fail the step and remove its temporary file.

**Success**

- **E02-REQ-53 — Release:** WHEN Pointsman has verified every copy of a routing, Pointsman shall release the original.
- **E02-REQ-53 — Routed:** WHEN Pointsman has verified every copy of a routing, Pointsman shall set the document to routed.
- **E02-REQ-54 — Original kept:** Pointsman shall keep each released original in the internal store until E03 adds retention.
- **E02-REQ-135 — Success shown:** WHEN a routing ends with every copy verified, the web UI shall show the success message until the person's next action.
- **E02-REQ-38 — Next document:** WHEN a routing ends with every copy verified, the web UI shall show the next unclaimed document of the same queue.
- **E02-REQ-87 — Routed means delivered, UI:** The web UI shall describe a routed document as delivered and verified, never as accepted by a consumer.
- **E02-REQ-87 — Routed means delivered, documentation:** The documentation shall describe a routed document as delivered and verified, never as accepted by a consumer.

**Failure and copies left downstream (INV-1)**

- **E02-REQ-51 — Delete what it may:** IF a copy fails or fails verification, THEN Pointsman shall delete this routing's matching copies it may delete.
- **E02-REQ-51 — Back to its queue:** IF a copy fails or fails verification, THEN Pointsman shall return the document to its queue.
- **E02-REQ-79 — No deletion without leave:** IF a destination does not allow deletion, THEN Pointsman shall delete no copy there without a person's confirmation.
- **E02-REQ-52 — Copies left reported:** IF Pointsman cannot or may not delete a copy of a failed routing, THEN Pointsman shall name that destination in the failure report.
- **E02-REQ-45 — Reason shown:** IF Pointsman refuses or fails a routing, THEN the web UI shall show the person the destination concerned and the reason.
- **E02-REQ-72 — Same document after a failure:** IF a routing is refused or fails, THEN the web UI shall keep the same document on screen with its entries enabled.
- **E02-REQ-81 — Copy-left wording:** WHERE a destination's consumer keeps files or is unknown, the web UI shall say that a copy left or gone may already have been taken.
- **E02-REQ-88 (OKR-2) — Partly delivered:** IF a routing ends failed or incomplete with copies left downstream, THEN Pointsman shall keep the document queued as partly delivered, with each delivered copy.
- **E02-REQ-89 — Delivered copies shown:** WHILE a document is partly delivered, the web UI shall show each destination that holds a copy of it.
- **E02-REQ-90 — Missing copies only:** WHEN an entry's route covers every destination holding a delivered copy, Pointsman shall copy a partly delivered document only to the other destinations.
- **E02-REQ-126 — Another entry:** IF the chosen route leaves out a delivered copy's destination, THEN the web UI shall ask once to leave or remove each, "leave" preselected.
- **E02-REQ-80 — Confirmed removal:** WHEN a person confirms the removal of a copy left downstream, Pointsman shall delete the copy only if it still matches the fingerprint.

**Restart (INV-9)**

- **E02-REQ-56 — Incomplete recorded:** IF Pointsman restarts during a routing, THEN Pointsman shall record the routing as incomplete.
- **E02-REQ-56 — Back to its queue:** IF Pointsman restarts during a routing, THEN Pointsman shall return the document to its queue.
- **E02-REQ-57 — Temporary files removed:** IF Pointsman restarts during a routing, THEN Pointsman shall delete the temporary files of that routing in its destinations.
- **E02-REQ-92 — Published before recorded:** IF Pointsman restarts after it publishes a copy and before it records the copy, THEN Pointsman shall record that copy as delivered.

**Journal, history and health**

- **E02-REQ-58 — Routing journaled:** WHEN a routing ends, Pointsman shall record the document, entry id and label, actor, revision, outcome and time in the journal.
- **E02-REQ-66 (OKR-1) — Documents routed:** WHEN a routing ends with every copy verified, Pointsman shall record exactly one routing-done event for the document.
- **E02-REQ-67 (OKR-1) — Triage time:** Pointsman shall record the time a person opens a document and the time the person's routing starts.
- **E02-REQ-114 (OKR-1) — Without identity:** Pointsman shall keep each triage time without the identity of the person who triaged.
- **E02-REQ-68 — Recent routings:** The web UI shall list the latest routings with document name, entry, outcome, actor and time.
- **E02-REQ-110 — Running routing shown:** WHILE a routing runs, the queue overview shall show the age of the running routing.
- **E02-REQ-111 — Stuck executor:** IF a routing runs longer than the routing alarm time, THEN Pointsman's health status shall report a fault.

**Configuration and documentation**

- **E02-REQ-17 — Routing keeps its references:** IF a revision removes a destination or entry a running routing uses, THEN Pointsman shall refuse the revision.
- **E02-REQ-122 — Destinations keep their copies:** IF a revision removes a destination that holds a present copy of a document not yet routed, THEN Pointsman shall refuse the revision.
- **E02-REQ-86 — Destination contract:** The documentation shall state the destination contract: what Pointsman guarantees to every consumer and what the installer must check.

## Invariants & Boundaries

- Binding invariants: `INV-1` (all or nothing, restated), `INV-2` (verified release), `INV-3` (no silent double routing), `INV-5` (destination check), `INV-8` (actor recorded), `INV-9` (no hidden half route)
- Must not change: no undo, retention, trash or incidents; E03 owns them. Released originals are kept, never purged, in E02.
- Must not change: no hard link at any destination (administrator's decision, 2026-12-12); hard links stay inside `/data` for the snapshot only.
- Must not change: no browser forms for destinations; S1 adds them. Until S1, destination settings come by TOML import.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-42, 53, 58, 66 | On the NAS, route a scanned invoice to Kesh and Paperless | Both receive it under its name, hash equal to the fingerprint; Paperless takes it; one `routing.done` with actor and revision; document routed | NAS, Paperless, SQLite |
| E02-REQ-135, 38, 87 | Same routing in the browser | "Delivered and verified" message until the next tap; next document of the queue shown | Browser |
| E02-REQ-43, 44, 85, staging mount | Destination folder removed; marker removed (in folder, in parent); staging on another mount | Routing refused before any write; reason and destination shown; document stays (E02-REQ-45, 72) | Fault tests, browser |
| E02-REQ-47, 74, 48, 125, publish by rename | Route to a destination with a staging folder | `.pointsman-*.part` only in staging; final name appears in one step; takes destinations published first | Fault tests |
| E02-REQ-49, 91 | Final name already present with the same content, then a later step fails | Reported "already there"; the file is untouched by the rollback | `already_present_never_deleted` |
| E02-REQ-50, 84 | Final name present with other content; policy `suffix`, then `refuse` | ` (2)` added, existing file unchanged; then step fails `name_taken` | Fault tests |
| E02-REQ-51, 79, 52, 81, 88, 89 | Second publish fails; first destination with and without `allow_delete` | With leave: first copy removed, document queued. Without: copy kept, named in the report with "may already have been taken", document partly delivered | Fault tests, browser |
| E02-REQ-90, 126, 80 | Re-route a partly delivered document with the same destinations; with another entry; confirm removal of a changed copy | Only the missing copy published; per-copy choice with "leave" preselected; changed copy left untouched | Fault tests, browser |
| E02-REQ-109, 128, 111, 110 | Publish blocks past 5 minutes | Step failed (`uncertain`, probed later); overview shows the running age; `/health` stalled past the alarm time | Fault tests |
| Rename unsupported | `renameat2` fails with `EINVAL`, then `EXDEV` | Step failed `publish_unsupported`; `.part` removed; no hard link | `rename_unsupported_fails_publish` |
| E02-REQ-56, 57, 92 | Stop after a stage; stop between publish and commit; same with the file taken before restart | Routing incomplete, `.part` removed; copy recorded `present` or `gone`; re-route skips that destination | Fault tests |
| E02-REQ-95, 96, 97 | Route a held duplicate without, then with confirmation | First refused `hold_unconfirmed`; second journals `document.confirmed` with the person, then routes | Fault test, browser |
| E02-REQ-41, 55 | Choose on a document routed in another tab; two choices at once | Refused with the document's state; second waits for the first | Browser, automated test |
| E02-REQ-67, 114 | Route three documents | Triage times recorded per day, with no actor | SQLite |
| E02-REQ-68 | Open recent routings | Latest routings with document name, entry, outcome, actor, time | Browser |
| E02-REQ-134 | Destination with `file_mode` and `file_group` | Published copy has that mode and group | Automated test, NAS |
| E02-REQ-17, 122 | Import a revision that removes a destination of a running routing, then one holding a present copy | Both refused, objects listed | Automated tests |
| E02-REQ-19 | Invalid active revision; choose an entry | No routing runs | Automated test |
| E02-REQ-86, 87 | Read `docs/destination-contract.md` | Guarantees, installer checks, "routed means delivered and verified", container deletions are final | Review |
| AD-33 | Every fault test of the E02 table in CI | All pass on the pull request | GitHub checks |

Verify: On the NAS, route a scanned invoice to Kesh and Paperless with one choice: both receive it verified, Paperless takes it, and the journal records the routing with its actor; remove one destination folder: the next routing is refused before any copy; every fault test of AD-33 passes in CI.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (S3), Data schema and migrations (0003), Component and state flows, AD-27, AD-29, AD-30, AD-31, AD-33, AD-40, AD-41
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections destination keys, routing outcome codes, journal events, `web.routes` (story S3), `/health` body
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md, section Results so far
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-10, AD-11, AD-12, AD-34, AD-35
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#routing-result-and-refusal
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#partly-delivered
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#removing-a-copy-left-downstream
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#recent-routings
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html

## Notes

- Person step: the administrator imports a configuration with the real destinations, Kesh and Paperless with a staging folder beside each under one bind mount, and runs the first real routing on the NAS.
- Risk high: a wrong copy or a lost copy is exactly what Pointsman exists to prevent. Check beyond the criteria: after the first week of real use, compare the journal's routed documents with what Kesh and Paperless hold.
- The rename from the container through a bind mount was not run during the NAS trial (J2); the first routing on the NAS confirms it, and a failure there ends as `publish_unsupported` with nothing published.
- Decision (2026-12-12, Sofia): this story also verifies E02-REQ-17 (running routing), E02-REQ-19 (no routing), E02-REQ-122, and E02-REQ-95 to 97, moved from S4 and S5.
- Decision (2026-12-12): the administrator approves this story, with risk high and the one-week reconciliation check.
