---
title: "E02: First switch — Epic UX"
template: ux-epic
label: "Epic UX Design"
version: 1.3.0
status: final
created: "2026-12-11"
updated: "2026-12-12"
epic: E02
companions:
  - EXPERIENCE.md
  - DESIGN.md
sources:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/prd-epic-first-switch/prd-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql
  - _bmad-output/initiative-pointsman-v1/reviews/review-workflow-2026-12-11.md
  - _bmad-output/initiative-pointsman-v1/reviews/review-records-2026-12-11.md
---

# E02: First switch — Epic UX

## Table of Contents

- [Context and inherited system](#context-and-inherited-system) — what this UX inherits, and why a local DESIGN.md exists
- [Screens and IA](#screens-and-ia) — queue view, routing result, configurator, import and export, first run
- [Update after the reviews](#update-after-the-reviews) — what the 2026-12-11 decisions change on screen
- [Update after the administrator's decisions (2026-12-12)](#update-after-the-administrators-decisions-2026-12-12) — pending marks removed, Q-13 to Q-23 settled, E10 Alerts
- [Flows and journeys](#flows-and-journeys) — five flows, with failure branches
- [States and edge cases](#states-and-edge-cases) — refused, failed, partly delivered, held, empty, unreachable, stale, invalid
- [Component and visual deltas](#component-and-visual-deltas) — entry button, result banner, route editor
- [Microcopy and accessibility](#microcopy-and-accessibility) — EN and FR copy, floor
- [Mockups and visual references](#mockups-and-visual-references) — three interactive HTML mockups
- [System impact and deferred](#system-impact-and-deferred) — tokens to adopt upstream, room left for E03–E06 and E10
- [Alignment with the epic PRD and architecture](#alignment-with-the-epic-prd-and-architecture) — points to agree with John and Winston
- [Open questions](#open-questions) — Q-1 to Q-24; only Q-10 and Q-11 stay, deferred
- [Assumptions](#assumptions) — proposals not confirmed

## Context and inherited system

- Epic ticket: [E02: First switch](../epic-first-switch.md). Requirements: John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md), draft 1.4.0, E02-REQ-01 to E02-REQ-135 (01–76 frozen; 77–122 added after the reviews, 2026-12-11; 123–135 added from the administrator's decisions, 2026-12-12, last read at 10:54 and mapped in [EXPERIENCE.md#requirement-map](EXPERIENCE.md#requirement-map)). Architecture: the [spine](../../../arch-spine-pointsman/arch-spine-pointsman.md) (AD-2, AD-3, AD-4, AD-5, AD-11, AD-14, AD-15, AD-20) and Winston's draft [contract](../arch-epic-first-switch/contract.yaml) (keys, validation codes, routes). Winston's prose [technical design](../arch-epic-first-switch/arch-epic-first-switch.md) (AD-21 to AD-33) appeared during this run and was read before closing.
- No initiative `ux-system` and no corporate design system exist. This epic therefore writes a small standalone [DESIGN.md](DESIGN.md): system fonts, one accent, status colours, touch-sized controls. It is a seed for a later `ux-system`, not a brand.
- The behavioural contract is [EXPERIENCE.md](EXPERIENCE.md). This file is its summary and router.
- Hard constraints honoured: server-rendered askama + htmx, no SPA, no Node (AD-2); no external resource, CSP `default-src 'self'` (AD-3), which also rules out inline styles, inline scripts and `hx-on` handlers in templates; every string through Fluent in English and French (AD-4); PC or iPad Safari on the LAN, never a phone; the PDF preview must be readable; median triage ≤ 30 s.

## Update after the reviews

The administrator's decisions of 2026-12-11 after the [workflow review](../../../reviews/review-workflow-2026-12-11.md) and the [records review](../../../reviews/review-records-2026-12-11.md) are recorded in the [initiative Notes](../../../initiative-pointsman-v1.md#notes) and are settled. What they change on screen, all specified in [EXPERIENCE.md](EXPERIENCE.md):

- **Destination form** ([EXPERIENCE.md#destination-form](EXPERIENCE.md#destination-form)): "What happens to files here" (takes / stays / not known, default not known); "Pointsman may remove its own unchanged copies here without asking" (off by default); name collision (add a number / do not deliver); marker in the folder or the folder above, with the resolved path shown; staging folder warned when inside its destination; plain help under every field, naming no product (INV-11).
- **Document conditions** in the queue view ([EXPERIENCE.md#document-conditions](EXPERIENCE.md#document-conditions)): partly delivered (delivered and missing copies; the same entry delivers only the missing copies in one tap; another entry asks first, with a leave-or-remove choice per delivered copy, "Leave it" preselected), held duplicate (earlier routing shown and linked, "Route anyway"; no discard exit in E02), open on another screen (read-only, "until hh:mm"; arises from E06), held after a restore ("Verify before routing"). A possibly incomplete file stays in the input (E02-REQ-99) and shows only as a count on the overview.
- **Configurator Settings** ([EXPERIENCE.md#settings](EXPERIENCE.md#settings)): free-space floor and nightly snapshot (Winston's `[store]`, `[snapshot]`); inputs gain "check that files are complete" and "delete again a file that comes back". One condition panel at the top of the entry column, with a precedence rule; plain queued documents still route in one tap.
- **Copies left downstream** ([EXPERIENCE.md#removing-a-copy-left-downstream](EXPERIENCE.md#removing-a-copy-left-downstream)): the failure banner lists each copy that stays and why; "may already have been taken" for "keeps" and "not known"; removal by a person through an inline confirmation, only for unchanged copies.
- **Wording:** "routed" is "delivered and verified", never "accepted"; the success banner and Recent routings say so.
- **Queue overview** ([EXPERIENCE.md#queue-overview](EXPERIENCE.md#queue-overview)): oldest document age per queue; held and partly delivered counts; input status with counts of files present but not taken by reason; low free space; a routing running too long.
- **Reserved for later epics** ([EXPERIENCE.md#reserved-for-later-epics](EXPERIENCE.md#reserved-for-later-epics)): trash (administrator only, confirmed, an entry), per-queue access rights, incidents including "copy not taken after delay", security events, journal export; since 2026-12-12 also alert emails and the digest (E10 "Alerts").

## Update after the administrator's decisions (2026-12-12)

The administrator accepted every joint recommendation ([epic Notes](../epic-first-switch.md#notes), [initiative Notes](../../../initiative-pointsman-v1.md#notes)). What changes in this UX:

- **Kept, no longer pending:** "The application also looks into subfolders" (`watches_subfolders`), the Advanced block (file mode, file group, time limit per copy) and the "Do not deliver" collision option (`on_name_taken = "refuse"`) (E02-OQ-29). As the decision calls them advanced settings (E02-REQ-132), all five now sit in the closed Advanced disclosure of the [destination form](EXPERIENCE.md#destination-form), which opens by itself when one differs from its default or carries an error; the top of the form keeps folder, consumer behaviour, removal, marker and staging. The "pending" tags are gone from the spine and from [review-states.html](mockups/review-states.html).
- **Q-13:** the success banner stays until the next action; no timer.
- **Q-15:** another entry on a partly delivered document asks a choice per copy, "Leave it" preselected, in one confirmation (E02-OQ-23 a).
- **Q-16:** "same entry" compares by destination (E02-OQ-23 c).
- **Q-17:** no discard exit for a held duplicate in E02; it waits until a person confirms (E02-OQ-24). No "take it anyway" for a possibly incomplete file (E02-OQ-25).
- **Q-20:** minimum free space 1 GiB: warning under 2 GiB, intake paused under 1 GiB (E02-OQ-26). Other defaults: 5 minutes per copy, 7-day reappearance window, snapshot at 02:30.
- **Q-21:** allowing removal on a destination that does not take files warns, never refuses; confirmed removal of a copy left downstream is in E02 (E02-OQ-21).
- **Q-22:** kept (see the first point).
- **Q-23:** the journal export is built in E06.
- **Alerts:** alert emails and the digest move to a new epic E10 "Alerts"; the digest carries no age of waiting documents (INV-14). Per-queue rights, security events and the journal export stay in E06.
- **New mockup state:** "Already there" (copy line `routing-copy-already-there`, E02-REQ-91) in [review-states.html](mockups/review-states.html), with the snapshot-failed notice shown on a queue page as on every page (E02-REQ-101).
- **Story order:** S4, S2, S5, S6, S3, S1 (E02-OQ-27, E02-OQ-28). The requirement map follows John's slice map 1.4.0: the shared validator rows now read "S4, S1".
- **New requirements E02-REQ-123 to E02-REQ-135** (John, 2026-12-12) are mapped; E02-REQ-132 (advanced destination settings) moves "also looks into subfolders" and the collision choice into the Advanced disclosure, beside file mode, group and time limit per copy.
- **For John:** his PRD's alignment table still shows this UX's earlier position on another entry ("One confirmation 'Route anyway'", Q-15); this UX now follows E02-REQ-126.

## Screens and IA

Full inventory: [EXPERIENCE.md#information-architecture](EXPERIENCE.md#information-architecture).

| Surface | Reached from | Purpose | Covers |
| --- | --- | --- | --- |
| [Queue view](EXPERIENCE.md#queue-view) | Nav bar queue link, `/` | One document, its preview, the entries; one tap routes | E02-REQ-32 to E02-REQ-42, E02-REQ-64, E02-REQ-69 to E02-REQ-71 |
| [Document conditions](EXPERIENCE.md#document-conditions) | Queue view, condition panel | Partly delivered, held duplicate, open on another screen, held after a restore | E02-REQ-88 to E02-REQ-97, E02-REQ-103 |
| [Queue overview](EXPERIENCE.md#queue-overview) | `/`, nav bar product name | Queues with counts and oldest age; input status; free space; running routing; snapshot failure | E02-REQ-32, E02-REQ-99, E02-REQ-101, E02-REQ-105 to E02-REQ-107, E02-REQ-110, E02-REQ-115 |
| [Routing result and refusal](EXPERIENCE.md#routing-result-and-refusal) | After an entry tap | Done, refused, failed, routed elsewhere; per destination | E02-REQ-38, E02-REQ-41, E02-REQ-72, E02-REQ-45, E02-REQ-52 |
| [Configurator](EXPERIENCE.md#configurator) | Nav bar "Configuration" | Destinations (with [the destination form](EXPERIENCE.md#destination-form)), queues, inputs, entries and routes; each save is a revision | E02-REQ-02 to E02-REQ-12, E02-REQ-17, E02-REQ-19 to E02-REQ-21, E02-REQ-60 to E02-REQ-63, E02-REQ-74 |
| [Import and export](EXPERIENCE.md#import-and-export) | Configurator section | Two-step import with line errors; export of the active revision | E02-REQ-13 to E02-REQ-16, E02-REQ-73 |
| [First run](EXPERIENCE.md#first-run) | Any URL on an empty database | Configurator alone with a four-step checklist | E02-REQ-01 |
| [Recent routings](EXPERIENCE.md#recent-routings) | Nav bar | Read-only list (E02-OQ-8 accepted); target of "See the earlier routing" | E02-REQ-68 |
| Input status notice | `/`, queue view, configurator | Unavailable input, source kept | E02-REQ-30, E02-REQ-31 |

Non-UI requirements (intake, execution, journal, command-line import) belong to Winston's architecture and the stories S1–S4; the [requirement map](EXPERIENCE.md#requirement-map) lists them.

## Flows and journeys

Recorded in [EXPERIENCE.md#key-flows](EXPERIENCE.md#key-flows):

1. **A user routes a scanned invoice (UJ-1, E02-UJ-2).** Climax: one tap, "2 copies delivered and verified", next document already showing. Failure: destination missing, same document stays with the reason (UJ-4, E02-UJ-3).
2. **The administrator sets up Pointsman on an empty database (E02-UJ-1).** Checklist in dependency order: destination, queue, input, entry. Failure: a removed destination still used by a route is refused with a link to the step.
3. **The administrator adds a route (UJ-5).**
4. **Export, then import elsewhere (E02-UJ-4).** Failure: a duplicate id, listed with its line and the quoted TOML.
5. **A routing fails after one copy was taken, and is finished later (John's UJ-9).** Climax: one tap on the same entry delivers only the missing copy. Failure: another entry asks first, because the delivered copy stays.

The triage path is designed against the 30 s median: the queue view opens on the oldest document, routing takes one tap with no confirmation, and the next document arrives in the same response. Only documents with a condition (held, or partly delivered routed with another entry) cost a second tap.

## States and edge cases

Matrix: [EXPERIENCE.md#state-patterns](EXPERIENCE.md#state-patterns). Highlights:

- Refused (INV-5) and failed (INV-1) keep the same document on screen with the entries enabled again; done advances to the next document.
- Each refusal reason from the contract (missing, marker missing, not writable, not a folder, staging unusable) has its own sentence.
- Routing longer than 30 s: a pending banner that polls, entries stay disabled.
- Two screens on the same document: "routed from another screen", next document.
- Empty queue: a quiet-period hint and a 10 s poll.
- Server unreachable: a danger notice; nothing is assumed routed.
- Invalid active configuration: a warning on every page.
- Stale configurator form, field errors with a summary, missing folder as a warning, import errors per line.
- Failed with copies left downstream: each copy and why it stays; the document becomes partly delivered; "Remove this copy…" with an inline confirmation where removal needs a person.
- Document conditions: partly delivered, held duplicate, open on another screen (read-only, from E06), held after a restore; one condition panel, precedence in the spine.
- Overview and every page: files present but not taken (counts by reason, possibly incomplete among them), low free space and intake paused, a stalled executor, a failed snapshot, documents held after a restore.
- Permission denied and offline: not applicable in E02 (one implicit actor, LAN only). E06 owns login and the error page.

Keyframes for routing in place: `K0 document shown` → `K1 pending, entries disabled` → `K2a success + next document` or `K2b danger + same document`.

## Component and visual deltas

Visual specs in [DESIGN.md#components](DESIGN.md#components); behaviour in [EXPERIENCE.md#component-patterns](EXPERIENCE.md#component-patterns). New components: nav bar with reserved slots, entry button (label + one-line description, 44px minimum), preview frame with "Open in new tab" or "Download", result banner (success, danger, pending), notice, field error with error summary, route step row (move up, move down, remove; fixed final "Release the original"), first-run checklist, TOML code excerpt. Added after the reviews: condition panel (warning, never red: the document waits, it is not broken), inline confirmation (never a modal), condition badge, consumer tag, nav attention dot, danger notice.

## Microcopy and accessibility

- Voice: plain, short, factual; say what happened and what to do; use configured labels. Do/Don't in [EXPERIENCE.md#voice-and-tone](EXPERIENCE.md#voice-and-tone).
- English and French text for every new string, with Fluent keys aligned to the contract's `config-<code>` rule: [EXPERIENCE.md#microcopy](EXPERIENCE.md#microcopy) and, for the review update, [Microcopy added after the reviews](EXPERIENCE.md#microcopy-added-after-the-reviews-2026-12-11).
- Help texts describe what a receiving application does in generic words and never name a product (INV-11); configured labels show as written.
- Floor (no formal WCAG target): labels on every field, error summary that takes focus, `aria-live` result banner, status by icon and words, 4.5:1 text contrast, `lang` matches the language: [EXPERIENCE.md#accessibility-floor](EXPERIENCE.md#accessibility-floor).

## Mockups and visual references

All files are self-contained (inline CSS and JS, no external request), with a state switcher and a device switch. They accept a deep link such as `#state=refused&dev=ipadp&lang=fr`. The spines win on conflict.

| File | Shows | Linked from |
| --- | --- | --- |
| [mockups/queue-view.html](mockups/queue-view.html) | Queue view on PC, iPad landscape and portrait, English and French; states: document, routing, done, refused, failed, routed elsewhere, reopened after refusal, no preview, no entries, document list, empty queue, server unreachable, invalid configuration | [EXPERIENCE.md#queue-view](EXPERIENCE.md#queue-view), [#routing-result-and-refusal](EXPERIENCE.md#routing-result-and-refusal) |
| [mockups/configurator.html](mockups/configurator.html) | Configurator on PC and iPad portrait, English; states: entries list, entry form, entry form with errors, destination with missing folder and staging field, saved, stale form, import and export, import errors, valid import, first run, first run done. Its destination form predates the reviews: [review-states.html](mockups/review-states.html) wins | [EXPERIENCE.md#configurator](EXPERIENCE.md#configurator), [#import-and-export](EXPERIENCE.md#import-and-export), [#first-run](EXPERIENCE.md#first-run) |
| [mockups/review-states.html](mockups/review-states.html) | The 2026-12-11 review update on PC and iPad portrait, English and French, with "Show keys" to display each Fluent key; states: overview (oldest age, held and partly delivered counts, input status, low space, snapshot failed), failed with a copy left, remove a copy, partly delivered, other entry chosen, held duplicate and its confirmation, open on another screen, held after restore, already there (with the snapshot-failed notice), Settings, destination form (Advanced holds "also looks into subfolders", the collision choice, file mode and group, and the time limit per copy, kept by E02-OQ-29), destination warnings | [EXPERIENCE.md#document-conditions](EXPERIENCE.md#document-conditions), [#queue-overview](EXPERIENCE.md#queue-overview), [#destination-form](EXPERIENCE.md#destination-form) |

The mockups use inline CSS and JS only because they are standalone files; the real templates may not (AD-3).

## System impact and deferred

- **Upstream adoption:** [DESIGN.md](DESIGN.md) tokens and the nav bar, entry button, result banner and notice components should move to an initiative `ux-system` when one is created (owner: Sally with Sofia; trigger: E03 adds the history and incident screens).
- **Room left, not built:** History with undo (E03, same `/history` URL), the full held state and incidents (E03; E02 has the minimal guard), trash as an administrator-only entry with confirmation (E03), per-queue access rights, security events and the journal export (E06), alert emails and the content-free digest without age (E10 "Alerts"), "expect the file to be taken within" on "takes" destinations (E03/E06), nested queues and option lists with search, recents and refresh (E04, inside the entry column), dry run, revision history and rollback (E05, "History" slot in the configurator header), login, user menu, language choice, error page and incidents (E06, reserved nav slots), retention settings with the shortening confirmation and the retention floors kept on 2026-12-12 (E03, AD-5, RM-M2).
- **Deferred polish:** dark mode; keyboard digit shortcuts for entries (Q-10); creating a destination from inside the route editor (Q-11); a folder picker below `/nas/` (Q-12); a diff of the import against the active revision (E05).

## Alignment with the epic PRD and architecture

John's epic PRD (draft 1.2.0) and Winston's technical design and contract (drafts) were read on 2026-12-11, the last time at 21:59. This spine follows what they settled:

- **From Winston:** per-object saves, each a whole revision, with `base_revision` and `revision.stale` (AD-23); empty and partial configurations are valid (AD-22); dependency order destination, queue, input, entry (AD-21); ids read-only after the first save (AD-23); exactly one release, last, and each destination once per route (contract `route_rule`); human revision `number` and the export file name (AD-25); two-step import (AD-23); "loop" means a path that feeds copies back (AD-24); input status from `intake::status()` (AD-26); intake and routing pause on an invalid configuration (AD-28); 30 s wait, then a polling pending fragment, preview allowlist, no inline style, script or `hx-on` (AD-30); claim renewal every 60 s, skip deletes the claim (AD-32); validation keys `config-<code>`, with configurator labels moved to `configurator-*` to avoid collisions.
- **From John:** requirement ids E02-REQ-01 to E02-REQ-76 (frozen) and stories S1–S4 ([requirement map](EXPERIENCE.md#requirement-map)); same document kept after a refusal (E02-REQ-72); skip and any-document list (E02-REQ-70, E02-REQ-71); recent routings as a conditional page (E02-REQ-68).

### Points to agree with John (epic PRD)

1. **Settled — John froze E02-REQ-01 to E02-REQ-76.** *Earlier issue:* **Requirement ids moved during this run.** John renumbered E02-REQ-13 to E02-REQ-73 between two reads; Winston's design still cites the earlier numbers (for example "E02-REQ-73" for recent routings, now E02-REQ-68; "E02-REQ-17" for the stale save, now E02-REQ-60). *Position:* freeze the numbering now, and have Winston and this spine re-cite once. *Why:* stories S1–S4 will cite these ids; two numberings in three documents produce wrong tests.
2. **Settled — John rewrote E02-UJ-1 in dependency order and moved the typo to E02-UJ-4.** *Earlier issue:* **E02-UJ-1 narrative against the per-object configurator.** In the PRD the administrator adds the input before its queue, makes one save, and a typo `kesh-famile` is refused. In the configurator an input cannot name a queue that does not exist yet, each object save is a revision, and the route editor uses a select, so that typo cannot happen there. *Position:* rewrite E02-UJ-1 in dependency order with one save per object; move the typo to the import journey (E02-UJ-4) or use a removed destination. *Why:* the journey must match what S1 builds, or the acceptance tests contradict the screens.
3. **Recent routings (E02-REQ-68, E02-OQ-8).** *Position:* keep a minimal read-only list at `/history`, labelled "Recent routings", which E03 extends with undo on the same page. *Why:* the success banner goes at the next action; without a list a person cannot check what happened to a document routed a minute ago, and the "journal with its actor" check needs a view. If the administrator drops it, the nav slot stays reserved for E03.
4. **Settled — E02-REQ-69 is now "open or download".** *Earlier issue:* **"Open in a new tab" for every document (E02-REQ-69).** Winston serves types outside the preview allowlist as attachments, so a new tab downloads them. *Position:* the control reads "Open in new tab" for previewable types and "Download" for the others; E02-REQ-69 says "open or download". *Why:* a button that says "open" and downloads breaks trust.
5. **No confirmation before routing, although E02 has no undo (Q-1).** *Position:* one tap routes. *Why:* "one choice" and the 30 s median; a confirmation doubles the taps on every document to guard a rare slip that E03's undo fixes, and routings before E06 are trials.
6. **TIFF and HEIC previews (E02-OQ-13).** *Position:* keep Winston's allowlist (PDF, JPEG, PNG, GIF, WebP); other types show "No preview" and "Download". *Why:* iPad Safari renders HEIC and TIFF but desktop browsers do not, and Winston names a security reason for serving fewer types inline.
7. **UI language before E06 (Q-5).** The PRD puts the language choice in E06; AD-4 ships French strings from E01; neither says which language shows before E06. *Position:* follow the browser's `Accept-Language`, English as fallback. *Why:* French speakers get French with no new screen. Needs Winston too (no route or rule covers it).
8. **Folder picker scope (Q-12).** Winston made John the owner of scope and proposed `GET /config/folders?path=`. *Position:* not required for E02; the text field plus the missing-folder warning is enough; add the picker if the first trial on the iPad shows typing paths is a problem. *Why:* it adds a listing route and a security surface for a setting changed rarely.
9. **Shared open questions:** E02-OQ-3 (iPad whole PDF, Q-2), E02-OQ-6 (missing path warns, Q-4), E02-OQ-12 (ids frozen, Q-7), E02-OQ-15 (entry order, Q-8), E02-OQ-16 (unreadable file, Q-9). This spine designs the proposed answer for each; only copy changes if the administrator decides otherwise.
10. **Observation, not a UX point:** the epic PRD's journeys name the administrator by first name; the repository policy keeps personal information out of committed files. "The administrator" would avoid it.

### Points to agree with Winston (architecture)

1. **Client-side pending state.** AD-30 sets the 30 s server wait. *Position:* the pending banner and the disabled entries appear on the client at once (htmx request indicator, CSS in `assets/css`), before the server answers. *Why:* a silent wait after a tap reads as a crash, and a second tap would submit a second routing (E02-REQ-55 would only queue it).
2. **htmx indicator style under the CSP.** AD-30 assumes from memory that htmx 4 injects a style that must be switched off. *Position:* agreed; S2 verifies it in the browser console with the real CSP header. *Why:* a CSP violation fails silently for the user.
3. **Unreadable stored file.** Winston answers `/documents/{id}/file` with 500. *Position:* the queue view checks the stored file when it renders and shows `queue-file-unreadable` instead of framing a 500 page. *Why:* an iframe showing a raw browser error page looks like a crash of Pointsman.
4. **Last refusal on a reopened document.** Winston confirms the data exists. *Position:* the queue view, not only the document list fragment, receives the time and reason code of the last refused or failed routing. *Why:* the person who reopens the document must see why it is still there.
5. **Refusal and failure messages per code.** Adopted by Winston. Keys now follow the contract codes: `routing-refused-<code>` (missing, marker-missing, not-writable, not-a-directory, staging-unusable) and `routing-failed-<code>` (io-error, verify-mismatch, name-exhausted, source-unreadable), plus `routing-failed-copy-left-missing`, `-changed` and `-io-error` for a copy Pointsman could not remove. This replaces the spine's example key `routing-refused-missing-destination`. Settled in the contract's `routing_outcomes`, and `path.loop` now covers both directions.
6. **Language before E06 (Q-5)**, shared with John: needs a rule in `i18n` or `web`.
7. **Ids re-cited.** Winston's design cites the earlier E02-REQ numbering (see John point 1). *Dependency:* re-cite after John freezes the ids.

### Points from the review update (2026-12-11)

Read last at 22:48: John's epic PRD (22:48; E02-REQ-77 to E02-REQ-122, E02-OQ-21 to E02-OQ-29, stories S1–S6) and Winston's contract (22:39) and technical design (22:44, "Points to agree with John and Sally", which answers Q-14 to Q-23 and lists the keys this spine now carries). The three now agree on: consumer behaviour per destination, default `unknown`; deletion off by default, warned (not refused) on a destination that keeps files or is unknown; confirmed removal of an unchanged copy; partly delivered with "missing copies only" for the same entry; held with reasons duplicate and restored, confirmed before routing; "routed" worded as delivered and verified; the overview with oldest age, files not taken by reason, free space; possibly incomplete files left in the input. Winston's contract already uses this spine's keys.

**Points to agree with Winston**

1. **Another entry on a partly delivered document.** *Winston:* a decision per present copy (`copy.<copy_id>` = `leave|remove`), else `copy_undecided` (spine AD-35); he maps a single "Route anyway" to `leave` for each copy. *Position:* adopted, with "Leave it" preselected inside the single inline confirmation. Agreed.
2. **`/` with one queue.** *Winston:* redirect only "when nothing needs attention". *Position:* adopted; earlier drafts of this spine always redirected.
3. **Copy line "already there".** *Position:* add `already_present` to the contract's `copy_line` with key `routing-copy-already-there` (E02-REQ-91). *Why:* the Details list must say the file was already there and was never removed.
4. **Snapshot failure and restore notices.** *Position:* the overview and every page read the last `snapshot.failed` and `system.restored` to show `snapshot-failed` and `restore-held-notice`; the contract names no Fluent key for them yet. *Why:* E02-REQ-101 and E02-REQ-103.
5. **Running routing age on the overview** (`overview-routing-running`) and the stalled notice (`routing-running-long`) read the `health` data; the contract lists them only for `/health`. *Position:* expose them to the overview view model too.
6. **Settled 2026-12-12 — fields beyond John's requirements kept.** `watches_subfolders` and the Advanced block (`file_mode`, `file_group`, `copy_timeout`) are in the contract and designed; the administrator kept them (E02-OQ-29).
7. **Precedence of conditions.** *Position:* the queue view model gives one condition (open elsewhere, then restored, duplicate, partly delivered) and lists the rest in Details.

**Points to agree with John**

1. **Confirm and route in one request.** John's E02-REQ-95 says "route only after the person confirms"; Winston's `confirm_hold` does it in the route POST. *Position:* two taps for a held document. No disagreement left, only to confirm in the acceptance tests.
2. **Settled 2026-12-12 — E02-OQ-23 (a), another entry.** The merged design: a choice per copy, "Leave it" preselected, one confirmation.
3. **Settled 2026-12-12 — E02-OQ-21, removal setting on "keeps".** Warn, never refuse; confirmed removal is in E02.
4. **Settled 2026-12-12 — E02-OQ-24, discard of a held duplicate.** No discard exit in E02; the document waits until a person confirms, and skip moves past it.
5. **Settled 2026-12-12 — E02-OQ-22, "trials" answers.** Both answers hold. One tap with no confirmation (E02-OQ-19) still holds for plain queued documents in this design; holds and partly delivered documents now carry their own confirmations, which answers most of the risk the question raises.
6. **Settings snapshot-off warning.** Not in his requirements. *Position:* keep the warning; it is a message, not a rule.
7. **Possibly incomplete.** His journey E02-UJ-5 alternate still says Pointsman "holds it as possibly incomplete, and the person checks every page before confirming", while E02-REQ-99 and his rules table leave the file in the input. *Position:* follow E02-REQ-99; the journey sentence should be aligned.
8. **Settled 2026-12-12 — "Same entry" (E02-REQ-90, E02-OQ-23 c).** By destination, as Winston answers: any entry whose route covers every destination holding a delivered copy delivers only the missing copies, one tap. *Why:* robust to a configuration change between the two routings; the same entry is a special case.
9. **Snapshot failure notice on every page** follows E02-REQ-101 ("shown until a later snapshot succeeds"); Winston's spine says "on the overview". *Position:* every page, as John requires.

## Open questions

| ID | Question | Owner | Needed by | Status |
| --- | --- | --- | --- | --- |
| **Q-1 — Confirm before routing** | Does E02, which has no undo, need a confirmation before routing? | — | — | Settled: no (E02-OQ-19 accepted). Holds and partly delivered documents with another entry still confirm |
| **Q-2 — iPad whole PDF** | Does iPad Safari show every page of a PDF in the preview frame? | — | — | Settled: yes (epic Notes, E02-OQ-3); "Open in new tab" stays |
| **Q-3 — Remove in E02** | Is "Remove" in the E02 configurator? | — | — | Settled: E02-REQ-02 and the contract `remove` route |
| **Q-4 — Missing path** | Warning or error when a folder does not exist at save time? | — | — | Settled: warning (E02-OQ-6 accepted) |
| **Q-5 — Language before E06** | Browser `Accept-Language` with English fallback until E06? | — | — | Settled (E02-OQ-20 accepted; contract `web.language`) |
| **Q-6 — Release step** | Is release a fixed last step? | — | — | Settled: contract `route_rule` |
| **Q-7 — Ids frozen** | Ids read-only after the first save? | — | — | Settled (E02-OQ-12 accepted) |
| **Q-8 — Entry order** | Configuration order with move up and down? | — | — | Settled (epic Notes, E02-OQ-15) |
| **Q-9 — Unreadable file** | What does the queue view show when a stored file cannot be read? | — | — | Settled (E02-OQ-16 accepted) |
| **Q-10 — Keyboard shortcuts** | Digit keys 1–9 to choose an entry on the PC? | Administrator | After first real use | Deferred, not in E02 |
| **Q-11 — New destination from a route** | Create a destination from inside the route editor? | Administrator | E05 | Deferred, not in E02 |
| **Q-12 — Folder picker** | A "Browse…" picker below `/nas/` for paths? | — | — | Settled: not in E02 (E02-OQ-17 accepted) |
| **Q-13 — Banner duration** | Does the success banner stay 10 s, or until the next routing only? | — | — | Settled 2026-12-12: until the next action, no timer |
| **Q-14 — Confirmed removal of a copy** | Does E02 let a person remove a copy left downstream after an inline confirmation? | — | — | Settled 2026-12-12: yes (E02-REQ-80, E02-OQ-21) |
| **Q-15 — Another entry on a partly delivered document** | Single confirmation or a decision per copy? | — | — | Settled 2026-12-12: a choice per copy, "Leave it" preselected, one confirmation (E02-OQ-23 a) |
| **Q-16 — "Same entry"** | Same entry id, or any entry covering the delivered destinations? | — | — | Settled 2026-12-12: by destination, any covering entry (E02-OQ-23 c) |
| **Q-17 — Discard a held duplicate** | Is there a discard exit in E02? | — | — | Settled 2026-12-12: no discard exit in E02 (E02-OQ-24) |
| **Q-18 — Possibly incomplete: held or left** | Taken and held, or left in the input? | — | — | Settled in requirements: left in the input (E02-REQ-99); no "take it anyway" (E02-OQ-25, 2026-12-12) |
| **Q-19 — Claims per screen** | Can "open on another screen" arise before E06? | — | — | Settled by the contract: no (claims per actor); designed for E06 |
| **Q-20 — Free-space thresholds** | Warning and pause thresholds | — | — | Settled 2026-12-12: 1 GiB minimum; warning under 2 GiB, intake paused under 1 GiB (E02-OQ-26) |
| **Q-21 — Removal setting on "keeps"** | Refused or warned? | — | — | Settled 2026-12-12: a warning, never a refusal (E02-OQ-21; contract `allow_delete.not_takes`) |
| **Q-22 — "Watches subfolders"** | Setting that turns the staging warning into an error | — | — | Settled 2026-12-12: kept (E02-OQ-29) |
| **Q-23 — Journal export epic** | Which epic builds the journal export? | — | — | Settled 2026-12-12: E06 (initiative OQ-15) |
| **Q-24 — Long routing threshold** | When is a routing too long? | — | — | Settled by the contract: alarm time 2 × the sum of `copy_timeout` plus 60 s; values in John's E02-OQ-26 |

Since 2026-12-12 only Q-10 and Q-11 remain, both deferred beyond E02; no question blocks any story.

## Assumptions

- Held and partly delivered documents keep their intake order in the queue.
- Turning the nightly snapshot off only warns.
- Confirming a hold and routing happen in one request after the entry tap (two taps for a held document).
- Files present but not taken show as counts on the overview; their names only in the configurator's input detail.
- The DESIGN.md tokens are this epic's proposal; no brand input exists and the administrator has not seen them.
- French microcopy is this spine's proposal; the stories may refine wording, not meaning.
