---
title: "E02: First switch — Epic PRD"
template: prd-epic
version: 1.5.0
status: final
created: "2026-12-11"
updated: "2026-12-12"
parent: _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
epic: E02
sources:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-workflow-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-records-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/ux-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/nas-trial-j2.md
---

# E02: First switch — Epic PRD

## Table of Contents

- [Context](#context) — objective, capabilities, OKR, binding invariants, what is out
- [Journeys and flows](#journeys-and-flows) — E02-UJ-1 to E02-UJ-6
- [Rules, edge cases and failure modes](#rules-edge-cases-and-failure-modes) — the cases builders would otherwise guess
- [Requirements](#requirements) — E02-REQ-01 to E02-REQ-135, EARS (01 to 76 frozen; 77 to 122 from the review decisions of 2026-12-11; 123 to 135 from the decisions of 2026-12-12; grouped by topic)
- [Instrumentation](#instrumentation) — journal events behind OKR-1 and the triage-time counter-metric
- [Seams](#seams) — E01, E03–E06, E10, Kesh, Paperless, NAS mounts
- [Changes to the parent](#changes-to-the-parent) — deltas for the PRD, the epic ticket and the spine
- [Chunky story slice map](#chunky-story-slice-map) — six stories, build order S4, S2, S5, S6, S3, S1 (decided 2026-12-12) and the 100 % coverage matrix
- [Open questions](#open-questions) — E02-OQ-1 to E02-OQ-29, with owners and status; all settled
- [Assumptions](#assumptions) — proposals not yet confirmed by the administrator

## Context

Parent: [Pointsman v1 — Initiative PRD](../../../prd-pointsman/prd-pointsman.md), [Epic map, E02](../../../prd-pointsman/prd-pointsman.md#e02-first-switch); epic ticket [E02: First switch](../epic-first-switch.md); architecture [spine](../../../arch-spine-pointsman/arch-spine-pointsman.md), AD-5 to AD-15 and AD-20. Version 1.3.0 integrates the administrator's decisions of 2026-12-11 taken after the [workflow review](../../../reviews/review-workflow-2026-12-11.md) (WF-*) and the [records review](../../../reviews/review-records-2026-12-11.md) (RM-*), recorded in the [initiative](../../../initiative-pointsman-v1.md) Notes, and the answers to E02-OQ-1 to E02-OQ-20 recorded in the epic ticket's Notes. Version 1.4.0 integrates the administrator's decisions of 2026-12-12, which accept the joint recommendations on E02-OQ-21 to E02-OQ-29 (epic ticket Notes) and split alerts out of E06 into E10 (initiative Notes).

**Status.** Final (version 1.5.0, 2026-12-12). Every open question is settled: E02-OQ-2 was the last, answered by the administrator's [NAS trial J2](../arch-epic-first-switch/nas-trial-j2.md) and the decisions recorded with it in the epic ticket Notes (hard links not used; the input not fed by Synology Drive). Winston's E02 architecture is final on the same results. No open question blocks a story.

**Objective.** A person routes a scanned invoice to Kesh and Paperless with one choice, copies delivered and verified, from an installation the administrator configured in the browser without a TOML file; nothing routed reaches a destination twice, and the installation comes back from last night's snapshot.

**Capabilities owned here (first cut):** intake (CAP-1), route execution (CAP-2, with consumer behaviour per destination and partly delivered documents), the minimal duplicate guard (CAP-4), queues (CAP-5, without nesting), triage UI (CAP-6, queue view with preview), configuration (CAP-7, configurator with validation and TOML import and export), snapshot and restore (CAP-14).

**OKR moved:** routed through Pointsman (OKR-1), and found missing (OKR-2) through the duplicate guard and partly delivered documents. E02 cannot be read on its own: readings start after E06 and are graded on Passable (80 %) and Good (95 %). By the administrator's acceptance of E02-OQ-1, E02 aims for no band alone; it owes OKR-1 the journal events that make the reading possible, and a triage path short enough to keep the median triage time ≤ 30 s (counter-metric), computed without the person's identity.

**Binding invariants** (cited by handle, text in the [parent](../../../prd-pointsman/prd-pointsman.md#invariants)): all or nothing (INV-1, as restated on 2026-12-11: for what Pointsman may remove, with copies left downstream reported and tracked), verified release (INV-2), no silent double routing (INV-3, minimal guard), when in doubt nothing (INV-4), destination check (INV-5), stable files only (INV-7), actor recorded (INV-8), no hidden half route (INV-9, accepted with E02-OQ-4), configuration only (INV-11), data stays inside (INV-13).

**Out for this epic:** retention, undo, trash, the fingerprint index with its own retention, incidents (including the copy not taken after a delay) and the journal retention setting (E03); nested queues and option lists (E04); dry run, revision history with rollback and removal rules for entries (E05); users, login, roles, per-queue access rights, security events, error page, the choice of UI language and the journal export (E06); alert emails and the digest (E10) (parent OQ-14 and OQ-15, settled 2026-12-12); retention settings and their floors (E03, E05); OKR readings (after E06). Routings in E02 are real: they move real documents into real destinations (parent, Before and after E06).

## Journeys and flows

Until E06 every person is the one implicit actor (AD-14). Routings are real copies from E02 on. Folder names, labels, consumer behaviours and file names below are examples, not defaults (INV-11).

### E02-UJ-1 — The administrator sets up the first switch from an empty database

The configurator follows the dependency order of the objects: destinations, queues, inputs, entries. Each object is saved on its own, and each save adds a revision (E02-REQ-03).

1. The administrator opens Pointsman for the first time. The database holds no revision, so the web UI shows only the configurator, on an empty configuration (E02-REQ-01, E02-REQ-02).
2. **Destinations.** The administrator adds `kesh-famille` and `paperless`, each with its folder, and declares that both consumers take the files; the administrator allows deletion of Pointsman's unchanged copies in `kesh-famille`, whose files wait for a manual import, and leaves it off for `paperless`. For Paperless the administrator names the marker file that proves the share is mounted, placed in the folder above because Paperless picks up unknown files; for Kesh a staging folder beside the import folder. Each save adds a revision; a folder that does not exist yet gives a warning, not a refusal (E02-REQ-02, E02-REQ-21, E02-REQ-74, E02-REQ-20, E02-REQ-77, E02-REQ-78, E02-REQ-83, E02-REQ-85, E02-REQ-82).
3. **Queue.** The administrator adds the queue `inbox`, labelled "À traiter", and saves (E02-REQ-02).
4. **Input.** The administrator adds the input `a-traiter` on the scanners' folder and picks the queue `inbox` from the list. A first attempt puts the input folder inside the Paperless folder; the save is refused with the error under the path field, and the active revision stays unchanged (E02-REQ-05, E02-REQ-06, E02-REQ-07). The administrator corrects the path and saves.
5. **Entry.** The administrator adds the entry "Comptabilité famille" with its one-line description, in the queue `inbox`, and a route that copies to `kesh-famille`, then `paperless`; the destinations are picked from a list, and "Release the original" closes the route. The entry's id becomes read-only after this first save; the administrator moves the entry up to the top of the queue (E02-REQ-02, E02-REQ-11, E02-REQ-12, E02-REQ-116 to E02-REQ-119).
6. **Value moment:** each revision became active at once, without a restart; the next scan watches the input and the triage page shows the queue "À traiter", in the language of the browser (E02-REQ-04, E02-REQ-63, E02-REQ-120).

Alternate: the active revision is invalid against this Pointsman version at start; Pointsman starts, takes no file, routes nothing and shows the errors (E02-REQ-19). Alternate: the configurator page is stale because another tab saved meanwhile; the save is refused and the newer revision shown (E02-REQ-60).

### E02-UJ-2 — A user routes a scanned invoice in one choice

1. The scanner writes `Scan_2026-12-11_0832.pdf` into the input folder. For 60 s its size and time do not change across two scans; the file ends like a complete PDF. Pointsman takes it, fingerprints it, moves it to the internal store and reads the store copy back before it deletes the source; its log names the document by id only (E02-REQ-22 to E02-REQ-28, E02-REQ-99, E02-REQ-104, E02-REQ-112).
2. A user opens the queue "À traiter" (1 document, oldest waiting 4 minutes) (E02-REQ-106). The oldest unclaimed document opens with its preview beside the entries, each with its label and description, and a link opens the file in a new tab (E02-REQ-32 to E02-REQ-37, E02-REQ-69). The user could skip it or pick another from the queue's list (E02-REQ-70, E02-REQ-71).
3. The user reads the supplier's invoice in the preview and picks "Comptabilité famille". No confirmation step follows (E02-REQ-42, E02-OQ-19).
4. Pointsman checks that both destination folders exist and accept writes, stages and verifies the copies to Kesh then Paperless against the fingerprint, and only then gives each copy its final name, destinations whose consumer takes files first (E02-REQ-43, E02-REQ-46 to E02-REQ-48, E02-REQ-125).
5. **Value moment:** both copies are delivered and verified, and the page says so in those words, not "imported", until the user's next action (E02-REQ-135); Pointsman releases the original, the document leaves the queue, and the journal records the routing with the actor and the revision. The next document opens (E02-REQ-53, E02-REQ-54, E02-REQ-58, E02-REQ-59, E02-REQ-38, E02-REQ-87).

Alternate: a file with the same name already sits in the Kesh folder with other content; the copy lands as `Scan_2026-12-11_0832 (2).pdf` (E02-REQ-50); for a destination set to refuse clashing names, the copy fails instead (E02-REQ-84). Alternate: a Word file arrives; it has no preview; the page says so and offers to download the file (E02-REQ-36, E02-REQ-69). Alternate: the stored file cannot be read; the page says so in place of the preview (E02-REQ-121). Alternate: an empty file in the input is not taken and is counted on the overview (E02-REQ-115, E02-REQ-105).

### E02-UJ-3 — A route fails and nothing is half done

1. The Kesh share is not mounted, so its marker file is missing. A user picks "Comptabilité famille" for an invoice (E02-REQ-42).
2. Pointsman refuses the routing before the first copy; the document stays in "À traiter", still on screen, and the page names `kesh-famille` as missing (E02-REQ-44, E02-REQ-45, E02-REQ-72).
3. Later the share is back, but Paperless's folder rejects the second copy. The administrator allowed deletion in `kesh-famille`, so Pointsman deletes the unchanged Kesh copy it made, returns the document to its queue and tells the user which destination failed (E02-REQ-51, E02-REQ-45, E02-REQ-78).
4. Had deletion not been allowed in `kesh-famille`, the Kesh copy would stay: Pointsman names it in the report, keeps the document queued as partly delivered with `kesh-famille` listed, and offers a person to remove the copy after confirming (E02-REQ-52, E02-REQ-79, E02-REQ-80, E02-REQ-88, E02-REQ-89). For a destination whose consumer keeps files or is unknown, the report says the copy may already have been taken (E02-REQ-81).
5. The user chooses "Comptabilité famille" again for the partly delivered invoice; its route covers `kesh-famille`, so Pointsman copies only to `paperless` and the document is routed (E02-REQ-90). Had the user chosen an entry whose route leaves out `kesh-famille`, the page would ask, in one confirmation, to leave or remove the Kesh copy, "leave" preselected (E02-REQ-126).
6. **Value moment:** the journal shows a refused and a failed routing, both with the actor; every copy in a destination is either accounted for by the document or reported (E02-REQ-58).

Alternate: Pointsman restarts in the middle of a routing; at start it returns the document to its queue, records the routing as incomplete, removes its temporary files, and records as delivered a copy it published just before the restart; with copies left, the document is partly delivered (E02-REQ-56, E02-REQ-57, E02-REQ-92, E02-REQ-88). Alternate: a copy hangs on a share that stopped answering; the step fails at its deadline, the overview shows the running routing's age, and the health status reports a fault while it runs too long (E02-REQ-109 to E02-REQ-111). Alternate: a copy step finds the same file already in the folder; the step counts as done, and a later rollback never deletes that file (E02-REQ-49, E02-REQ-91). Incidents come with E03, the error page with E06, and emails with E10.

### E02-UJ-4 — The administrator keeps the configuration as a TOML file

1. The administrator exports the active revision and gets a TOML file (E02-REQ-13).
2. The administrator imports the same file on a test install; the active configuration there equals the exported one. Imported again on the first install, it changes nothing and adds no revision (E02-REQ-14, E02-REQ-15, E02-REQ-73).
3. The administrator imports a hand-edited file. A route on line 31 points at `kesh-famile`, an undeclared destination, and an entry id is used twice; Pointsman refuses the whole file, lists both errors with their lines, and keeps the active revision (E02-REQ-09, E02-REQ-08, E02-REQ-16, E02-REQ-07, E02-REQ-06).
4. **Value moment:** the configuration is backed up as a readable file and restored without a shell. The command-line import exists for repair only (E02-REQ-18).

### E02-UJ-5 — A file dropped twice waits for a person

1. On Monday a user routes `facture-garage.pdf`. On Tuesday Synology Drive brings the same file back into the input a few minutes after its deletion; Pointsman recognizes it, deletes it again and journals it, with no new document (E02-REQ-98).
2. On Wednesday a user drops the same invoice again under another name. Its fingerprint was already seen, so Pointsman holds it (E02-REQ-93).
3. The user opens the queue; the document shows as held, with the earlier routing of Monday (E02-REQ-94).
4. The user chooses "Comptabilité famille"; Pointsman asks for a confirmation first, since the same content was already routed. The user cancels and skips the document (E02-REQ-95, E02-REQ-70).
5. **Value moment:** the invoice does not reach Kesh twice. Had the user confirmed, the journal would record the confirmation with the actor (E02-REQ-96, E02-REQ-97).

Alternate: a PDF passes the quiet period but does not end like a complete PDF; Pointsman leaves it in the input and counts it as possibly incomplete on the overview, and takes it once it ends like a complete file; there is no "take it anyway", the file is fixed at the source (E02-REQ-99, E02-REQ-105, E02-OQ-25). A held duplicate has no discard exit in E02; it stays held until a person confirms it (E02-OQ-24).

### E02-UJ-6 — The administrator restores Pointsman from last night's snapshot

1. Each night Pointsman writes a consistent snapshot of its database and documents into its snapshot folder, which the NAS backs up (E02-REQ-100). One night the snapshot fails; the web UI says so until the next one succeeds (E02-REQ-101).
2. On Thursday the `/data` volume fails at 11:00. Six invoices were routed that morning.
3. The administrator follows the written restore procedure and restores Wednesday night's snapshot (E02-REQ-102).
4. Pointsman starts; every document not yet routed in the snapshot, the six invoices among them, is held for verification (E02-REQ-103).
5. **Value moment:** the user checks each held invoice against Kesh and Paperless and confirms only what is missing there; nothing reaches Kesh twice (E02-REQ-95, E02-REQ-96).

```mermaid
flowchart TD
    A[File in input] -->|stable over quiet period| B[Intake: copy to store, fingerprint, delete source]
    B --> Q[Queue of the input]
    Q -->|person opens| P[Preview and entries]
    P -->|no choice| Q
    P -->|choose entry| C{Every destination present and writable?}
    C -->|no| R[Refused before first copy] --> Q
    B -->|fingerprint already seen, or restored from a snapshot| H[Held: person confirms before routing] --> P
    C -->|yes| D[Copy, verify, publish, per destination]
    D -->|a copy fails, nothing left| F[Delete own copies where allowed] --> Q
    D -->|a copy fails, copies left| PD[Partly delivered: copies recorded and reported] --> Q
    Q -->|same entry on a partly delivered document| M[Copy to missing destinations only] --> E
    D -->|all delivered and verified| E[Release original: routed]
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
| Route with no copy action | Refused until E03 brings trash (E02-OQ-10, accepted) | E02-REQ-12 |
| Destination or staging path equal to or nested with an input path, either way ("loop": a copy would come back as a new document) | Refused (E02-OQ-5, accepted) | E02-REQ-05 |
| A state-changing request from a page of another site | Refused; nothing changes | E02-REQ-75 |
| Input or destination path not absolute, or inside the internal store | Refused | E02-REQ-62 |
| Two inputs with the same path, or one inside the other | Refused | E02-REQ-61 |
| Revision removes a queue that still holds documents, or a destination or entry used by a running routing | Refused | E02-REQ-17 |
| Revision removes a destination holding a present copy of a partly delivered document | Refused | E02-REQ-122 |
| Configurator page loaded before another save | Save refused; newer revision shown [ASSUMPTION] | E02-REQ-60 |
| Path missing on disk at save time | Warning, not refusal (E02-OQ-6, accepted) | E02-REQ-20 |
| Active revision invalid (at start, or after a command-line import) | Starts; takes no file and routes nothing; every page shows a notice linking to the errors | E02-REQ-19 |
| Imported file: TOML syntax error, unknown key, missing or newer `schema` | Refused with line | E02-REQ-16 |
| Imported file equals the active revision | Nothing changes; no revision added | E02-REQ-73 |
| File still being written | Not taken until size and time are stable over the quiet period, across two scans | E02-REQ-23 |
| Hidden or Office lock file (`.`, `~$`), or matching the input's ignore patterns | Skipped | E02-REQ-24 |
| File name not valid UTF-8 | Skipped; input shown in error | E02-REQ-76 |
| File in a subfolder of an input | Not taken (E02-OQ-11, decided); counted on the overview | E02-REQ-25, 105 |
| Source changes while it is copied into the store | Copy discarded; waits for a new quiet period | E02-REQ-27 |
| Crash after the store copy, before the source deletion | Next scan deletes the source; no second document | E02-REQ-29 |
| Source cannot be deleted (permissions) | Input error shown; no second document | E02-REQ-30 |
| Input folder missing or unreadable | Input shown as unavailable; other inputs keep working | E02-REQ-31 |
| Empty (zero-byte) file | Not taken (E02-OQ-7, decided); counted on the overview | E02-REQ-115, 105 |
| Queue empty | States it | E02-REQ-35 |
| Type outside the preview allow-list (PDF, JPEG, PNG, GIF, WebP) | States that no preview exists; offers the file as a download | E02-REQ-36, 69 |
| Person skips a document | Claim released; next unclaimed document shown | E02-REQ-70 |
| Nobody chooses | Document waits; no default entry, no timeout | E02-REQ-39 |
| Two browser tabs choose for the same document | Second choice refused; current state shown | E02-REQ-41 |
| Destination missing, marker absent, or not writable | Routing refused before the first copy; document stays queued and on screen | E02-REQ-43, 44, 72 |
| A copy fails or fails verification | Own unchanged copies deleted where the destination allows deletion; document back in its queue | E02-REQ-51, 79 |
| A copy Pointsman cannot or may not delete when the routing fails | Listed in the failure report; document queued as partly delivered with that copy | E02-REQ-52, 88, 89 |
| Destination does not allow deletion | No copy deleted there without a person's confirmation; a confirmed removal deletes only an unchanged copy | E02-REQ-79, 80 |
| Consumer keeps files or is unknown | Reports say a copy left or gone may already have been taken | E02-REQ-81 |
| Entry whose route covers every destination holding a delivered copy, chosen for a partly delivered document ("same entry", compared by destination) | Copies only to destinations without a delivered copy, without asking | E02-REQ-90 |
| Entry whose route leaves out a destination holding a delivered copy | One confirmation with a choice per such copy to leave or remove it, "leave" preselected; a removal deletes only an unchanged copy | E02-REQ-126, 80 |
| Every copy staged and verified | Published: destinations that take files first, those that keep files or are unknown last | E02-REQ-125 |
| Deletion allowed on a destination that keeps files or is unknown | Warning, saved; never refused | E02-REQ-124 |
| New destination | Consumer behaviour starts as unknown | E02-REQ-123 |
| A copy step found the same file already there | Counted as done; never deleted by a rollback; reported as already there | E02-REQ-49, 91 |
| Restart after a copy was published, before it was recorded | Copy found at start and recorded as delivered | E02-REQ-92 |
| A copy step hangs (share stopped answering) | Step fails at the step deadline (5 minutes per copy by default); running routing's age on the overview; fault in the health status past the alarm time | E02-REQ-109, 110, 111, 128 |
| Fingerprint already seen at intake | Held; a choice of entry asks for a confirmation first; confirmation journaled with the actor | E02-REQ-93, 95, 96 |
| A file reappears in an input within the reappearance window (7 days by default) after its source was deleted (same path, size, time, fingerprint) | Deleted again, journaled; no document | E02-REQ-98, 129 |
| A held duplicate nobody wants | Stays held until a person confirms; no discard exit in E02 (E02-OQ-24) | E02-REQ-95 |
| Stable PDF or JPEG that does not end like a complete file | Left in the input, counted as possibly incomplete, checked again at each scan; no "take it anyway", fixed at the source (E02-OQ-25) | E02-REQ-99, 105 |
| Store copy differs from the fingerprint when read back at intake | Source not deleted | E02-REQ-104 |
| Free space on the data volume below the floor (1 GiB by default) | No file taken; intake shown as paused; routing goes on | E02-REQ-107, 127 |
| Nightly snapshot fails | Failure shown on every page until a snapshot succeeds | E02-REQ-101 |
| Start from a restored snapshot | Every document not yet routed is held for verification | E02-REQ-103 |
| Staging folder inside its destination folder | Warning, saved | E02-REQ-82 |
| Staging folder inside its destination folder, consumer declared as watching subfolders | Refused | E02-REQ-133 |
| Destination set to refuse clashing names, final name taken with other content | Copy fails; routing rolled back as for any failed copy | E02-REQ-84 |
| Label over 80, description over 200 or id over 48 characters | Refused (E02-OQ-18, accepted) | E02-REQ-119 |
| Stored file of a queued document unreadable | The page says so in place of the preview; a routing of it fails (E02-OQ-16, accepted) | E02-REQ-121 |
| Final name exists, same content | Copy counted as done | E02-REQ-49 |
| Final name exists, other content | ` (2)`, ` (3)`… before the extension; never overwrites; no free name up to ` (99)` fails the copy and rolls the routing back | E02-REQ-50, 51 |
| A second choice while a routing runs | Waits its turn; one routing at a time | E02-REQ-55 |
| Restart during a routing | Document back in its queue; routing incomplete; temporary files removed; finished copies left and listed | E02-REQ-56, 57 |
| Configuration changes during a routing | Routing finishes with the revision it started with | E02-REQ-04 |

Routing states follow the spine ([AD-11](../../../arch-spine-pointsman/arch-spine-pointsman.md#ad-11--one-executor-write-ahead-routing-copy-then-verify-then-rename)): `running`, `done`, `failed`, `refused`, `incomplete` (`undone` is E03). Document states used in E02: `queued`, `held`, `routing`, `routed`; `expired` arrives with E03. A held document carries its reason (duplicate, restored). Partly delivered is a queued document that records delivered copies; whether it is a state or a recorded condition is Winston's choice, as long as it shows and re-routes as required here (E02-REQ-88 to E02-REQ-90).

## Requirements

**ID freeze (2026-12-11).** The ids E02-REQ-01 to E02-REQ-76 are frozen. They are grouped by topic, not in numeric order. No id is renumbered or reused; a new requirement takes the next free number (E02-REQ-77 onward), and a dropped requirement keeps its id, marked withdrawn. On 2026-12-11 the review decisions added E02-REQ-77 to E02-REQ-114, and the settled E02 open questions added E02-REQ-115 to E02-REQ-121. Three frozen requirements keep their id and their intent, with amended wording (marked *amended*): E02-REQ-51 and E02-REQ-52 (restated INV-1) and E02-REQ-46 (copies staged and verified in the configured order; their publish order is E02-REQ-125, settled by E02-OQ-23b). E02-REQ-122 (alignment round) protects copies of partly delivered documents. On 2026-12-12 the administrator's decisions on E02-OQ-21 to E02-OQ-29 added E02-REQ-123 to E02-REQ-135 and amended E02-REQ-90 ("same entry" compared by destination, E02-OQ-23c).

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

The routing alarm time (E02-REQ-111) takes no value of its own: Winston's contract derives it from the step deadlines (twice their sum plus 60 s).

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

Retention floors (RM-M2), kept by the same decision, bind the retention settings of E03 and E05; E02 has no retention setting, so no E02 requirement carries them.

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

## Instrumentation

Everything is read from the journal inside Pointsman (INV-13); no external telemetry. The page or export that turns events into monthly figures is not E02's (parent OQ-9).

| Signal | Event (spine convention) | Proves | Read by, when | REQ |
|---|---|---|---|---|
| Documents received through inputs | `document.taken` | Denominator floor for OKR-1, beside the administrator's estimate of documents received | Administrator, monthly after E06 | E02-REQ-65 |
| Documents routed | `routing.done`, one per document | OKR-1 numerator | Administrator, monthly after E06 | E02-REQ-66 |
| Refused, failed, incomplete routings | `routing.refused`, `routing.failed`, `routing.incomplete` | Refused routes never count as success (OKR-2 counter-metric) | Administrator; incidents from E03 | E02-REQ-58 |
| Triage time per document | Open to routing start, kept without the person's identity (Winston proposes a per-day count of durations, spine AD-39) | Median ≤ 30 s (OKR-1 counter-metric), without monitoring a person | Administrator, monthly after E06 | E02-REQ-67, 114 |
| Configuration changes | revision with actor and time | Each routing names the revision that ran it | Administrator, on demand | E02-REQ-03, 58 |
| Duplicates held and confirmed | hold and confirmation events, with the confirming actor | No silent double routing (INV-3, OKR-2) | Administrator, on demand | E02-REQ-93, 96 (OKR-2) |
| Files brought back by a sync client | deletion of a reappearing file, journaled | Risk R1 seen, not routed twice (OKR-2) | Administrator, on demand | E02-REQ-98 |
| Copies left downstream | partly delivered documents and their delivered copies | Copies left are tracked, never forgotten (INV-1, OKR-2) | Administrator; incidents from E03 | E02-REQ-88 (OKR-2), 52 |
| Snapshot written or failed | snapshot outcome, journaled | Backups exist from the first real routing (RM-B1) | Administrator, after each failure | E02-REQ-100, 101 |
| Documents held after a restore | hold events with reason `restored`, and their confirmations | Nothing routed since the snapshot reaches a destination twice (OKR-2) | Administrator, after each restore | E02-REQ-103, 96 (OKR-2) |

Routings before E06 are real copies, journaled like any other under the implicit actor; they do not count toward OKR readings, which start after E06 (initiative Notes, 2026-12-11).

## Seams

| Other side | What E02 needs or gives | Owner | When unavailable |
|---|---|---|---|
| E01 pipeline and skeleton | Needs the image, CI, Fluent setup and minimal web page | E01 (done first) | E02 does not ship |
| E03 Safe routing | Gives the journal, routing states, the kept originals, the held state with the minimal duplicate guard, and the tracked copies of partly delivered documents; E03 adds retention (90 days by default), undo, trash (administrator only, with confirmation), the fingerprint index with its retention, the journal retention setting (365 days by default, E02-REQ-131) with the retention floors (RM-M2, kept 2026-12-12), and incidents, among them "copy not taken after delay" | E03 | Until E03, originals stay in the store, the guard compares with every document taken, and failures and copies left show only in the web UI |
| E04 Dynamic queues | Gives the queue model and entry shape; E04 adds entries that open a queue, option lists and the loop check between queues | E04 | Entries only run routes in E02 |
| E05 Configuration | Gives the configurator, revisions and shared validation; E05 adds dry run, revision history with rollback, removal rules | E05 | Revisions are kept but not browsable |
| E06 Users and alerts | Gives the implicit actor seam (AD-14) and one access check on every page that shows a document (spine AD-37); E06 adds users, roles, per-queue access rights, security events, the journal export, the administrator-only configurator and the error page | E06 | One implicit actor; anyone on the LAN can configure and confirm (E02-OQ-14, upheld by E02-OQ-22) |
| E10 Alerts | Gives the journal events and incidents that alerts count; E10 adds content-free alert emails and the digest (kind and count only, no age; parent OQ-18) | E10 | Failures and copies left show only in the web UI |
| Kesh import folder | Receives copies; Kesh takes them on a manual import and does not ignore temporary files (Winston, from Kesh's source), so its destination uses a staging folder (E02-REQ-74) | Kesh | Destination check refuses; document stays queued |
| Paperless consume folder | Receives copies and takes them: it polls its consume folder and takes a renamed copy within 15 to 30 s; it ignores `.pointsman-*.part` files and subfolders (E02-OQ-2, NAS trial J2) | Paperless | Same; a copy it took cannot be taken back, so a failure after it leaves the document partly delivered |
| Any consumer | The destination contract (E02-REQ-86): what Pointsman guarantees and what the installer checks | Consumer owner; installer | — |
| NAS backup of the snapshot folder | Copies the nightly snapshot off the volume; its destination and encryption are the installer's duty | Administrator (NAS) | A lost volume loses the waiting documents since the last backup |
| NAS shared folders under `/nas/` | Inputs and destinations live there (AD-17) | Administrator | Input unavailable (E02-REQ-31) or routing refused (E02-REQ-44) |
| Browsers on the LAN, iPad Safari included | Triage and configurator | Users | Preview fallback per E02-OQ-3 |

## Changes to the parent

**Applied on 2026-12-11 to the [initiative PRD](../../../prd-pointsman/prd-pointsman.md) (version 1.7.0), from the administrator's review decisions:** INV-1 restated; Document, Destination, Route, Retained original, Actor, Journal and Incident rewritten, Snapshot and Proposal (v2) added; the state diagram gains partly delivered and the restore hold; "Never: Pointsman is not an archive" and the agent boundary; scope, OKR wording ("routed" means delivered and verified; triage time without identity); CAP-14 (snapshot and restore) and CAP-15 (records trail); the E02, E03, E06, E07 and E08 entries of the Epic map; OQ-5, OQ-6 and OQ-7 settled, OQ-12 to OQ-18 opened; risks. E02 now owns CAP-4 (minimal guard) and CAP-14, binds INV-3 and INV-9, and moves OKR-2 as well as OKR-1.

**Applied on 2026-12-12 to the initiative PRD (version 1.8.0):** E06 split, with E10 (Alerts) taking the alert emails, the digest and OKR-4 (OQ-14, OQ-15 settled); no age in the digest, INV-14 unchanged (OQ-18); OQ-12, OQ-13 and OQ-16 deferred after v1; E02 story order in the E02 entry of the Epic map.

**Still for Sofia** (this run edits neither file):

1. Epic ticket E02: add INV-3 and INV-9 to `invariants`, CAP-4 and CAP-14 to `covers`, OKR-2 to `okrs`; restate INV-1; extend Done when with "a file dropped twice is held until a person confirms" and "a restore from the nightly snapshot holds every document not yet routed"; drop "retention, undo and the fingerprint index" as one non-goal in favour of "retention, undo, trash and the fingerprint index with its own retention"; "loop" reads "a destination or staging folder nested with an input" (E02-OQ-5, accepted).
2. Epic tickets E03, E06, E07 and the initiative Capabilities table: follow the PRD Epic map 1.8.0 (CAP-4 and CAP-14 into E02, CAP-15, per-queue rights, security events and the journal export in E06, OQ-6 settled in E07's Notes); create the E10 (Alerts) epic ticket with CAP-9 and OKR-4, and remove alerts from E06.
3. `tickets.toml`: E02 description gains the duplicate guard and the snapshot; E10 added after E06.
4. E02 stories: build in the order S4, S2, S5, S6, S3, S1 (E02-OQ-28); S4 then carries the shared validator and the revision store that S1 would otherwise build.

**Still for Winston** (spine 1.x and E02 design): the spine already carries AD-34 to AD-39 and the amended AD-7, AD-10 to AD-13, AD-16 to AD-18 (read on 2026-12-11, 22:36). Points to agree are listed in [Alignment](#alignment-with-the-e02-ux-and-architecture-designs). From the decisions of 2026-12-12: AD-16 goes back to a digest without ages (parent OQ-18); the pending marks on `watches_subfolders`, `file_mode`, `file_group` and the retention floors (AD-13) are lifted; the publish order of AD-11 is confirmed (E02-REQ-125).

**Earlier deltas, now settled:** "loop" in E02 (E02-OQ-5, accepted); INV-9 in E02 (E02-OQ-4, accepted); release without retention (E02-REQ-54, no parent change); removal overlap with E05 (E02-OQ-9, accepted: E02 owns the integrity refusal); recent routings (E02-OQ-8, accepted); staging folder and publish (spine AD-11, amended by Winston); same-site guard (E02-REQ-75, no parent change).

### Alignment with the E02 UX and architecture designs

Read on 2026-12-11 after the review decisions: Winston's spine (AD-34 to AD-39 and the amended ADs; his E02 technical design was not yet updated) and Sally's [experience spine](../ux-epic-first-switch/EXPERIENCE.md) and [epic UX](../ux-epic-first-switch/ux-epic-first-switch.md). The three agree on: consumer behaviour per destination with `unknown` as default; deletion off by default, a warning (not a refusal) when allowed on a destination that keeps files or is unknown; a confirmed removal of a copy left downstream, deleting only an unchanged copy; partly delivered derived from tracked copies, re-route with the same entry delivering only missing copies; the held state with a confirmation before routing, reasons `duplicate` and `restored`; "routed" worded as delivered and verified; the overview with oldest age, files not taken by reason and free space; the restore hold; ids in logs; log rotation; triage time without identity.

Points that were still to agree, settled on 2026-12-12 by the administrator's acceptance of the joint recommendations unless the row says otherwise:

| Point | John (this PRD) | Winston (spine) | Sally (UX) |
| --- | --- | --- | --- |
| Possibly incomplete file (WF-I5) | Left in the input and counted (E02-REQ-99); no "take it anyway" (E02-OQ-25, settled) | Left in the input, rechecked each scan (AD-7) | Designs both; Q-18 |
| Another entry on a partly delivered document | Per copy, "leave" preselected, one confirmation (E02-REQ-126; E02-OQ-23a, settled) | Per copy, remove or leave, "leave" preselected, one confirmation (AD-35) | Per copy, "Leave it" preselected, one confirmation (Q-15 settled) |
| Publish order | All staged and verified first; takes first, keeps and unknown last (E02-REQ-125; E02-OQ-23b, settled) | Destinations that take files first, keeps and unknown last (AD-11, after RM-D1) | — |
| "Watches subfolders" setting (WF-C4) | Kept as an advanced setting; refusal when set (E02-REQ-132, 133; E02-OQ-29, settled) | In the destination settings, error when set (AD-34) | Not designed; Q-22 |
| File mode and group per destination (WF-C3) | Kept as advanced settings (E02-REQ-132, 134) | In the destination settings (AD-34, AD-17) | — |
| Age in the digest (WF-I6) | No age in the digest; INV-14 unchanged (parent OQ-18, settled) | AD-16 amended to carry ages | — |
| Retention floors (RM-M2) | Kept; they bind E03 and E05, not E02 | Adopted in AD-13 (7 days; journal ≥ originals) | — |
| Snapshot failure (not part of the 2026-12-12 decisions) | Shown on every page until a snapshot succeeds (E02-REQ-101) | Journaled, shown on the overview (AD-36) | — |
| Default values | Decided (E02-REQ-127 to 131; E02-OQ-26) | `min_free_mb` 1024, `copy_timeout` 300 s, `reappear_days` 7, snapshot 02:30, journal 365 days | Q-20 |
| Journal export epic | E06 (parent OQ-15, settled) | Open, before E05 | Q-23 |

## Chunky story slice map

Six stories, each verifiable end to end on the NAS. S5 and S6 are new: the minimal duplicate guard and the snapshot moved into E02 on 2026-12-11.

**Build order (decided 2026-12-12, E02-OQ-27 and E02-OQ-28):** S4, S2, S5, S6, S3, S1.

- S4 comes first, so that S2, S5 and S3 run against a TOML-imported configuration; S4 carries the shared validator and the revision store that S1 would otherwise build (Sofia's slicing proposal, WF-D4; Winston's seams work in either order).
- S6 ships before S3, so the nightly snapshot exists before the first real routing (RM-B1).
- S1, the browser configurator, comes last, on the validator and revision store S4 built.

| Story | Outcome | Journey beats |
|---|---|---|
| **S1 — The first switch is configured in the browser** | From an empty database, the administrator sets inputs, destinations (with consumer behaviour, deletion, collision and marker settings), queues, entries and routes; invalid input is refused with located errors; each save is a live revision | E02-UJ-1 beats 1–6 and alternates |
| **S2 — A scanned file waits in its queue with a preview** | A stable, complete file in an input becomes a document in its queue, its store copy read back before the source goes; the overview shows oldest ages, files not taken by reason and free space; the triage page shows the document, oldest first, with preview and entries; logs carry ids only | E02-UJ-2 beats 1–2 and alternates (no preview, unreadable file, empty file), E02-UJ-5 alternate (possibly incomplete) |
| **S3 — One choice copies to every destination, verified** | Choosing an entry checks destinations, copies, verifies, publishes, releases, journals; refusal, failure, restart and a hung share leave nothing untracked; copies left downstream make the document partly delivered, and the same entry delivers only the missing copies | E02-UJ-2 beats 3–5, E02-UJ-3 beats 1–6 and alternates |
| **S4 — The configuration travels as TOML** | Export, import with the same validation, round trip, line-located errors, repair command | E02-UJ-4 beats 1–4 |
| **S5 — A document seen twice waits for a person** | A fingerprint already seen holds the document; the person sees why and confirms before routing; a file a sync client brings back is deleted again | E02-UJ-5 beats 1–5 |
| **S6 — Pointsman comes back from last night's snapshot** | A nightly consistent snapshot, its failure shown, a written restore procedure, and every document not yet routed held after a restore | E02-UJ-6 beats 1–5 |

**100 % REQ coverage matrix**

| Item | Story | Item | Story | Item | Story |
|---|---|---|---|---|---|
| E02-REQ-01 | S1 | E02-REQ-42 | S3 | E02-REQ-83 | S1 |
| E02-REQ-02 | S1 | E02-REQ-43 | S3 | E02-REQ-84 | S3 |
| E02-REQ-03 | S1 | E02-REQ-44 | S3 | E02-REQ-85 | S3 |
| E02-REQ-04 | S1 | E02-REQ-45 | S3 | E02-REQ-86 | S3 |
| E02-REQ-05 | S4, S1 | E02-REQ-46 | S3 | E02-REQ-87 | S3 |
| E02-REQ-06 | S4, S1 | E02-REQ-47 | S3 | E02-REQ-88 (OKR-2) | S3 |
| E02-REQ-07 | S4, S1 | E02-REQ-48 | S3 | E02-REQ-89 | S3 |
| E02-REQ-08 | S4, S1 | E02-REQ-49 | S3 | E02-REQ-90 | S3 |
| E02-REQ-09 | S4, S1 | E02-REQ-50 | S3 | E02-REQ-91 | S3 |
| E02-REQ-10 | S4, S1 | E02-REQ-51 | S3 | E02-REQ-92 | S3 |
| E02-REQ-11 | S4, S1 | E02-REQ-52 | S3 | E02-REQ-93 (OKR-2) | S5 |
| E02-REQ-12 | S4, S1 | E02-REQ-53 | S3 | E02-REQ-94 | S5 |
| E02-REQ-13 | S4 | E02-REQ-54 | S3 | E02-REQ-95 | S5 |
| E02-REQ-14 | S4 | E02-REQ-55 | S3 | E02-REQ-96 (OKR-2) | S5 |
| E02-REQ-15 | S4 | E02-REQ-56 | S3 | E02-REQ-97 | S5 |
| E02-REQ-16 | S4 | E02-REQ-57 | S3 | E02-REQ-98 | S5 |
| E02-REQ-17 | S4, S1 | E02-REQ-58 | S3 | E02-REQ-99 | S2 |
| E02-REQ-18 | S4 | E02-REQ-59 | S1 | E02-REQ-100 | S6 |
| E02-REQ-19 | S4, S1 | E02-REQ-60 | S4, S1 | E02-REQ-101 | S6 |
| E02-REQ-20 | S4, S1 | E02-REQ-61 | S4, S1 | E02-REQ-102 | S6 |
| E02-REQ-21 | S1 | E02-REQ-62 | S4, S1 | E02-REQ-103 (OKR-2) | S6 |
| E02-REQ-22 | S2 | E02-REQ-63 | S1 | E02-REQ-104 | S2 |
| E02-REQ-23 | S2 | E02-REQ-64 | S2 | E02-REQ-105 | S2 |
| E02-REQ-24 | S2 | E02-REQ-65 (OKR-1) | S2 | E02-REQ-106 | S2 |
| E02-REQ-25 | S2 | E02-REQ-66 (OKR-1) | S3 | E02-REQ-107 | S2 |
| E02-REQ-26 | S2 | E02-REQ-67 (OKR-1) | S3 | E02-REQ-108 | S2 |
| E02-REQ-27 | S2 | E02-REQ-68 | S3 | E02-REQ-109 | S3 |
| E02-REQ-28 | S2 | E02-REQ-69 | S2 | E02-REQ-110 | S3 |
| E02-REQ-29 | S2 | E02-REQ-70 | S2 | E02-REQ-111 | S3 |
| E02-REQ-30 | S2 | E02-REQ-71 | S2 | E02-REQ-112 | S2 |
| E02-REQ-31 | S2 | E02-REQ-72 | S3 | E02-REQ-113 | S2 |
| E02-REQ-32 | S2 | E02-REQ-73 | S4 | E02-REQ-114 (OKR-1) | S3 |
| E02-REQ-33 | S2 | E02-REQ-74 | S3 | E02-REQ-115 | S2 |
| E02-REQ-34 | S2 | E02-REQ-75 | S1 | E02-REQ-116 | S1 |
| E02-REQ-35 | S2 | E02-REQ-76 | S2 | E02-REQ-117 | S1 |
| E02-REQ-36 | S2 | E02-REQ-77 | S1 | E02-REQ-118 | S1 |
| E02-REQ-37 | S2 | E02-REQ-78 | S1 | E02-REQ-119 | S4, S1 |
| E02-REQ-38 | S3 | E02-REQ-79 | S3 | E02-REQ-120 | S1 |
| E02-REQ-39 | S2 | E02-REQ-80 | S3 | E02-REQ-121 | S2 |
| E02-REQ-40 | S2 | E02-REQ-81 | S3 |  |  |
| E02-REQ-41 | S3 | E02-REQ-82 | S4, S1 |  |  |
| E02-REQ-122 | S4, S1 | E02-REQ-127 | S2 | E02-REQ-132 | S1 |
| E02-REQ-123 | S1 | E02-REQ-128 | S3 | E02-REQ-133 | S4, S1 |
| E02-REQ-124 | S4, S1 | E02-REQ-129 | S5 | E02-REQ-134 | S3 |
| E02-REQ-125 | S3 | E02-REQ-130 | S6 | E02-REQ-135 | S3 |
| E02-REQ-126 | S3 | E02-REQ-131 | S2 |  |  |

| Invariant | Story | Realized by |
|---|---|---|
| INV-1 All or nothing (restated) | S3 | E02-REQ-51, 52, 79, 80, 88, 89, 90, 91, 125, 126 |
| INV-2 Verified release | S3 | E02-REQ-47, 48, 53, 104 (intake read-back, S2) |
| INV-3 No silent double routing (minimal guard) | S5 | E02-REQ-93, 95, 96, 98, 129 |
| INV-4 When in doubt, nothing | S2 | E02-REQ-39 |
| INV-5 Destination check | S3 (marker in S1) | E02-REQ-21, 43, 44, 85 |
| INV-7 Stable files only | S2 | E02-REQ-23, 27, 99 |
| INV-8 Actor recorded | S3 (actor seam in S1) | E02-REQ-58, 59, 96 |
| INV-9 No hidden half route | S3 | E02-REQ-56, 57, 92 |
| INV-11 Configuration only | S1 | E02-REQ-63, 77, 123 |
| INV-13 Data stays inside | S2 | E02-REQ-64 |

Zero uncovered items: 135 requirements, 4 OKR-1 and 4 OKR-2 measurement requirements among them (OKR-2: E02-REQ-88, 93, 96, 103), 10 binding invariants.

## Open questions

E02-OQ-1 and E02-OQ-3 to E02-OQ-20 were settled by the administrator on 2026-12-11, and E02-OQ-21 to E02-OQ-29 on 2026-12-12 by accepting the joint recommendations (epic ticket Notes); their rows stay for traceability. E02-OQ-2 was settled on 2026-12-12 by the NAS trial J2; no question is open.

| ID | Question | Owner | Needed by | Blocks |
|---|---|---|---|---|
| **E02-OQ-1 — Target band** | Settled: E02 aims for no band alone, only for complete events (joint recommendation accepted) | — | — | — |
| **E02-OQ-2 — Temporary files at destinations** | Settled 2026-12-12 by the [NAS trial J2](../arch-epic-first-switch/nas-trial-j2.md): Paperless ignores `.pointsman-*.part` files, takes a copy renamed into its consume folder, and polls its folder; Kesh does not ignore temporary files, so its destination still needs a staging folder (E02-REQ-74); Pointsman publishes by rename without replace only, hard links are not used (administrator's decision); a staging folder and its destination must sit under one bind mount, since a rename between two mounts fails | — | — | — |
| **E02-OQ-3 — iPad preview** | Settled: iPad Safari shows the whole PDF | — | — | — |
| **E02-OQ-4 — Restart in E02** | Settled: INV-9 binds E02; incidents stay with E03 | — | — | — |
| **E02-OQ-5 — What "loop" means in E02** | Settled: a destination or staging folder nested with an input, either way | — | — | — |
| **E02-OQ-6 — Missing path at save** | Settled: a warning, not a refusal | — | — | — |
| **E02-OQ-7 — Empty files** | Settled: zero-byte files are not taken (E02-REQ-115) | — | — | — |
| **E02-OQ-8 — Recent routings in E02** | Settled: a read-only "Recent routings" list, which E03 extends with undo | — | — | — |
| **E02-OQ-9 — Removal overlap with E05** | Settled: E02 owns the integrity refusal, E05 the removal rules and messages | — | — | — |
| **E02-OQ-10 — Release-only routes** | Settled: refused until E03 brings trash | — | — | — |
| **E02-OQ-11 — Subfolders in inputs** | Settled: scanners write to their own folders; intake takes top-level files only | — | — | — |
| **E02-OQ-12 — Editing ids** | Settled: ids read-only after the first save; an import may rename under the state check (E02-REQ-118) | — | — | — |
| **E02-OQ-13 — Which previews** | Settled: inline previews for PDF, JPEG, PNG, GIF and WebP only | — | — | — |
| **E02-OQ-14 — Who may configure before E06** | Settled: anyone on the local network, during the period before E06. See E02-OQ-22 | — | — | — |
| **E02-OQ-15 — Entry order** | Settled: configuration order, with move up and move down (E02-REQ-116, 117) | — | — | — |
| **E02-OQ-16 — Unreadable document file** | Settled: the page says the file cannot be read, and a routing of it fails (E02-REQ-121) | — | — | — |
| **E02-OQ-17 — Folder picker** | Settled: no picker in E02 | — | — | — |
| **E02-OQ-18 — Text limits** | Settled: label ≤ 80, description ≤ 200, id ≤ 48 characters (E02-REQ-119) | — | — | — |
| **E02-OQ-19 — Confirmation before routing** | Settled: one tap routes a plain queued document; held documents ask first (E02-REQ-95). See E02-OQ-22 | — | — | — |
| **E02-OQ-20 — UI language before E06** | Settled: the browser's preferred language, English by default (E02-REQ-120) | — | — | — |
| **E02-OQ-21 — Removing a copy left downstream** | Settled 2026-12-12: E02 offers the confirmed removal of a copy left downstream (E02-REQ-80); the deletion setting is per destination (E02-REQ-78); allowing it on a destination that keeps files or is unknown warns, never refuses (E02-REQ-124) | — | — | — |
| **E02-OQ-22 — Answers given for "trials"** | Settled 2026-12-12: both still hold before E06; anyone on the local network may configure, and one tap routes a plain queued document without confirmation | — | — | — |
| **E02-OQ-23 — Partly delivered: other entry, publish order** | Settled 2026-12-12: (a) a choice per delivered copy to leave or remove it, "leave" preselected, in one confirmation (E02-REQ-126); (b) every copy staged and verified before any is published, destinations that keep files or are unknown published last (E02-REQ-125, AD-11); (c) "the same entry" is compared by destination: any entry whose route covers every destination holding a delivered copy (E02-REQ-90, amended) | — | — | — |
| **E02-OQ-24 — Discarding a held duplicate** | Settled 2026-12-12: no discard exit in E02; a held duplicate waits until a person confirms it | — | — | — |
| **E02-OQ-25 — Possibly incomplete files** | Settled 2026-12-12: the file stays in the input (E02-REQ-99); no "take it anyway", a damaged file is fixed at the source | — | — | — |
| **E02-OQ-26 — Values** | Settled 2026-12-12: 1 GiB minimum free space on `/data`, 5 minutes per copy, 7-day reappearance window, nightly snapshot at 02:30, journal kept 365 days (E02-REQ-127 to 131); the routing alarm time derives from the step deadlines | — | — | — |
| **E02-OQ-27 — Real documents before S6** | Settled 2026-12-12: S6 ships before S3, so the snapshot exists before the first real routing | — | — | — |
| **E02-OQ-28 — S4 before S1** | Settled 2026-12-12: story order S4, S2, S5, S6, S3, S1 | — | — | — |
| **E02-OQ-29 — "Watches subfolders"** | Settled 2026-12-12: kept as an advanced destination setting that turns the staging-inside-destination warning into a refusal (E02-REQ-132, 133), with `file_mode`, `file_group`, the refusal of clashing names and the retention floors | — | — | — |

For other epics, in the administrator's words: the queue-loop check belongs to **E04** (nested queues); browsing past revisions and removal messages belong to **E05**; incidents, among them "copy not taken after delay" and "downstream correction needed", belong to **E03**, the error page to **E06**, and alert emails and the digest to **E10**; trash reserved to the administrator, retention of 90 days and the journal retention belong to **E03**; per-queue access rights, security events and the journal export belong to **E06** (parent OQ-14, OQ-15).

## Assumptions

Proposals not yet confirmed by the administrator, none of them blocking a story; each has a note.

- E02-REQ-103: Pointsman can tell at start that it runs on a restored snapshot (Winston: a mark in the snapshot, spine AD-36).
- E02-REQ-54: released originals stay in the internal store, never purged, until E03.
- E02-REQ-60: a stale configurator save is refused rather than merged (Sally and Winston agree).
- E02-REQ-19: an invalid active revision also pauses intake (Winston's proposal).
- E02-REQ-74, 75, 76: added from Winston's design; the administrator has not reviewed them.
- Ids may contain digits besides lowercase letters and `-`; exact keys are Winston's ([contract.yaml](../arch-epic-first-switch/contract.yaml)).
