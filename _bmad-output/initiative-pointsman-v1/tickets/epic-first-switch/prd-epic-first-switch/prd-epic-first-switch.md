---
title: "E02: First switch — Epic PRD"
template: prd-epic
version: 1.2.0
status: draft
created: "2026-12-11"
updated: "2026-12-11"
parent: _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
epic: E02
sources:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md
---

# E02: First switch — Epic PRD

## Table of Contents

- [Context](#context) — objective, capabilities, OKR, binding invariants, what is out
- [Journeys and flows](#journeys-and-flows) — E02-UJ-1 to E02-UJ-4
- [Rules, edge cases and failure modes](#rules-edge-cases-and-failure-modes) — the cases builders would otherwise guess
- [Requirements](#requirements) — E02-REQ-01 to E02-REQ-76, EARS (ids stable since the first draft, grouped by topic)
- [Instrumentation](#instrumentation) — journal events behind OKR-1 and the triage-time counter-metric
- [Seams](#seams) — E01, E03–E06, Kesh, Paperless, NAS mounts
- [Changes to the parent](#changes-to-the-parent) — deltas for the PRD, the epic ticket and the spine
- [Chunky story slice map](#chunky-story-slice-map) — four stories and the 100 % coverage matrix
- [Open questions](#open-questions) — E02-OQ-1 to E02-OQ-20, with owners
- [Assumptions](#assumptions) — proposals not yet confirmed by the administrator

## Context

Parent: [Pointsman v1 — Initiative PRD](../../../prd-pointsman/prd-pointsman.md), [Epic map, E02](../../../prd-pointsman/prd-pointsman.md#e02-first-switch); epic ticket [E02: First switch](../epic-first-switch.md); architecture [spine](../../../arch-spine-pointsman/arch-spine-pointsman.md), AD-5 to AD-15 and AD-20.

**Objective.** A person routes a scanned invoice to Kesh and Paperless with one choice, copies verified, from an installation the administrator configured in the browser without a TOML file.

**Capabilities owned here (first cut):** intake (CAP-1), route execution (CAP-2), queues (CAP-5, without nesting), triage UI (CAP-6, queue view with preview), configuration (CAP-7, configurator with validation and TOML import and export).

**OKR moved:** routed through Pointsman (OKR-1). E02 cannot be read on its own: readings start after E06 and are graded on Passable (80 %) and Good (95 %). What E02 owes OKR-1 is the journal events that make the reading possible, and a triage path short enough to keep the median triage time ≤ 30 s (counter-metric). The band this epic aims for is not settled (E02-OQ-1).

**Binding invariants** (cited by handle, text in the [parent](../../../prd-pointsman/prd-pointsman.md#invariants)): all or nothing (INV-1), verified release (INV-2), when in doubt nothing (INV-4), destination check (INV-5), stable files only (INV-7), actor recorded (INV-8), configuration only (INV-11), data stays inside (INV-13). The spine's AD-12 also binds E02 for a restart during a routing, which touches no hidden half route (INV-9); see E02-OQ-4.

**Out for this epic:** retention, undo, trash, the fingerprint index and held duplicates (E03); nested queues and option lists (E04); dry run, revision history with rollback and removal rules for entries (E05); users, login, roles, error page, alert emails and the choice of UI language (E06); real use (after E06).

## Journeys and flows

Until E06 every person is the one implicit actor (AD-14). Folder names, labels and file names below are examples, not defaults (INV-11).

### E02-UJ-1 — The administrator sets up the first switch from an empty database

The configurator follows the dependency order of the objects: destinations, queues, inputs, entries. Each object is saved on its own, and each save adds a revision (E02-REQ-03).

1. The administrator opens Pointsman for the first time. The database holds no revision, so the web UI shows only the configurator, on an empty configuration (E02-REQ-01, E02-REQ-02).
2. **Destinations.** The administrator adds `kesh-famille` and `paperless`, each with its folder; for Paperless the administrator names the marker file that proves the share is mounted, and for Kesh a staging folder. Each save adds a revision; a folder that does not exist yet gives a warning, not a refusal (E02-REQ-02, E02-REQ-21, E02-REQ-74, E02-REQ-20).
3. **Queue.** The administrator adds the queue `inbox`, labelled "À traiter", and saves (E02-REQ-02).
4. **Input.** The administrator adds the input `a-traiter` on the scanners' folder and picks the queue `inbox` from the list. A first attempt puts the input folder inside the Paperless folder; the save is refused with the error under the path field, and the active revision stays unchanged (E02-REQ-05, E02-REQ-06, E02-REQ-07). The administrator corrects the path and saves.
5. **Entry.** The administrator adds the entry "Comptabilité famille" with its one-line description, in the queue `inbox`, and a route that copies to `kesh-famille`, then `paperless`; the destinations are picked from a list, and "Release the original" closes the route (E02-REQ-02, E02-REQ-11, E02-REQ-12).
6. **Value moment:** each revision became active at once, without a restart; the next scan watches the input and the triage page shows the queue "À traiter" (E02-REQ-04, E02-REQ-63).

Alternate: the active revision is invalid against this Pointsman version at start; Pointsman starts, takes no file, routes nothing and shows the errors (E02-REQ-19). Alternate: the configurator page is stale because another tab saved meanwhile; the save is refused and the newer revision shown (E02-REQ-60).

### E02-UJ-2 — A user routes a scanned invoice in one choice

1. The scanner writes `Scan_2026-12-11_0832.pdf` into the input folder. For 60 s its size and time do not change across two scans; Pointsman takes it, fingerprints it and moves it to the internal store (E02-REQ-22 to E02-REQ-28).
2. A user opens the queue "À traiter" (1 document). The oldest unclaimed document opens with its preview beside the entries, each with its label and description, and a link opens the file in a new tab (E02-REQ-32 to E02-REQ-37, E02-REQ-69). The user could skip it or pick another from the queue's list (E02-REQ-70, E02-REQ-71).
3. The user reads the supplier's invoice in the preview and picks "Comptabilité famille". No confirmation step follows (E02-REQ-42, E02-OQ-19).
4. Pointsman checks that both destination folders exist and accept writes, copies to Kesh then Paperless, verifies each copy against the fingerprint and gives it its final name (E02-REQ-43, E02-REQ-46 to E02-REQ-48).
5. **Value moment:** both copies are verified; Pointsman releases the original, the document leaves the queue, and the journal records the routing with the actor and the revision. The next document opens (E02-REQ-53, E02-REQ-54, E02-REQ-58, E02-REQ-59, E02-REQ-38).

Alternate: a file with the same name already sits in the Kesh folder with other content; the copy lands as `Scan_2026-12-11_0832 (2).pdf` (E02-REQ-50). Alternate: a Word file arrives; it has no preview; the page says so and offers to download the file (E02-REQ-36, E02-REQ-69).

### E02-UJ-3 — A route fails and nothing is half done

1. The Kesh share is not mounted, so its marker file is missing. A user picks "Comptabilité famille" for an invoice (E02-REQ-42).
2. Pointsman refuses the routing before the first copy; the document stays in "À traiter", still on screen, and the page names `kesh-famille` as missing (E02-REQ-44, E02-REQ-45, E02-REQ-72).
3. Later the share is back, but Paperless's folder rejects the second copy. Pointsman deletes the Kesh copy it made, returns the document to its queue and tells the user which destination failed (E02-REQ-51, E02-REQ-45).
4. Had Paperless already consumed a copy before the failure, the report names it as a copy Pointsman could not take back (E02-REQ-52).
5. **Value moment:** the journal shows a refused and a failed routing, both with the actor; no destination holds a copy that the queue does not account for (E02-REQ-58).

Alternate: Pointsman restarts in the middle of a routing; at start it returns the document to its queue, records the routing as incomplete and removes its temporary files (E02-REQ-56, E02-REQ-57). Email and error page come with E06.

### E02-UJ-4 — The administrator keeps the configuration as a TOML file

1. The administrator exports the active revision and gets a TOML file (E02-REQ-13).
2. The administrator imports the same file on a test install; the active configuration there equals the exported one. Imported again on the first install, it changes nothing and adds no revision (E02-REQ-14, E02-REQ-15, E02-REQ-73).
3. The administrator imports a hand-edited file. A route on line 31 points at `kesh-famile`, an undeclared destination, and an entry id is used twice; Pointsman refuses the whole file, lists both errors with their lines, and keeps the active revision (E02-REQ-09, E02-REQ-08, E02-REQ-16, E02-REQ-07, E02-REQ-06).
4. **Value moment:** the configuration is backed up as a readable file and restored without a shell. The command-line import exists for repair only (E02-REQ-18).

```mermaid
flowchart TD
    A[File in input] -->|stable over quiet period| B[Intake: copy to store, fingerprint, delete source]
    B --> Q[Queue of the input]
    Q -->|person opens| P[Preview and entries]
    P -->|no choice| Q
    P -->|choose entry| C{Every destination present and writable?}
    C -->|no| R[Refused before first copy] --> Q
    C -->|yes| D[Copy, verify, rename, per destination]
    D -->|a copy fails| F[Delete own copies; report consumed ones] --> Q
    D -->|all verified| E[Release original: routed]
```

## Rules, edge cases and failure modes

| Case | What Pointsman does | REQ |
|---|---|---|
| Database holds no revision | Web UI shows only the configurator, empty | E02-REQ-01 |
| Configuration has any error | Refuses the whole save or import; active revision unchanged; every error with field or line | E02-REQ-06, 07 |
| Duplicate id within a kind | Refused | E02-REQ-08 |
| Reference to an undeclared queue or destination | Refused | E02-REQ-09 |
| Two entries in one queue with the same label ("duplicate name") | Refused | E02-REQ-10 |
| Entry without label or description; description over one line | Refused | E02-REQ-11 |
| Route with no copy action | Refused [ASSUMPTION; trash is E03] | E02-REQ-12 |
| Destination or staging path equal to or nested with an input path, either way ("loop": a copy would come back as a new document) | Refused [ASSUMPTION on what "loop" means in E02; Winston agrees] | E02-REQ-05 |
| A state-changing request from a page of another site | Refused; nothing changes | E02-REQ-75 |
| Input or destination path not absolute, or inside the internal store | Refused | E02-REQ-62 |
| Two inputs with the same path, or one inside the other | Refused | E02-REQ-61 |
| Revision removes a queue that still holds documents, or a destination or entry used by a running routing | Refused | E02-REQ-17 |
| Configurator page loaded before another save | Save refused; newer revision shown [ASSUMPTION] | E02-REQ-60 |
| Path missing on disk at save time | Warning, not refusal [ASSUMPTION] | E02-REQ-20 |
| Active revision invalid (at start, or after a command-line import) | Starts; takes no file and routes nothing; every page shows a notice linking to the errors | E02-REQ-19 |
| Imported file: TOML syntax error, unknown key, missing or newer `schema` | Refused with line | E02-REQ-16 |
| Imported file equals the active revision | Nothing changes; no revision added | E02-REQ-73 |
| File still being written | Not taken until size and time are stable over the quiet period, across two scans | E02-REQ-23 |
| Hidden or Office lock file (`.`, `~$`), or matching the input's ignore patterns | Skipped | E02-REQ-24 |
| File name not valid UTF-8 | Skipped; input shown in error | E02-REQ-76 |
| File in a subfolder of an input | Not taken [ASSUMPTION] | E02-REQ-25 |
| Source changes while it is copied into the store | Copy discarded; waits for a new quiet period | E02-REQ-27 |
| Crash after the store copy, before the source deletion | Next scan deletes the source; no second document | E02-REQ-29 |
| Source cannot be deleted (permissions) | Input error shown; no second document | E02-REQ-30 |
| Input folder missing or unreadable | Input shown as unavailable; other inputs keep working | E02-REQ-31 |
| Empty (zero-byte) file | Open (E02-OQ-7) | — |
| Queue empty | States it | E02-REQ-35 |
| Type outside the preview allow-list (PDF, JPEG, PNG, GIF, WebP) | States that no preview exists; offers the file as a download | E02-REQ-36, 69 |
| Person skips a document | Claim released; next unclaimed document shown | E02-REQ-70 |
| Nobody chooses | Document waits; no default entry, no timeout | E02-REQ-39 |
| Two browser tabs choose for the same document | Second choice refused; current state shown | E02-REQ-41 |
| Destination missing, marker absent, or not writable | Routing refused before the first copy; document stays queued and on screen | E02-REQ-43, 44, 72 |
| A copy fails or fails verification | Own matching copies deleted; document back in its queue | E02-REQ-51 |
| A copy already consumed (Paperless) when the routing fails | Listed in the failure report | E02-REQ-52 |
| Final name exists, same content | Copy counted as done | E02-REQ-49 |
| Final name exists, other content | ` (2)`, ` (3)`… before the extension; never overwrites; no free name up to ` (99)` fails the copy and rolls the routing back | E02-REQ-50, 51 |
| A second choice while a routing runs | Waits its turn; one routing at a time | E02-REQ-55 |
| Restart during a routing | Document back in its queue; routing incomplete; temporary files removed; finished copies left and listed | E02-REQ-56, 57 |
| Configuration changes during a routing | Routing finishes with the revision it started with | E02-REQ-04 |

Routing states follow the spine ([AD-11](../../../arch-spine-pointsman/arch-spine-pointsman.md#ad-11--one-executor-write-ahead-routing-copy-then-verify-then-rename)): `running`, `done`, `failed`, `refused`, `incomplete` (`undone` is E03). Document states used in E02: `queued`, `routing`, `routed`; `held` and `expired` arrive with E03.

## Requirements

**ID freeze (2026-12-11).** The ids E02-REQ-01 to E02-REQ-76 are frozen. They are grouped by topic, not in numeric order. No id is renumbered or reused; a new requirement takes the next free number (E02-REQ-77 onward), and a dropped requirement keeps its id, marked withdrawn.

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
- **E02-REQ-19 — Invalid at start:** IF the active revision is invalid, THEN Pointsman shall take no file and run no routing until a valid revision is active.
- **E02-REQ-20 — Missing path warned:** WHEN the administrator saves a configuration, the configurator shall warn about each input or destination path that does not exist.
- **E02-REQ-21 — Marker file:** WHERE a destination names a marker file, Pointsman shall treat the destination as missing while the marker file is absent.
- **E02-REQ-60 — Stale save refused:** IF another revision became active after the configurator page loaded, THEN Pointsman shall refuse the save and show the newer revision.
- **E02-REQ-61 — Separate inputs:** IF two inputs have the same path, or one input path lies inside another, THEN Pointsman shall refuse the configuration.
- **E02-REQ-62 — Valid paths:** IF an input or destination path is not absolute or lies inside the internal store, THEN Pointsman shall refuse the configuration.
- **E02-REQ-63 — Configuration only (INV-11):** The web UI shall show only the inputs, queues, entries and destinations that the active revision declares.
- **E02-REQ-75 — Same-site changes only:** IF a request that changes state comes from a page of another site, THEN Pointsman shall refuse the request and change nothing.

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
- **E02-REQ-72 — Same document after a failure:** IF a routing is refused or fails, THEN the web UI shall keep the same document on screen with its entries enabled.

**Route execution (CAP-2)**

- **E02-REQ-42 — One choice:** WHEN a person chooses an entry for a claimed document, Pointsman shall run the entry's route on that document.
- **E02-REQ-43 — Destination check:** WHEN a routing starts, Pointsman shall check that every destination of the route exists and accepts writes, before the first copy.
- **E02-REQ-44 — Refusal (INV-5):** IF a destination check fails, THEN Pointsman shall refuse the routing before the first copy and keep the document in its queue.
- **E02-REQ-45 — Reason shown:** IF Pointsman refuses or fails a routing, THEN the web UI shall show the person the destination concerned and the reason.
- **E02-REQ-46 — Ordered actions:** Pointsman shall run the actions of a route in their configured order.
- **E02-REQ-47 — Temporary name:** Pointsman shall write each copy under a temporary name and give the copy its final name only after verification.
- **E02-REQ-48 — Verified copy (INV-2):** Pointsman shall verify each copy by comparing the copy's SHA-256 with the document's fingerprint.
- **E02-REQ-49 — Same file present:** IF the final name exists in a destination with the document's fingerprint, THEN Pointsman shall count the copy as done.
- **E02-REQ-50 — Never overwrite:** IF the final name exists with other content, THEN Pointsman shall add ` (2)`, ` (3)` or the next free number before the extension.
- **E02-REQ-51 — All or nothing (INV-1):** IF a copy fails or fails verification, THEN Pointsman shall delete this routing's matching copies and return the document to its queue.
- **E02-REQ-52 — Consumed copies reported:** IF Pointsman cannot delete a copy of a failed routing, THEN Pointsman shall name that destination in the failure report.
- **E02-REQ-53 — Release:** WHEN Pointsman has verified every copy of a routing, Pointsman shall release the original and set the document to routed.
- **E02-REQ-54 — Original kept:** Pointsman shall keep each released original in the internal store until E03 adds retention.
- **E02-REQ-55 — One routing at a time:** WHILE a routing runs, Pointsman shall hold each further chosen routing until the running routing ends.
- **E02-REQ-56 — Restart during a routing:** IF Pointsman restarts during a routing, THEN Pointsman shall record the routing as incomplete and return the document to its queue.
- **E02-REQ-57 — Temporary files removed:** IF Pointsman restarts during a routing, THEN Pointsman shall delete the temporary files of that routing in its destinations.
- **E02-REQ-74 — Staging folder:** WHERE a destination names a staging folder, Pointsman shall write that destination's temporary copies in the staging folder.

**Journal (INV-8, OKR-1)**

- **E02-REQ-58 — Routing journaled (INV-8):** WHEN a routing ends, Pointsman shall record the document, entry id and label, actor, revision, outcome and time in the journal.
- **E02-REQ-59 — Implicit actor:** WHILE no user exists, Pointsman shall record the implicit actor for every action a person takes.
- **E02-REQ-65 (OKR-1) — Documents taken:** WHEN Pointsman takes a file, Pointsman shall record a document-taken event with the input, original file name and time.
- **E02-REQ-66 (OKR-1) — Documents routed:** WHEN a routing ends with every copy verified, Pointsman shall record exactly one routing-done event for the document.
- **E02-REQ-67 (OKR-1) — Triage time:** Pointsman shall record the time a person opens a document and the time the person's routing starts.
- **E02-REQ-68 — Recent routings:** The web UI shall list the latest routings with document name, entry, outcome, actor and time.

## Instrumentation

Everything is read from the journal inside Pointsman (INV-13); no external telemetry. The page or export that turns events into monthly figures is not E02's (parent OQ-9).

| Signal | Event (spine convention) | Proves | Read by, when | REQ |
|---|---|---|---|---|
| Documents received through inputs | `document.taken` | Denominator floor for OKR-1, beside the administrator's estimate of documents received | Administrator, monthly after E06 | E02-REQ-65 |
| Documents routed | `routing.done`, one per document | OKR-1 numerator | Administrator, monthly after E06 | E02-REQ-66 |
| Refused, failed, incomplete routings | `routing.refused`, `routing.failed`, `routing.incomplete` | Refused routes never count as success (OKR-2 counter-metric) | Administrator; incidents from E03 | E02-REQ-58 |
| Triage time per document | `claim.taken` to `routing.started` | Median ≤ 30 s (OKR-1 counter-metric) | Administrator, monthly after E06 | E02-REQ-67 |
| Configuration changes | revision with actor and time | Each routing names the revision that ran it | Administrator, on demand | E02-REQ-03, 58 |

Trial routings before E06 are journaled like any other, under the implicit actor, and do not count toward OKR readings (initiative Notes, 2026-12-11).

## Seams

| Other side | What E02 needs or gives | Owner | When unavailable |
|---|---|---|---|
| E01 pipeline and skeleton | Needs the image, CI, Fluent setup and minimal web page | E01 (done first) | E02 does not ship |
| E03 Safe routing | Gives the journal, routing states and the kept originals; E03 adds retention, undo, trash, fingerprint index, held state, incidents | E03 | Until E03, originals stay in the store, duplicates are not held, failures show only on the triage page |
| E04 Dynamic queues | Gives the queue model and entry shape; E04 adds entries that open a queue, option lists and the loop check between queues | E04 | Entries only run routes in E02 |
| E05 Configuration | Gives the configurator, revisions and shared validation; E05 adds dry run, revision history with rollback, removal rules | E05 | Revisions are kept but not browsable |
| E06 Users and alerts | Gives the implicit actor seam (AD-14); E06 adds users, the administrator-only configurator, error page, emails | E06 | One implicit actor; anyone on the LAN can configure |
| Kesh import folder | Receives copies; Kesh does not ignore temporary files (Winston, from Kesh's source), so its destination uses a staging folder (E02-REQ-74) | Kesh | Destination check refuses; document stays queued |
| Paperless consume folder | Receives copies within seconds; must ignore temporary files, or use a staging folder (E02-OQ-2) | Paperless | Same; a consumed copy cannot be taken back |
| NAS shared folders under `/nas/` | Inputs and destinations live there (AD-17) | Administrator | Input unavailable (E02-REQ-31) or routing refused (E02-REQ-44) |
| Browsers on the LAN, iPad Safari included | Triage and configurator | Users | Preview fallback per E02-OQ-3 |

## Changes to the parent

Headless run: nothing below is applied. Each item needs the administrator's agreement, then Sofia or John to apply it.

1. **"Loop" in E02's done-when.** The epic ticket and the PRD's saved note list "loop" among the refused errors. With nested queues out of E02, a loop between queues cannot exist yet. This PRD, with Winston (AD-24), reads "loop" as an input path nested with a destination or staging path (E02-REQ-05) and leaves the queue-loop check to E04. Proposed: the epic ticket names "a destination nested with an input" explicitly, and E04's entry gains "a queue loop is refused". (E02-OQ-5)
2. **Restart and incidents.** The E03 ticket says failed, refused and interrupted routes "become incidents" there, while the spine has AD-11 and AD-12 open incidents and bind E02. This PRD puts in E02 only what keeps a document from being stuck (E02-REQ-56, 57) and leaves incidents to E03. INV-9 is not in E02's invariant list; John and Winston propose adding it to the epic ticket's `invariants` (E02-OQ-4).
3. **Release without retention.** UJ-1 says the original goes "to retention (E02, E03)". E02 has no retention setting; this PRD keeps every released original (E02-REQ-54) until E03. No parent text changes if the administrator agrees.
4. **Removal of queues holding documents.** E02-REQ-17 refuses a revision that orphans documents (AD-5 state check). The E05 boundary owns "removal rules for entries"; the two overlap at the entry level. Proposed: E02 owns the integrity refusal, E05 the user-facing rules and messages. (E02-OQ-9)
5. **Recent routings list.** CAP-6 lists "history" without an epic split; UJ-3 places history-with-undo in E03. E02-REQ-68 proposes a read-only recent routings list at `/history` so "each routing appears in the journal with its actor" can be checked; Sally and Winston recommend it too. (E02-OQ-8)
6. **Staging folder and hard-link publish (spine AD-11).** Winston's E02 design adds an optional staging folder per destination and publishes copies by hard link; he records the AD-11 amendment in his design. E02-REQ-74 is the product side. No PRD text changes.
7. **Same-site guard.** E02-REQ-75 adds a refusal of cross-site state changes, because before E06 any LAN browser can configure. It realizes no new invariant; no PRD text changes.
8. No change to OKRs or shared nouns. Contract Index rows (configuration schema, database schema, journal kinds) move to "settled for E02" in Winston's design; the spine's AD-5, AD-6, AD-7, AD-12, AD-15 and AD-20 are followed and no AD is contradicted.

**Alignment with the E02 UX and architecture designs.** Sally's [experience spine](../ux-epic-first-switch/EXPERIENCE.md) and Winston's [technical design](../arch-epic-first-switch/arch-epic-first-switch.md) were read before this PRD was closed. Taken from them: next document only after a verified routing, same document kept after a refusal or failure (E02-REQ-38, 72); skip and document list (E02-REQ-70, 71); open in a new tab or download (E02-REQ-69); the configurator's dependency order and one save per object (E02-UJ-1); no revision for an identical import (E02-REQ-15, 73); loop reading, staging folder, same-site guard, intake paused on an invalid revision, non-UTF-8 names and preview allowlist (E02-REQ-05, 74, 75, 19, 76, 37). Agreed by all three but left to the administrator because they are scope: recent routings (E02-OQ-8), no folder picker (E02-OQ-17), INV-9 in E02 (E02-OQ-4), the preview allow-list (E02-OQ-13), no confirmation before routing (E02-OQ-19) and the UI language before E06 (E02-OQ-20). Entry order stays open (E02-OQ-15). Winston's four-story seams follow this slice map unchanged.

## Chunky story slice map

Build order: S1, then S2, then S3; S4 can follow S1 at any point. Each story is verifiable end to end on the NAS.

| Story | Outcome | Journey beats |
|---|---|---|
| **S1 — The first switch is configured in the browser** | From an empty database, the administrator sets inputs, destinations, queues, entries and routes; invalid input is refused with located errors; each save is a live revision | E02-UJ-1 beats 1–6 and alternates |
| **S2 — A scanned file waits in its queue with a preview** | A stable file in an input becomes a document in its queue; the triage page shows it, oldest first, with preview and entries | E02-UJ-2 beats 1–2, E02-UJ-2 alternate (no preview) |
| **S3 — One choice copies to every destination, verified** | Choosing an entry checks destinations, copies, verifies, releases, journals; refusal, failure and restart leave nothing half done | E02-UJ-2 beats 3–5, E02-UJ-3 beats 1–5 and alternate |
| **S4 — The configuration travels as TOML** | Export, import with the same validation, round trip, line-located errors, repair command | E02-UJ-4 beats 1–4 |

**100 % REQ coverage matrix**

| Item | Story | Item | Story | Item | Story |
|---|---|---|---|---|---|
| E02-REQ-01 | S1 | E02-REQ-27 | S2 | E02-REQ-53 | S3 |
| E02-REQ-02 | S1 | E02-REQ-28 | S2 | E02-REQ-54 | S3 |
| E02-REQ-03 | S1 | E02-REQ-29 | S2 | E02-REQ-55 | S3 |
| E02-REQ-04 | S1 | E02-REQ-30 | S2 | E02-REQ-56 | S3 |
| E02-REQ-05 | S1 | E02-REQ-31 | S2 | E02-REQ-57 | S3 |
| E02-REQ-06 | S1 | E02-REQ-32 | S2 | E02-REQ-58 | S3 |
| E02-REQ-07 | S1 | E02-REQ-33 | S2 | E02-REQ-59 | S1 |
| E02-REQ-08 | S1 | E02-REQ-34 | S2 | E02-REQ-60 | S1 |
| E02-REQ-09 | S1 | E02-REQ-35 | S2 | E02-REQ-61 | S1 |
| E02-REQ-10 | S1 | E02-REQ-36 | S2 | E02-REQ-62 | S1 |
| E02-REQ-11 | S1 | E02-REQ-37 | S2 | E02-REQ-63 | S1 |
| E02-REQ-12 | S1 | E02-REQ-38 | S3 | E02-REQ-64 | S2 |
| E02-REQ-13 | S4 | E02-REQ-39 | S2 | E02-REQ-65 (OKR-1) | S2 |
| E02-REQ-14 | S4 | E02-REQ-40 | S2 | E02-REQ-66 (OKR-1) | S3 |
| E02-REQ-15 | S4 | E02-REQ-41 | S3 | E02-REQ-67 (OKR-1) | S3 |
| E02-REQ-16 | S4 | E02-REQ-42 | S3 | E02-REQ-68 | S3 |
| E02-REQ-17 | S1 | E02-REQ-43 | S3 | E02-REQ-69 | S2 |
| E02-REQ-18 | S4 | E02-REQ-44 | S3 | E02-REQ-70 | S2 |
| E02-REQ-19 | S1 | E02-REQ-45 | S3 | E02-REQ-71 | S2 |
| E02-REQ-20 | S1 | E02-REQ-46 | S3 | E02-REQ-72 | S3 |
| E02-REQ-21 | S1 | E02-REQ-47 | S3 | E02-REQ-73 | S4 |
| E02-REQ-22 | S2 | E02-REQ-48 | S3 | E02-REQ-74 | S3 |
| E02-REQ-23 | S2 | E02-REQ-49 | S3 | E02-REQ-75 | S1 |
| E02-REQ-24 | S2 | E02-REQ-50 | S3 | E02-REQ-76 | S2 |
| E02-REQ-25 | S2 | E02-REQ-51 | S3 |  |  |
| E02-REQ-26 | S2 | E02-REQ-52 | S3 |  |  |

| Invariant | Story | Realized by |
|---|---|---|
| INV-1 All or nothing | S3 | E02-REQ-51, 52 |
| INV-2 Verified release | S3 | E02-REQ-47, 48, 53 |
| INV-4 When in doubt, nothing | S2 | E02-REQ-39 |
| INV-5 Destination check | S3 (marker in S1) | E02-REQ-21, 43, 44 |
| INV-7 Stable files only | S2 | E02-REQ-23, 27 |
| INV-8 Actor recorded | S3 (actor seam in S1) | E02-REQ-58, 59 |
| INV-11 Configuration only | S1 | E02-REQ-63 |
| INV-13 Data stays inside | S2 | E02-REQ-64 |
| INV-9 No hidden half route (proposed for E02, E02-OQ-4) | S3 | E02-REQ-56, 57 |

Zero uncovered items: 76 requirements, 3 OKR-1 measurement requirements among them, 8 binding invariants, plus INV-9 if the administrator adds it.

## Open questions

| ID | Question | Owner | Needed by | Blocks |
|---|---|---|---|---|
| **E02-OQ-1 — Target band** | Which OKR-1 band does E02 aim for, given readings start after E06? Proposal: E02 aims for nothing measurable alone, only for complete events | Administrator | Before S3 is refined | E02-REQ-65 to 67 |
| **E02-OQ-2 — Temporary files at destinations** | Do Paperless and Kesh ignore `.pointsman-*.part` files? Winston read Kesh's source: Kesh does not, and moves them to `failed/`, hence the staging folder (E02-REQ-74). Paperless is still to check; so is whether the NAS shares accept hard links | Winston (NAS trials, J2) | Before S3 | E02-REQ-47, 74 |
| **E02-OQ-3 — iPad preview** | Does iPad Safari show a whole PDF in the preview frame? Fallback: a link opening the PDF in a new tab | Administrator, with Sally | Before S2 | E02-REQ-37 |
| **E02-OQ-4 — Restart in E02** | Does E02 carry INV-9? Joint recommendation (John, Sally, Winston): yes, add INV-9 to E02's invariants; a restart during a routing is reported as incomplete and the document returns to its queue; the incident stays with E03 | Administrator | Before S3 | E02-REQ-56, 57 |
| **E02-OQ-5 — What "loop" means in E02** | A destination or staging folder nested with an input (John, Winston), or a queue loop that only E04 makes possible? | Administrator | Before S1 | E02-REQ-05 |
| **E02-OQ-6 — Missing path at save** | Does a path missing on disk at save time warn or refuse? Refusing blocks configuring while a share is down; warning lets a typo through until routing. John, Sally and Winston all propose a warning | Administrator | Before S1 | E02-REQ-20 |
| **E02-OQ-7 — Empty files** | Does intake take a zero-byte file, skip it, or show it as an input error? | Administrator | Before S2 | — |
| **E02-OQ-8 — Recent routings in E02** | Is a read-only list of recent routings in E02, or does all history wait for E03? Joint recommendation (John, Sally, Winston): keep it, as a read-only `/history` page labelled "Recent routings", which E03 extends with undo | Administrator | Before S3 | E02-REQ-68 |
| **E02-OQ-9 — Removal overlap with E05** | Does E02 refuse a revision that orphans documents (integrity), leaving the user-facing removal rules to E05? | Administrator, with Sofia | Before S1 | E02-REQ-17 |
| **E02-OQ-10 — Release-only routes** | Is a route with no copy (release only) allowed in E02, before trash and retention exist? Proposal: refused until E03 | Administrator | Before S1 | E02-REQ-12 |
| **E02-OQ-11 — Subfolders in inputs** | Do scanners or Synology Drive put files in subfolders of an input, and should intake take them? | Administrator | Before S2 | E02-REQ-25 |
| **E02-OQ-12 — Editing ids** | May the administrator rename an id after documents or routings used it, given ids are stable once journaled? Sally and Winston both propose ids read-only in the configurator after the first save, an import still able to rename them under the state check; John agrees | Administrator | Before S1 | E02-REQ-02, 17 |
| **E02-OQ-13 — Which previews** | Joint recommendation (John, Sally, Winston): inline previews for PDF, JPEG, PNG, GIF and WebP only; every other type, TIFF and HEIC included, is downloaded, which keeps scripts out of Pointsman's origin. To confirm: do the scanners write only PDF and JPEG? | Administrator | Before S2 | E02-REQ-36, 37 |
| **E02-OQ-14 — Who may configure before E06** | Until E06 anyone on the LAN can change the configuration; is that accepted for trials? | Administrator | Before S1 | E02-REQ-01, 02 |
| **E02-OQ-15 — Entry order** | Do entries show in configuration order, with move up and move down in the configurator (UX spine Q-8)? | Administrator, with Sally | Before S1 | E02-REQ-40 |
| **E02-OQ-16 — Unreadable document file** | What does the triage page do when a queued document's file cannot be read from the internal store (UX spine Q-9)? Sally and Winston propose: the frame says the file cannot be read, and a routing of it fails | Administrator, to confirm | Before S2 | E02-REQ-37 |
| **E02-OQ-17 — Folder picker** | Does the configurator offer a folder picker below `/nas/`? Joint recommendation (John, Sally, Winston): no picker in E02; a typed path with the missing-folder warning (E02-REQ-20); reconsider if the first iPad trial shows typing paths is a problem, or in E05 | Administrator | Before S1 | E02-REQ-02 |
| **E02-OQ-18 — Text limits** | Winston proposes label ≤ 80, description ≤ 200, id ≤ 48 characters; John has no objection | Administrator | Before S1 | E02-REQ-11 |
| **E02-OQ-19 — Confirmation before routing** | E02 has no undo; does a choice need a confirmation (UX spine Q-1)? Joint recommendation (John, Sally, Winston): no; one tap routes, since a confirmation doubles the taps on every document, routings before E06 are trials, and E03 brings undo | Administrator | Before S3 | E02-REQ-42 |
| **E02-OQ-20 — UI language before E06** | Which language does the UI show before E06 adds a choice (UX spine Q-5)? Joint recommendation (John, Sally, Winston): follow the browser's `Accept-Language`, English by default | Administrator | Before S1 | — |

For other epics, in the administrator's words: the queue-loop check belongs to **E04** (nested queues); browsing past revisions and removal messages belong to **E05**; incidents, the error page and emails belong to **E03** and **E06**.

## Assumptions

Proposals by John, not yet confirmed by the administrator; each has its open question.

- E02-REQ-05: "loop" means an input nested with a destination or staging folder (E02-OQ-5).
- E02-REQ-12: a route needs at least one copy until trash exists in E03 (E02-OQ-10).
- E02-REQ-20: a missing path warns rather than refuses (E02-OQ-6).
- E02-REQ-25: intake takes top-level files only (E02-OQ-11).
- E02-REQ-54: released originals stay in the internal store, never purged, until E03.
- E02-REQ-56, 57: E02 handles a restart during a routing (E02-OQ-4).
- E02-REQ-60: a stale configurator save is refused rather than merged (Sally and Winston agree).
- E02-REQ-19: an invalid active revision also pauses intake (Winston's proposal).
- E02-REQ-37: the inline preview allowlist is PDF, JPEG, PNG, GIF and WebP (E02-OQ-13).
- E02-REQ-74, 75, 76: added from Winston's design; the administrator has not reviewed them.
- E02-REQ-68: a read-only recent routings list at `/history` is in E02 (E02-OQ-8, joint recommendation).
- Ids may contain digits besides lowercase letters and `-`; exact keys are Winston's ([contract.yaml](../arch-epic-first-switch/contract.yaml)).
