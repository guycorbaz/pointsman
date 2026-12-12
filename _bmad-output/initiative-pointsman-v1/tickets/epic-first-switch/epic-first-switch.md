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
refined: true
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

## Requirements

Verbatim from the [E02 epic PRD](prd-epic-first-switch/prd-epic-first-switch.md#requirements) 1.4.0 (E02-REQ-01 to E02-REQ-135), grouped by topic as there.

**Configurator and revisions (CAP-7)**

- **E02-REQ-01 — Empty start:** WHEN the database holds no configuration revision, the web UI shall show only the configurator, open on an empty configuration.
- **E02-REQ-02 — Configurator scope:** The configurator shall let the administrator create, change and remove inputs, destinations, queues, entries and their routes.
- **E02-REQ-03 — Save adds a revision:** WHEN the administrator saves a valid configuration, Pointsman shall add the configuration as a new active revision with its actor and time.
- **E02-REQ-04 — Live revision:** WHEN a revision becomes active, Pointsman shall use the revision for each later scan, page and routing start, without a restart.
- **E02-REQ-05 — No copy loop:** IF an input path and a destination or staging path are equal or nested in either direction, THEN Pointsman shall refuse the configuration.
- **E02-REQ-06 — All-or-nothing save:** IF a configuration has one or more validation errors, THEN Pointsman shall refuse the whole configuration and keep the active revision.
- **E02-REQ-07 — Every error located:** IF Pointsman refuses a configuration, THEN Pointsman shall show every error with its configurator field or its import line.
- **E02-REQ-08 — Unique ids:** IF two objects of the same kind have the same id, THEN Pointsman shall refuse the configuration.
- **E02-REQ-09 — Known references:** IF an input, entry or route refers to an undeclared queue or destination, THEN Pointsman shall refuse the configuration.
- **E02-REQ-10 — Unique labels:** IF two entries of the same queue have the same label, THEN Pointsman shall refuse the configuration.
- **E02-REQ-11 — Described entries:** IF an entry has no label, no description, or a description longer than one line, THEN Pointsman shall refuse the configuration.
- **E02-REQ-12 — Route copies something:** IF a route holds no copy action, THEN Pointsman shall refuse the configuration.
- **E02-REQ-17 — Documents keep their references:** IF a revision removes a queue holding documents, or a destination or entry a running routing uses, THEN Pointsman shall refuse the revision.
- **E02-REQ-122 — Destinations keep their copies:** IF a revision removes a destination that holds a present copy of a document not yet routed, THEN Pointsman shall refuse the revision.
- **E02-REQ-19 — Invalid at start:** IF the active revision is invalid, THEN Pointsman shall take no file and run no routing until a valid revision is active.
- **E02-REQ-20 — Missing path warned:** WHEN the administrator saves a configuration, the configurator shall warn about each input or destination path that does not exist.
- **E02-REQ-21 — Marker file:** WHERE a destination names a marker file, Pointsman shall treat the destination as missing while the marker file is absent.
- **E02-REQ-60 — Stale save refused:** IF another revision became active after the configurator page loaded, THEN Pointsman shall refuse the save and show the newer revision.
- **E02-REQ-61 — Separate inputs:** IF two inputs have the same path, or one input path lies inside another, THEN Pointsman shall refuse the configuration.
- **E02-REQ-62 — Valid paths:** IF an input or destination path is not absolute or lies inside the internal store, THEN Pointsman shall refuse the configuration.
- **E02-REQ-63 — Configuration only (INV-11):** The web UI shall show only the inputs, queues, entries and destinations that the active revision declares.
- **E02-REQ-75 — Same-site changes only:** IF a request that changes state comes from a page of another site, THEN Pointsman shall refuse the request and change nothing.
- **E02-REQ-116 — Entry order (E02-OQ-15):** The web UI shall show the entries of a queue in their configuration order.
- **E02-REQ-117 — Move entries (E02-OQ-15):** The configurator shall let the administrator move an entry up or down within its queue.
- **E02-REQ-118 — Ids fixed (E02-OQ-12):** The configurator shall show the id of an object as read-only after the object's first save.
- **E02-REQ-119 — Text limits (E02-OQ-18):** IF a label exceeds 80 characters, a description 200 characters or an id 48 characters, THEN Pointsman shall refuse the configuration.
- **E02-REQ-120 — Language before E06 (E02-OQ-20):** WHILE no user exists, the web UI shall use the browser's preferred language among English and French, English by default.

**Settled values (E02-OQ-26, decided 2026-12-12)**

- **E02-REQ-127 — Free-space floor default:** Pointsman shall use a free-space floor of 1 GiB on the data volume unless the administrator sets another.
- **E02-REQ-128 — Step deadline default:** Pointsman shall use a step deadline of 5 minutes per copy unless the administrator sets another for the destination.
- **E02-REQ-129 — Reappearance window default:** Pointsman shall use a reappearance window of 7 days unless the administrator sets another for the input.
- **E02-REQ-130 — Snapshot time default:** Pointsman shall write the nightly snapshot at 02:30, local time of the container, unless the administrator sets another time.
- **E02-REQ-131 — Journal kept:** Pointsman shall keep each journal event for at least 365 days, the default that E03's journal retention setting takes.

**Destinations and their consumers (initiative decision 2026-12-11; WF-C1, WF-C4 to WF-C6, WF-D5, RM-D1, RM-D4)**

- **E02-REQ-77 — Consumer behaviour:** The configurator shall let the administrator declare each destination's consumer as one that takes files, keeps files, or is unknown.
- **E02-REQ-78 — Deletion setting:** The configurator shall let the administrator allow, per destination, the deletion of Pointsman's own unchanged copies, off by default.
- **E02-REQ-79 — No deletion without leave:** IF a destination does not allow deletion, THEN Pointsman shall delete no copy there without a person's confirmation.
- **E02-REQ-80 — Confirmed removal:** WHEN a person confirms the removal of a copy left downstream, Pointsman shall delete the copy only if it still matches the fingerprint.
- **E02-REQ-81 — Copy-left wording:** WHERE a destination's consumer keeps files or is unknown, the web UI shall say that a copy left or gone may already have been taken.
- **E02-REQ-82 — Staging inside destination:** IF a staging folder lies inside its destination folder, THEN the configurator shall warn the administrator.
- **E02-REQ-83 — Collision policy:** The configurator shall let the administrator choose, per destination, to number a clashing file name or to refuse the copy, numbering by default.
- **E02-REQ-84 — Name taken:** WHERE a destination refuses clashing names, IF the final name exists with other content, THEN Pointsman shall fail the copy.
- **E02-REQ-85 — Marker above:** WHERE a destination places its marker file in the destination's parent folder, Pointsman shall check the marker file in that parent folder.
- **E02-REQ-86 — Destination contract:** The documentation shall state the destination contract: what Pointsman guarantees to every consumer and what the installer must check.
- **E02-REQ-87 — Routed means delivered:** The web UI and the documentation shall describe a routed document as delivered and verified, never as accepted by a consumer.
- **E02-REQ-123 — Consumer unknown by default:** The configurator shall give a new destination the consumer behaviour unknown until the administrator declares another.
- **E02-REQ-124 — Deletion on a non-taking destination (E02-OQ-21):** IF the administrator allows deletion where the consumer keeps files or is unknown, THEN the configurator shall warn and save the configuration.
- **E02-REQ-132 — Advanced destination settings (E02-OQ-29, WF-C3):** The configurator shall offer as advanced destination settings: subfolders watched, file mode, file group and the refusal of clashing names.
- **E02-REQ-133 — Watched subfolders (E02-OQ-29):** WHERE a destination's consumer watches subfolders, IF the destination's staging folder lies inside the destination folder, THEN Pointsman shall refuse the configuration.
- **E02-REQ-134 — File mode and group (WF-C3):** WHERE a destination sets a file mode or a file group, Pointsman shall give each copy that mode and group before it publishes the copy.

**TOML import and export (CAP-7)**

- **E02-REQ-13 — Export:** WHEN the administrator asks for an export, Pointsman shall give the active revision as a TOML file.
- **E02-REQ-14 — Same validation:** WHEN the administrator imports a TOML file, Pointsman shall validate the file with the configurator's validation before it adds a revision.
- **E02-REQ-15 — Round trip:** WHEN the administrator imports an unchanged export, Pointsman shall make the active configuration equal to the exported revision.
- **E02-REQ-16 — Import errors:** IF an imported file has a TOML syntax error, an unknown key, or a missing or unknown `schema`, THEN Pointsman shall refuse the file.
- **E02-REQ-18 — Repair import:** Pointsman shall offer a command-line import, for repair only, that uses the configurator's validation.
- **E02-REQ-73 — Identical import:** IF an imported file equals the active revision, THEN Pointsman shall report that nothing changed, without adding a revision.

**Intake (CAP-1)**

- **E02-REQ-22 — Polled inputs:** WHILE an input is configured, Pointsman shall list the input once per scan interval of that input.
- **E02-REQ-23 — Stable files (INV-7):** Pointsman shall take a file only after its size and modification time stay unchanged for the input's quiet period across two or more scans.
- **E02-REQ-24 — Ignored names:** Pointsman shall skip each file whose name starts with `.` or `~$`, or matches an ignore pattern of its input.
- **E02-REQ-25 — Top level only:** Pointsman shall take only files at the top level of an input folder.
- **E02-REQ-26 — Into its queue:** WHEN Pointsman takes a file, Pointsman shall place the new document in the queue that the file's input names.
- **E02-REQ-27 — Changed while taken:** IF the source file changes during intake, THEN Pointsman shall discard the internal store copy and wait for a new quiet period.
- **E02-REQ-28 — Source deleted last:** Pointsman shall delete a source file only after the document and its fingerprint are committed in the internal store.
- **E02-REQ-29 — No double intake:** IF a source file matches a document by path, size, modification time and fingerprint, THEN Pointsman shall delete the source without creating a document.
- **E02-REQ-30 — Undeletable source:** IF Pointsman cannot delete a taken source file, THEN Pointsman shall show the input error to the administrator.
- **E02-REQ-31 — Unavailable input:** IF an input folder is missing or unreadable, THEN Pointsman shall show the input as unavailable and keep scanning the other inputs.
- **E02-REQ-76 — Unreadable names:** IF a file name in an input is not valid UTF-8, THEN Pointsman shall skip the file and show the input in error.
- **E02-REQ-115 — Empty files (E02-OQ-7):** Pointsman shall not take a file of zero bytes.
- **E02-REQ-104 — Store copy read back (RM-M1):** Pointsman shall read back the internal store copy and compare it with the fingerprint before it deletes the source.
- **E02-REQ-105 — Files not taken (WF-I6):** The web UI shall show, per input, the number of files present but not taken, by reason.
- **E02-REQ-107 — Free-space floor (WF-I8):** IF free space on the data volume falls below the configured floor, THEN Pointsman shall take no file and show intake as paused.
- **E02-REQ-108 — Campaign advice (WF-I8):** The documentation shall advise a separate input and queue for each archive campaign.
- **E02-REQ-112 — Logs without names (RM-I8):** Pointsman's logs shall identify documents by id only, never by file name, path or content.
- **E02-REQ-113 — Log size capped (RM-I8):** The published Compose file shall cap the size of the container's logs.

**Duplicate guard and holds (initiative decisions 2026-12-11; INV-3; WF-D1, WF-I5, WF-I7, RM-B1)**

- **E02-REQ-93 (OKR-2) — Duplicate held (INV-3):** IF a new document's fingerprint equals the fingerprint of a document Pointsman took before, THEN Pointsman shall hold the new document.
- **E02-REQ-94 — Hold explained:** WHILE a document is held, the web UI shall show the reason and, for a duplicate, the earlier document or routing.
- **E02-REQ-95 — Confirm before routing:** IF a person chooses an entry for a held document, THEN Pointsman shall route the document only after the person confirms.
- **E02-REQ-96 (OKR-2) — Confirmation journaled:** WHEN a person confirms a held document, Pointsman shall record the confirmation and its actor in the journal.
- **E02-REQ-97 — Person only:** Pointsman shall accept the confirmation of a held document only from a person.
- **E02-REQ-98 — Reappearing file (WF-I7):** IF a file reappears with the path, size, time and fingerprint of a source deleted within the reappearance window, THEN Pointsman shall delete it again.
- **E02-REQ-99 — Possibly incomplete (WF-I5):** IF a stable PDF or JPEG file fails the end-of-file check of its type, THEN Pointsman shall leave it in the input as possibly incomplete.

**Snapshot and restore (initiative decision 2026-12-11; RM-B1)**

- **E02-REQ-100 — Nightly snapshot:** Pointsman shall write each night a consistent snapshot of its database and of the document files it holds into one snapshot folder.
- **E02-REQ-101 — Snapshot failure shown:** IF a nightly snapshot fails, THEN the web UI shall show the failure on every page until a later snapshot succeeds.
- **E02-REQ-102 — Restore procedure:** The documentation shall give a written procedure that restores Pointsman from a snapshot.
- **E02-REQ-103 (OKR-2) — Held after restore:** WHEN Pointsman starts from a restored snapshot, Pointsman shall hold every document not yet routed until a person confirms it.

**Queue and triage (CAP-5, CAP-6)**

- **E02-REQ-32 — Queue counts:** The web UI shall show each queue with the number of documents it holds.
- **E02-REQ-33 — Oldest first:** WHEN a person opens a queue, the web UI shall show the oldest unclaimed document first.
- **E02-REQ-34 — Claim:** WHEN a person opens a document, Pointsman shall claim the document for that actor for five minutes, renewed while the page stays open.
- **E02-REQ-35 — Empty queue:** WHILE a queue holds no document, the web UI shall state that the queue is empty.
- **E02-REQ-36 — No preview:** IF a document's type has no preview, THEN the web UI shall state that no preview exists for that type.
- **E02-REQ-37 — Preview:** WHEN a person opens a PDF, JPEG, PNG, GIF or WebP document, the web UI shall show its preview beside the queue's entries.
- **E02-REQ-38 — Next document:** WHEN a routing ends with every copy verified, the web UI shall show the next unclaimed document of the same queue.
- **E02-REQ-39 — No default choice (INV-4):** Pointsman shall apply no default entry and no time limit to a queued document.
- **E02-REQ-40 — Entries as written:** The web UI shall show each entry of a queue with its label and description exactly as the configuration writes them.
- **E02-REQ-41 — Choice on a moved document:** IF a person chooses an entry for a document no longer queued, THEN Pointsman shall refuse the choice and show the document's state.
- **E02-REQ-64 — Local resources only (INV-13):** The web UI shall load no resource from outside the organization's network, previews included.
- **E02-REQ-69 — Open or download:** The web UI shall offer each document's file in a new tab, or as a download for types outside the preview allow-list.
- **E02-REQ-70 — Skip:** WHEN a person skips a document, Pointsman shall release the claim and show the next unclaimed document of the queue.
- **E02-REQ-71 — Any document:** The web UI shall let a person open any document of a queue from a list of the queue's documents.
- **E02-REQ-135 — Success shown (UX Q-13):** WHEN a routing ends with every copy verified, the web UI shall show the success message until the person's next action.
- **E02-REQ-72 — Same document after a failure:** IF a routing is refused or fails, THEN the web UI shall keep the same document on screen with its entries enabled.
- **E02-REQ-106 — Oldest waiting (WF-I6):** The web UI shall show, per queue, the age of the oldest waiting document.
- **E02-REQ-121 — Unreadable stored file (E02-OQ-16):** IF the stored file of a queued document cannot be read, THEN the web UI shall state it in place of the preview.

**Route execution (CAP-2)**

- **E02-REQ-42 — One choice:** WHEN a person chooses an entry for a claimed document, Pointsman shall run the entry's route on that document.
- **E02-REQ-43 — Destination check:** WHEN a routing starts, Pointsman shall check that every destination of the route exists and accepts writes, before the first copy.
- **E02-REQ-44 — Refusal (INV-5):** IF a destination check fails, THEN Pointsman shall refuse the routing before the first copy and keep the document in its queue.
- **E02-REQ-45 — Reason shown:** IF Pointsman refuses or fails a routing, THEN the web UI shall show the person the destination concerned and the reason.
- **E02-REQ-46 — Ordered actions, *amended*:** Pointsman shall prepare and verify the copies of a route in their configured order.
- **E02-REQ-125 — Publish order (E02-OQ-23b):** WHEN every copy of a routing is verified, Pointsman shall publish copies for consumers that take files first, then the others.
- **E02-REQ-47 — Temporary name:** Pointsman shall write each copy under a temporary name and give the copy its final name only after verification.
- **E02-REQ-48 — Verified copy (INV-2):** Pointsman shall verify each copy by comparing the copy's SHA-256 with the document's fingerprint.
- **E02-REQ-49 — Same file present:** IF the final name exists in a destination with the document's fingerprint, THEN Pointsman shall count the copy as done.
- **E02-REQ-50 — Never overwrite:** IF the final name exists with other content, THEN Pointsman shall add ` (2)`, ` (3)` or the next free number before the extension.
- **E02-REQ-51 — All or nothing (INV-1), *amended*:** IF a copy fails or fails verification, THEN Pointsman shall delete this routing's matching copies it may delete and return the document to its queue.
- **E02-REQ-52 — Copies left reported, *amended*:** IF Pointsman cannot or may not delete a copy of a failed routing, THEN Pointsman shall name that destination in the failure report.
- **E02-REQ-53 — Release:** WHEN Pointsman has verified every copy of a routing, Pointsman shall release the original and set the document to routed.
- **E02-REQ-54 — Original kept:** Pointsman shall keep each released original in the internal store until E03 adds retention.
- **E02-REQ-55 — One routing at a time:** WHILE a routing runs, Pointsman shall hold each further chosen routing until the running routing ends.
- **E02-REQ-56 — Restart during a routing:** IF Pointsman restarts during a routing, THEN Pointsman shall record the routing as incomplete and return the document to its queue.
- **E02-REQ-57 — Temporary files removed:** IF Pointsman restarts during a routing, THEN Pointsman shall delete the temporary files of that routing in its destinations.
- **E02-REQ-74 — Staging folder:** WHERE a destination names a staging folder, Pointsman shall write that destination's temporary copies in the staging folder.

**Partly delivered documents (INV-1 restated; WF-B1, WF-B2, WF-I2, RM-I3)**

- **E02-REQ-88 (OKR-2) — Partly delivered:** IF a routing ends failed or incomplete with copies left downstream, THEN Pointsman shall keep the document queued as partly delivered, with each delivered copy.
- **E02-REQ-89 — Delivered copies shown:** WHILE a document is partly delivered, the web UI shall show each destination that holds a copy of it.
- **E02-REQ-90 — Missing copies only, *amended* (E02-OQ-23c):** WHEN an entry's route covers every destination holding a delivered copy, Pointsman shall copy a partly delivered document only to the other destinations.
- **E02-REQ-126 — Another entry (E02-OQ-23a):** IF the chosen route leaves out a delivered copy's destination, THEN the web UI shall ask once to leave or remove each, "leave" preselected.
- **E02-REQ-91 — Already there:** IF a copy step found the same file already present, THEN Pointsman shall report the file as already there and exclude it from every deletion.
- **E02-REQ-92 — Published before recorded (WF-B2):** IF Pointsman restarts after it publishes a copy and before it records the copy, THEN Pointsman shall record that copy as delivered.

**Executor health (WF-I4)**

- **E02-REQ-109 — Step deadline:** IF a copy step runs longer than the step deadline, THEN Pointsman shall fail the step.
- **E02-REQ-110 — Running routing shown:** WHILE a routing runs, the queue overview shall show the age of the running routing.
- **E02-REQ-111 — Stuck executor:** IF a routing runs longer than the routing alarm time, THEN Pointsman's health status shall report a fault.

**Journal (INV-8, OKR-1)**

- **E02-REQ-58 — Routing journaled (INV-8):** WHEN a routing ends, Pointsman shall record the document, entry id and label, actor, revision, outcome and time in the journal.
- **E02-REQ-59 — Implicit actor:** WHILE no user exists, Pointsman shall record the implicit actor for every action a person takes.
- **E02-REQ-65 (OKR-1) — Documents taken:** WHEN Pointsman takes a file, Pointsman shall record a document-taken event with the input, original file name and time.
- **E02-REQ-66 (OKR-1) — Documents routed:** WHEN a routing ends with every copy verified, Pointsman shall record exactly one routing-done event for the document.
- **E02-REQ-67 (OKR-1) — Triage time:** Pointsman shall record the time a person opens a document and the time the person's routing starts.
- **E02-REQ-114 (OKR-1) — Triage time without identity (RM-I6):** Pointsman shall keep each triage time without the identity of the person who triaged.
- **E02-REQ-68 — Recent routings:** The web UI shall list the latest routings with document name, entry, outcome, actor and time.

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
- prd — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/prd-epic-first-switch/prd-epic-first-switch.md, sections Requirements, Rules, Chunky story slice map
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, contract.yaml
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md, DESIGN.md, mockups/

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
- Decision (2026-12-12, Sofia): E02 refined from the epic PRD 1.4.0, the E02 architecture 1.3.0 and the E02 UX 1.3.0; the six stories follow the epic PRD's slice map verbatim, in the decided order S4, S2, S5, S6, S3, S1. Configuration rules built by S4's shared validator are also listed under S1, whose forms show them.
- Open question: E02-OQ-2 — do Paperless (inotify) and the NAS shares accept the publish method (rename without replace, hard link fallback) and ignore `.pointsman-*.part` files, and does Synology Drive bring deleted files back? Owner: administrator; NAS trial J2, 2026-12-12; blocks S3.
- Decision (2026-12-12): the administrator approves the split of E02 into six stories, in order S4, S2, S5, S6, S3, S1.
- Decision (2026-12-12): the administrator states hard links are not used at the destinations; Pointsman publishes by rename without replace only, and the hard-link fallback in AD-27 is for Winston to drop (NAS trial J2).
- Decision (2026-12-12): the input folder is not, in principle, fed by Synology Drive, so trial F does not apply; the reappearance guard stays in S5 as a safeguard.
