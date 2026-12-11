---
title: "E02: First switch — Epic UX"
template: ux-epic
label: "Epic UX Design"
version: 1.1.0
status: draft
created: "2026-12-11"
updated: "2026-12-11"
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
---

# E02: First switch — Epic UX

## Table of Contents

- [Context and inherited system](#context-and-inherited-system) — what this UX inherits, and why a local DESIGN.md exists
- [Screens and IA](#screens-and-ia) — queue view, routing result, configurator, import and export, first run
- [Flows and journeys](#flows-and-journeys) — four flows, with failure branches
- [States and edge cases](#states-and-edge-cases) — refused, failed, empty, unreachable, stale, invalid
- [Component and visual deltas](#component-and-visual-deltas) — entry button, result banner, route editor
- [Microcopy and accessibility](#microcopy-and-accessibility) — EN and FR copy, floor
- [Mockups and visual references](#mockups-and-visual-references) — two interactive HTML mockups
- [System impact and deferred](#system-impact-and-deferred) — tokens to adopt upstream, room left for E03–E06
- [Alignment with the epic PRD and architecture](#alignment-with-the-epic-prd-and-architecture) — points to agree with John and Winston
- [Open questions](#open-questions) — Q-1 to Q-13, owners
- [Assumptions](#assumptions) — proposals not confirmed

## Context and inherited system

- Epic ticket: [E02: First switch](../epic-first-switch.md). Requirements: John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md), draft, E02-REQ-01 to E02-REQ-76 (frozen). Architecture: the [spine](../../../arch-spine-pointsman/arch-spine-pointsman.md) (AD-2, AD-3, AD-4, AD-5, AD-11, AD-14, AD-15, AD-20) and Winston's draft [contract](../arch-epic-first-switch/contract.yaml) (keys, validation codes, routes). Winston's prose [technical design](../arch-epic-first-switch/arch-epic-first-switch.md) (AD-21 to AD-33) appeared during this run and was read before closing.
- No initiative `ux-system` and no corporate design system exist. This epic therefore writes a small standalone [DESIGN.md](DESIGN.md): system fonts, one accent, status colours, touch-sized controls. It is a seed for a later `ux-system`, not a brand.
- The behavioural contract is [EXPERIENCE.md](EXPERIENCE.md). This file is its summary and router.
- Hard constraints honoured: server-rendered askama + htmx, no SPA, no Node (AD-2); no external resource, CSP `default-src 'self'` (AD-3), which also rules out inline styles, inline scripts and `hx-on` handlers in templates; every string through Fluent in English and French (AD-4); PC or iPad Safari on the LAN, never a phone; the PDF preview must be readable; median triage ≤ 30 s.

## Screens and IA

Full inventory: [EXPERIENCE.md#information-architecture](EXPERIENCE.md#information-architecture).

| Surface | Reached from | Purpose | Covers |
| --- | --- | --- | --- |
| [Queue view](EXPERIENCE.md#queue-view) | Nav bar queue link, `/` | One document, its preview, the entries; one tap routes | E02-REQ-32 to E02-REQ-42, E02-REQ-64, E02-REQ-69 to E02-REQ-71 |
| [Routing result and refusal](EXPERIENCE.md#routing-result-and-refusal) | After an entry tap | Done, refused, failed, routed elsewhere; per destination | E02-REQ-38, E02-REQ-41, E02-REQ-72, E02-REQ-45, E02-REQ-52 |
| [Configurator](EXPERIENCE.md#configurator) | Nav bar "Configuration" | Destinations, queues, inputs, entries and routes; each save is a revision | E02-REQ-02 to E02-REQ-12, E02-REQ-17, E02-REQ-19 to E02-REQ-21, E02-REQ-60 to E02-REQ-63 |
| [Import and export](EXPERIENCE.md#import-and-export) | Configurator section | Two-step import with line errors; export of the active revision | E02-REQ-13 to E02-REQ-16, E02-REQ-73 |
| [First run](EXPERIENCE.md#first-run) | Any URL on an empty database | Configurator alone with a four-step checklist | E02-REQ-01 |
| [Recent routings](EXPERIENCE.md#recent-routings-conditional) (conditional) | Nav bar | Read-only list; only if E02-REQ-68 stays | E02-REQ-68 |
| Input status notice | `/`, queue view, configurator | Unavailable input, source kept | E02-REQ-30, E02-REQ-31 |

Non-UI requirements (intake, execution, journal, command-line import) belong to Winston's architecture and the stories S1–S4; the [requirement map](EXPERIENCE.md#requirement-map) lists them.

## Flows and journeys

Recorded in [EXPERIENCE.md#key-flows](EXPERIENCE.md#key-flows):

1. **A user routes a scanned invoice (UJ-1, E02-UJ-2).** Climax: one tap, "2 copies verified", next document already showing. Failure: destination missing, same document stays with the reason (UJ-4, E02-UJ-3).
2. **The administrator sets up Pointsman on an empty database (E02-UJ-1).** Checklist in dependency order: destination, queue, input, entry. Failure: a removed destination still used by a route is refused with a link to the step.
3. **The administrator adds a route (UJ-5).**
4. **Export, then import elsewhere (E02-UJ-4).** Failure: a duplicate id, listed with its line and the quoted TOML.

The triage path is designed against the 30 s median: the queue view opens on the oldest document, routing takes one tap with no confirmation, and the next document arrives in the same response.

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
- Permission denied and offline: not applicable in E02 (one implicit actor, LAN only). E06 owns login and the error page.

Keyframes for routing in place: `K0 document shown` → `K1 pending, entries disabled` → `K2a success + next document` or `K2b danger + same document`.

## Component and visual deltas

Visual specs in [DESIGN.md#components](DESIGN.md#components); behaviour in [EXPERIENCE.md#component-patterns](EXPERIENCE.md#component-patterns). New components: nav bar with reserved slots, entry button (label + one-line description, 44px minimum), preview frame with "Open in new tab" or "Download", result banner (success, danger, pending), notice, field error with error summary, route step row (move up, move down, remove; fixed final "Release the original"), first-run checklist, TOML code excerpt.

## Microcopy and accessibility

- Voice: plain, short, factual; say what happened and what to do; use configured labels. Do/Don't in [EXPERIENCE.md#voice-and-tone](EXPERIENCE.md#voice-and-tone).
- English and French text for every new string, with Fluent keys aligned to the contract's `config-<code>` rule: [EXPERIENCE.md#microcopy](EXPERIENCE.md#microcopy).
- Floor (no formal WCAG target): labels on every field, error summary that takes focus, `aria-live` result banner, status by icon and words, 4.5:1 text contrast, `lang` matches the language: [EXPERIENCE.md#accessibility-floor](EXPERIENCE.md#accessibility-floor).

## Mockups and visual references

Both files are self-contained (inline CSS and JS, no external request), with a state switcher and a device switch. They accept a deep link such as `#state=refused&dev=ipadp&lang=fr`. The spines win on conflict.

| File | Shows | Linked from |
| --- | --- | --- |
| [mockups/queue-view.html](mockups/queue-view.html) | Queue view on PC, iPad landscape and portrait, English and French; states: document, routing, done, refused, failed, routed elsewhere, reopened after refusal, no preview, no entries, document list, empty queue, server unreachable, invalid configuration | [EXPERIENCE.md#queue-view](EXPERIENCE.md#queue-view), [#routing-result-and-refusal](EXPERIENCE.md#routing-result-and-refusal) |
| [mockups/configurator.html](mockups/configurator.html) | Configurator on PC and iPad portrait, English; states: entries list, entry form, entry form with errors, destination with missing folder and staging field, saved, stale form, import and export, import errors, valid import, first run, first run done | [EXPERIENCE.md#configurator](EXPERIENCE.md#configurator), [#import-and-export](EXPERIENCE.md#import-and-export), [#first-run](EXPERIENCE.md#first-run) |

The mockups use inline CSS and JS only because they are standalone files; the real templates may not (AD-3).

## System impact and deferred

- **Upstream adoption:** [DESIGN.md](DESIGN.md) tokens and the nav bar, entry button, result banner and notice components should move to an initiative `ux-system` when one is created (owner: Sally with Sofia; trigger: E03 adds the history and incident screens).
- **Room left, not built:** History with undo (E03, same `/history` URL), held-duplicate confirmation (E03), nested queues and option lists with search, recents and refresh (E04, inside the entry column), dry run, revision history and rollback (E05, "History" slot in the configurator header), login, user menu, language choice, error page and incidents (E06, reserved nav slots), retention settings with the shortening confirmation (E03, AD-5).
- **Deferred polish:** dark mode; keyboard digit shortcuts for entries (Q-10); creating a destination from inside the route editor (Q-11); a folder picker below `/nas/` (Q-12); a diff of the import against the active revision (E05).

## Alignment with the epic PRD and architecture

John's epic PRD (draft 1.2.0) and Winston's technical design and contract (drafts) were read on 2026-12-11, the last time at 21:59. This spine follows what they settled:

- **From Winston:** per-object saves, each a whole revision, with `base_revision` and `revision.stale` (AD-23); empty and partial configurations are valid (AD-22); dependency order destination, queue, input, entry (AD-21); ids read-only after the first save (AD-23); exactly one release, last, and each destination once per route (contract `route_rule`); human revision `number` and the export file name (AD-25); two-step import (AD-23); "loop" means a path that feeds copies back (AD-24); input status from `intake::status()` (AD-26); intake and routing pause on an invalid configuration (AD-28); 30 s wait, then a polling pending fragment, preview allowlist, no inline style, script or `hx-on` (AD-30); claim renewal every 60 s, skip deletes the claim (AD-32); validation keys `config-<code>`, with configurator labels moved to `configurator-*` to avoid collisions.
- **From John:** requirement ids E02-REQ-01 to E02-REQ-76 (frozen) and stories S1–S4 ([requirement map](EXPERIENCE.md#requirement-map)); same document kept after a refusal (E02-REQ-72); skip and any-document list (E02-REQ-70, E02-REQ-71); recent routings as a conditional page (E02-REQ-68).

### Points to agree with John (epic PRD)

1. **Settled — John froze E02-REQ-01 to E02-REQ-76.** *Earlier issue:* **Requirement ids moved during this run.** John renumbered E02-REQ-13 to E02-REQ-73 between two reads; Winston's design still cites the earlier numbers (for example "E02-REQ-73" for recent routings, now E02-REQ-68; "E02-REQ-17" for the stale save, now E02-REQ-60). *Position:* freeze the numbering now, and have Winston and this spine re-cite once. *Why:* stories S1–S4 will cite these ids; two numberings in three documents produce wrong tests.
2. **Settled — John rewrote E02-UJ-1 in dependency order and moved the typo to E02-UJ-4.** *Earlier issue:* **E02-UJ-1 narrative against the per-object configurator.** In the PRD the administrator adds the input before its queue, makes one save, and a typo `kesh-famile` is refused. In the configurator an input cannot name a queue that does not exist yet, each object save is a revision, and the route editor uses a select, so that typo cannot happen there. *Position:* rewrite E02-UJ-1 in dependency order with one save per object; move the typo to the import journey (E02-UJ-4) or use a removed destination. *Why:* the journey must match what S1 builds, or the acceptance tests contradict the screens.
3. **Recent routings (E02-REQ-68, E02-OQ-8).** *Position:* keep a minimal read-only list at `/history`, labelled "Recent routings", which E03 extends with undo on the same page. *Why:* the success banner goes after 10 s; without a list a person cannot check what happened to a document routed a minute ago, and the "journal with its actor" check needs a view. If the administrator drops it, the nav slot stays reserved for E03.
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

## Open questions

| ID | Question | Owner | Needed by | Status |
| --- | --- | --- | --- | --- |
| **Q-1 — Confirm before routing** | Does E02, which has no undo, need a confirmation before routing? Proposal: no | Administrator, with John | S3 | Open |
| **Q-2 — iPad whole PDF** | Does iPad Safari show every page of a PDF in the preview frame? "Open in new tab" is always present as the fallback | Administrator, on the NAS (E02-OQ-3) | S2 | Open |
| **Q-3 — Remove in E02** | Is "Remove" in the E02 configurator? | — | — | Settled: E02-REQ-02 and the contract `remove` route |
| **Q-4 — Missing path** | Warning or error when a folder does not exist at save time? | Administrator (E02-OQ-6) | S1 | Warning in PRD assumption and arch AD-24; administrator to confirm |
| **Q-5 — Language before E06** | Browser `Accept-Language` with English fallback until E06? | Winston, with John | S1 | Being adopted by Winston (reconciliation round, 2026-12-11) |
| **Q-6 — Release step** | Is release a fixed last step? | — | — | Settled: contract `route_rule`, arch Points with Sally |
| **Q-7 — Ids frozen** | Ids read-only after the first save? | Administrator, with Winston (E02-OQ-12) | S1 | Adopted by arch AD-23; open in the PRD |
| **Q-8 — Entry order** | Configuration order with move up and down? | Administrator, with Sally (E02-OQ-15) | S1 | Contract `move` route; open in the PRD |
| **Q-9 — Unreadable file** | What does the queue view show when a stored file cannot be read? | Winston, with Sally (E02-OQ-16) | S2 | Treatment accepted by arch; see Winston point 3 |
| **Q-10 — Keyboard shortcuts** | Digit keys 1–9 to choose an entry on the PC? | Administrator | After first real use | Deferred, not in E02 |
| **Q-11 — New destination from a route** | Create a destination from inside the route editor? | Administrator | E05 | Deferred, not in E02 |
| **Q-12 — Folder picker** | A "Browse…" picker below `/nas/` for paths? | John (scope), Winston (route) | S1 | Open; proposal: not in E02 |
| **Q-13 — Banner duration** | Does the success banner stay 10 s, or until the next routing only? | Administrator, at the first trial | S3 | Open |

None blocks the start of S1. Q-2 and Q-9 must be closed before S2 is accepted, Q-1 before S3.

## Assumptions

- The language follows `Accept-Language` until E06 (Q-5).
- The success banner stays until the next routing or 10 s (Q-13).
- Ids are frozen after the first save; entries are ordered with move up and down (Q-7, Q-8, following the draft architecture).
- The DESIGN.md tokens are this epic's proposal; no brand input exists and the administrator has not seen them.
- French microcopy is this spine's proposal; the stories may refine wording, not meaning.
