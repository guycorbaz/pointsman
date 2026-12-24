---
name: Pointsman — E02 First switch
status: final
created: "2026-12-11"
updated: "2026-12-24"
sources:
  - ../epic-first-switch.md
  - ../../../initiative-pointsman-v1.md
  - ../../../prd-pointsman/prd-pointsman.md
  - ../../../arch-spine-pointsman/arch-spine-pointsman.md
  - ../prd-epic-first-switch/prd-epic-first-switch.md
  - ../arch-epic-first-switch/contract.yaml
  - ../../../reviews/review-workflow-2026-12-11.md
  - ../../../reviews/review-records-2026-12-11.md
  - DESIGN.md
---

# Pointsman E02 — Experience spine

Screens, flows, states and copy for the [E02 First switch](../epic-first-switch.md) epic. Requirements are John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md) (E02-REQ-01 to E02-REQ-135; E02-REQ-01 to E02-REQ-76 frozen by John on 2026-12-11, E02-REQ-77 to E02-REQ-122 added the same day after the reviews, E02-REQ-123 to E02-REQ-135 added on 2026-12-12 from the administrator's decisions; ids are grouped by topic, not in numeric order); configuration keys, validation codes and web routes are Winston's [contract](../arch-epic-first-switch/contract.yaml) (draft). Winston's prose [technical design](../arch-epic-first-switch/arch-epic-first-switch.md) (AD-21 to AD-33) settles most points this spine raised. All were read on 2026-12-11 while still in draft; the [Requirement map](#requirement-map) ties this spine to them. Visual tokens: [DESIGN.md](DESIGN.md) (standalone, set by this epic). Mockups in [mockups/](mockups/) illustrate this spine; **the spine wins on conflict**.

**Update after the workflow and records reviews (2026-12-11).** The administrator's decisions in the [initiative Notes](../../../initiative-pointsman-v1.md#notes) ("after the workflow and records reviews" and the four follow-ups) are settled and drive this revision; the findings come from the [workflow review](../../../reviews/review-workflow-2026-12-11.md) (WF-*) and the [records review](../../../reviews/review-records-2026-12-11.md) (RM-*). New or changed on screen: the destination form (consumer behaviour, deletion setting, collision policy, staging and marker placement, plain help), the [Document conditions](#document-conditions) of the queue view (partly delivered, held duplicate, open on another screen, held after a restore), the configurator [Settings](#settings), the wording of "routed" and of copies left downstream, the [Queue overview](#queue-overview) (oldest age, input status, free space) and the slots [Reserved for later epics](#reserved-for-later-epics). 

**Administrator's decisions of 2026-12-12.** The administrator accepted every joint recommendation ([epic Notes](../epic-first-switch.md#notes), [initiative Notes](../../../initiative-pointsman-v1.md#notes)). This revision removes every `[OPEN]` mark and every "pending" mark: another entry on a partly delivered document asks a choice per copy, "Leave it" preselected, in one confirmation (E02-OQ-23 a); "same entry" compares by destination (E02-OQ-23 c); confirmed removal of a copy left downstream is in E02, and allowing removal on a destination that does not take files warns, never refuses (E02-OQ-21); `watches_subfolders`, the Advanced block and the "Do not deliver" collision option are kept (E02-OQ-29); no discard exit for a held duplicate and no "take it anyway" for a possibly incomplete file (E02-OQ-24, E02-OQ-25); defaults 1 GiB minimum free space, 5 minutes per copy, 7-day reappearance window, snapshot at 02:30 (E02-OQ-26); open configuration and one-tap routing hold before E06 (E02-OQ-22); the success banner stays until the next action (Q-13). Alert emails and the digest move to a new epic E10 "Alerts", and the digest carries no age (INV-14); per-queue rights, security events and the journal export stay in E06. Story order: S4, S2, S5, S6, S3, S1 (E02-OQ-27, E02-OQ-28).

**Administrator's decision of 2026-12-13, taken with the plan of S3: never deliver twice by itself.** A copy that was delivered and is gone or changed still counts as delivered, whatever the consumer. Pointsman says so and does not copy it again; to deliver it again, a person takes the file from the document's page. `routing-done-remaining` therefore says "The others were delivered earlier." instead of "All copies are now in place", and a routing that cannot tell what became of an earlier copy is refused with `routing-refused-uncertain`. The texts that S3 added or changed are in [Microcopy](#microcopy), last table.

Shared nouns come verbatim from the PRD [Shared nouns and seams](../../../prd-pointsman/prd-pointsman.md#shared-nouns-and-seams) (Input, Document, Queue, Entry, Route, Destination, Actor, Journal, Configuration) and the spine's technical names (Routing, Step, Claim). The UI shows them in English and French through Fluent (AD-4); names and descriptions written in the configuration show as written.

## Foundation

- **Rendering:** server-rendered askama pages; htmx swaps fragments; a few small files under `assets/js/` (AD-2). No SPA, no Node.
- **Network:** every asset embedded; `Content-Security-Policy: default-src 'self'` (AD-3). Consequence for templates: no inline `<script>`, no inline `style`, no `hx-on` attribute handlers. Behaviour lives in `assets/js/*.js`; styles in `assets/css/*.css`.
- **Devices:** a PC browser or an iPad (Safari) on the local network. Phones are not users (PRD). The layout supports widths from 768px upward and does not block narrower windows; it stacks.
- **Actor:** until E06 every request runs as the implicit actor `local` (AD-14). There is no login, no role, no user menu in E02. Every screen leaves a slot for them.
- **Languages:** every UI string has an English and a French Fluent message (AD-4). The language follows the browser's `Accept-Language`, English as fallback, until E06 adds a choice (E02-OQ-20, accepted; contract `web.language`).
- **Speed target:** median triage time ≤ 30 s per document (initiative counter-metric). The queue view therefore opens on a document, routes in one tap, and shows the next document without a page load.
- **What "routed" means (initiative decision, 2026-12-11):** routed means every copy was delivered to its folder and verified against the original; it never means the receiving application accepted the file. The UI says "delivered and verified", never "imported", "accepted" or "received by". Once a copy is taken, the receiving application's copy and trail are the record of reference; Pointsman is not an archive.
- **Generic words only (INV-11):** help texts and messages describe what a receiving application does ("takes each file away", "keeps files in the folder") and never name a product. Configured labels (which may be product names) show as written.
- **Ordinary triage stays one tap.** Every new hold below adds a step only to the documents it concerns; a plain queued document still routes on one tap with no confirmation (E02-OQ-19).

## Information Architecture

| Surface | URL (AD convention) | Reached from | Purpose | Covers |
| --- | --- | --- | --- | --- |
| **Queue overview** | `/` | Nav bar product name; start page | Lists queues with document counts, held and partly delivered counts and the age of the oldest document; shows input status and free space; opens the only queue directly when exactly one queue exists; its notices then show on the queue view ([Queue overview](#queue-overview)) | CAP-6, WF-I6, WF-I8 |
| **Queue view** | `/queues/{id}` | Nav bar queue link; overview | Shows one document with its preview and the queue's entries; routes it in one choice | CAP-6, UJ-1, INV-4 |
| **Document list (panel)** | `/queues/{id}` (fragment) | "All documents (n)" toggle in the queue view | Lists every document in the queue to open another one | CAP-6 |
| **Routing result banner** | fragment in queue view | After an entry is chosen | Reports done, refused or failed, per destination | INV-1, INV-2, INV-5 |
| **Configurator** | `/config` | Nav bar "Configuration"; forced on an empty database | Edits inputs, destinations, queues, entries and their routes; each save adds a revision (AD-5, AD-20) | CAP-7, UJ-5 |
| **Object form** | `/config/{kind}/{id}` and `/config/{kind}/new` (fragments) | "Add" or a row in a configurator section | Edits one input, destination, queue or entry, with field errors | CAP-7 |
| **Import and export** | `/config/import`, `/config/export` | "Import and export" section of the configurator | Imports a TOML file as a new revision; downloads the active revision | CAP-7 |
| **First run** | `/` redirects to `/config` | Any URL while the database holds no revision | The configurator alone, with a setup checklist | AD-20 |
| **Recent routings** | `/history` | Nav bar "Recent routings" | Read-only list of the latest routings: time, document, entry, outcome, actor (E02-OQ-8 accepted); E03 extends the same page with undo | E02-REQ-68 |
| **Input status notice** | fragment on `/`, `/queues/{id}`, `/config` | An input folder missing or unreadable, or a source Pointsman cannot delete | Says which input is unavailable and why; other inputs keep working | E02-REQ-30, E02-REQ-31 |
| **Input status panel** | section of `/`; Inputs list in `/config` | Overview; a notice link | Per input: available or not, and counts of files present but not taken, by reason ([Queue overview](#queue-overview)) | E02-REQ-105, E02-REQ-115, E02-REQ-99, E02-REQ-76 |
| **Document condition panel** | fragment in the queue view, above the entries | A document that is partly delivered, held (duplicate or restored), or open on another screen | Explains the condition and what a person may do ([Document conditions](#document-conditions)) | E02-REQ-88 to E02-REQ-90, E02-REQ-94, E02-REQ-95, E02-REQ-103 |

Navigation: one nav bar on every page (see [DESIGN.md](DESIGN.md#components), `nav-bar`). Left: "Pointsman" and version. Middle: one link per queue with its count; a small attention dot when the queue holds a held or partly delivered document. Right: "Configuration". Recent routings shows as "Recent routings" (E02-REQ-68, kept by the administrator's acceptance of E02-OQ-8); E03 renames it History. Reserved, hidden in E02: Incidents (E03/E06), Security events and Journal export (administrator only, E06), user menu and language (E06); see [Reserved for later epics](#reserved-for-later-epics).

Non-UI parts of E02, owned by Winston's architecture and the stories: intake polling and the quiet period (INV-7, AD-7), copy-verify-rename (INV-2, AD-11), the journal and its actor (INV-8, AD-14), the CSP and outbound rule (INV-13, AD-3). The UI only reflects them (see [State Patterns](#state-patterns)).

## Queue view

Composition reference: [mockups/queue-view.html](mockups/queue-view.html).

**Layout, wide (≥ 1024px):** two columns under the nav bar.

- Left, everything but `{spacing.entry-panel-width}`: the document header (original file name, intake time, size, input label) with "Open in new tab" and "All documents (n)"; under it the preview frame, full remaining height.
- Right, `{spacing.entry-panel-width}`: the queue's entries as a vertical list of entry buttons, in configuration order; under them "Skip to next document".

**Layout, narrow (768–1023px, iPad portrait):** the document header on top, the preview at 60 % of the viewport height, the entries in a two-column grid below. The entries stay reachable without scrolling the preview.

**Behaviour:**

1. WHEN a person opens a queue view, Pointsman shows the oldest unclaimed document of the queue and takes a claim on it (AD-15).
2. The preview frame shows a PDF in the browser's PDF viewer and an image (JPEG, PNG, GIF, WebP: the contract's preview allowlist) as a scaled image.
3. IF the file type has no preview, THEN the frame shows "No preview for this file type" with a "Download" button.
4. For a previewable document, "Open in new tab" stays visible above the frame. It is the fallback when iPad Safari shows only page one ([Q-2](ux-epic-first-switch.md#open-questions)). For other types the same slot reads "Download", because the server sends them as attachments (contract `preview_allowlist`).
5. Each entry button shows the entry label and its one-line description.
6. WHEN a person taps an entry button, Pointsman starts the routing at once. No confirmation dialog appears. (2026-12-14, E04) An entry that opens another queue says so under its description, with an arrow: "→ opens Letters". It moves the document there at once, held documents too, and the page shows the same document with the entries of that queue and the line "Now in Letters. Nothing was copied.". While the queue it came from exists, "This document came from Inbox." and the button "← Send back to Inbox" stand above the entries. An older page changes nothing, and shows where the document is now. After a document that came by a move was routed or discarded, the page goes on in its queue; when that offers no other document, in the nearest queue before it that does, and else in the one where the document started, with the result above (E04-REQ-12). "Skip" stays in the queue of the page. (2026-12-14, E04) An entry whose destination asks for a folder starts nothing: see [Choose a folder](#choose-a-folder).
7. WHILE a routing request runs, the queue view disables every entry button and "Skip".
8. "Skip to next document" releases the claim and shows the next unclaimed document by intake time, wrapping to the first.
9. "All documents (n)" opens the document list panel over the entry column; choosing a row opens that document.

#### Choose a folder

(2026-12-14, E04) For an entry whose destination has the choice of a folder (E04-REQ-20 to 40):

1. The entry says "▸ choose a folder" under its description. A press opens it in its place and reads the folders at that moment; another press closes it. When it is the only entry of the queue, it is always open.
2. Open, it shows from top to bottom: where the copy goes when there is a subfolder, the search field with "Refresh", "Recent folders" (at most five, the latest first, hidden during a search), then all folders with their number, in a box that scrolls. One button per folder, at least 44 px high; a long name wraps and is never cut. From a tablet on, two columns where they fit.
3. A press on a folder starts the routing at once, as an entry does. The same entry asks its question first when the document is held, or when a copy lies in another folder; the question names "<entry> › <folder>" and keeps the folder.
4. The search looks at the names without regard to capitals, accents, hyphens, underscores and dots; every typed word must be in the name. With scripts the list follows the typing and the focus stays in the field; without, "Search" sends the form.
5. "Refresh" reads the disk again and keeps what was typed.
6. A folder that already holds a copy of the document says "this document has a copy here".
7. WHEN the destination is not mounted, cannot be read or does not answer within 5 seconds, its reason stands in place of the list, and the other entries still work.
8. WHEN the place of the entry changed since the page was made, nothing is copied: the page opens the entry again and asks for the folder again.
9. Everywhere that a page names a destination, a copy in a chosen folder is named "<destination> › <folder>": details of a result, undo, discard, incidents. The sentence of the result and the column "Entry" of the history say "<entry> › <folder>", so that a wrong folder shows at once.
10. The subfolder that Pointsman creates is named nowhere but in the configuration and on the line of point 2.
10. WHILE the queue view shows a document, the page renews the claim every 60 s (arch AD-32; the lease is 5 min by AD-15).

**Document header fields:** original file name (truncated in the middle, full name in a tooltip and the accessible name), intake time in the container's time zone, size, input label. No fingerprint and no internal id in the UI.

## Routing result and refusal

Composition reference: [mockups/queue-view.html](mockups/queue-view.html), states "Routing", "Done", "Refused", "Failed".

The result appears as a banner at the top of the queue view, above the document header. It names the document, the entry and each destination.

| Outcome | What the person sees | What happens next |
| --- | --- | --- |
| **Running** | Pending banner: "Routing *facture-2026-12.pdf* to Comptabilité famille…" (shown by the client at once, before the server answers) | Entries stay disabled until the outcome arrives. The server waits up to 30 s for the outcome, then returns a pending fragment that polls `/routings/{id}` (contract) |
| **Done** (every copy delivered and verified) | Success banner: "*facture-2026-12.pdf* sent to Comptabilité famille: 2 copies delivered and verified." Details: one line per destination with a check, then `routing-done-meaning` ("Delivered and verified: each file is in its folder and matches the original. Whether the receiving application accepted it is checked in that application.") | The next document shows at once under the banner. The banner stays until the person's next action (the next entry tap, Skip, or opening another document); no timer removes it (administrator, 2026-12-12, Q-13; E02-REQ-135) |
| **Refused** (destination missing, INV-5) | Danger banner: "Not routed. The destination Kesh famille is missing. Nothing was copied. The document stays in this queue." | The same document stays on screen. The person can choose another entry, skip, or wait for the share to come back |
| **Failed, nothing left downstream** (a copy failed, every own copy removed, INV-1) | Danger banner: "Not routed. The copy to Paperless failed. The document stays in this queue." Details: one line per destination: `routing-copy-removed`, `routing-copy-failed` or `routing-copy-not-attempted` | The same document stays on screen, plain queued |
| **Failed, copies left downstream** (INV-1 as restated: anything left is reported and tracked) | Same headline, then one line per copy that stays: `routing-copy-left-kept` (Pointsman was not allowed to remove it), `routing-failed-copy-left-missing` (gone: taken, or may have been), `-changed` or `-io-error`. A copy left because removal needs a person shows "Remove this copy…" ([Removing a copy left downstream](#removing-a-copy-left-downstream)) | The same document stays on screen, now **partly delivered** ([Document conditions](#document-conditions)) |
| **Failed, name taken** (collision policy "Do not deliver", WF-C5) | Danger banner `routing-failed-name-taken` naming the destination and the file name | As the two Failed rows above |
| **Already routed** (another screen routed it) | Neutral notice: "This document was routed from another screen." | The next document shows |

Rules:

1. WHEN a routing ends as done, the queue view shows the next unclaimed document in the same response.
2. IF a routing is refused or failed, THEN the queue view keeps the same document on screen.
3. The refusal banner names every refused destination by its label (its id when it has no label) and the reason code in words: see [Microcopy](#microcopy), `routing-refused-*`.
4. The failure banner names each destination whose copy failed and each copy that stays downstream, with the reason it stays (AD-11, E02-REQ-52). It never says "Pointsman removed the other copies" unless every own copy was removed.
5. Copy-left wording follows the destination's consumer behaviour: for "takes" a missing copy reads "already took its copy"; for "Not known" every copy left or gone reads "may already have been taken". (Amended 2026-12-14, review of E04: "keeps" has words of its own, since nobody takes a file there. A copy that is gone was perhaps moved, renamed or deleted by somebody; somebody may already rely on one that is left.) Pointsman never states as fact that a copy in a "keeps" or "Not known" destination was or was not used.
6. WHEN a person reopens a document whose last routing was refused, failed or incomplete, the document header shows `document-last-refused`, `document-last-failed` or `document-last-incomplete`. Example: "Last routing refused at 14:03 (Kesh famille): folder missing."
7. The banner never shows a raw error message; it uses a Fluent message (spine Consistency conventions).
8. A copy whose final name already held the same content counts as done (E02-REQ-49) and its Details line reads `routing-copy-already-there` ("…: the same file was already there"). Pointsman never removes such a copy on rollback, because it did not create it (WF-I2); after a failure its line keeps that wording and it is not listed as delivered by this routing. Composition reference: [mockups/review-states.html](mockups/review-states.html), state "Already there".

Incidents and the error page are E03 and E06; alert emails are E10 "Alerts". In E02 a refusal or failure is visible in this banner, the document header, the document's condition panel when copies stay downstream, and Recent routings.

### Removing a copy left downstream

By default Pointsman never deletes a copy without a person's confirmation (initiative decision). WHERE a destination has "Pointsman may remove its own unchanged copies here without asking" switched on, rollback removes the copy as before; elsewhere the copy stays and the document becomes partly delivered.

1. Each copy that stays because removal needs a person shows a secondary button "Remove this copy…" in the Details list and in the document's condition panel.
2. Tapping it replaces the row with an inline confirmation (no modal): `routing-copy-remove-prompt` ("Remove *facture.pdf* from Archive? It may already have been taken. Remove it only if nobody has used it.") with "Remove the copy" (danger style) and "Keep it".
3. WHEN the person confirms, Pointsman removes the copy only if it still matches the fingerprint (a changed file is never deleted; spine rule), journals the removal with the actor, and updates the delivered list. IF the file changed or is gone, THEN the row reads `routing-failed-copy-left-changed` or `routing-failed-copy-left-missing` and nothing is removed.
4. "Keep it" leaves the copy; it stays in the delivered list.

Settled in requirements: E02-REQ-79 and E02-REQ-80 (contract route `POST /documents/{id}/copies/{copy_id}/remove`, journal `copy.removed` with `confirmed_by_person`). The administrator kept the confirmed removal in E02 (E02-OQ-21, 2026-12-12).

## Document conditions

Composition reference: [mockups/review-states.html](mockups/review-states.html), states "Partly delivered", "Other entry chosen", "Held duplicate", "Open on another screen", "Held after restore".

A document in the queue view may carry one condition. The condition shows as a **condition panel** at the top of the entry column (above the entries; on iPad portrait, between the preview and the entries), with a warning accent, an icon, a title and one or two sentences. The document header repeats the title as a badge; the document list shows the same badge per row. The preview stays the largest thing on screen.

**Precedence when several apply** (one panel, the first that applies; the others show as extra lines in the panel's Details): open on another screen → held after a restore → held duplicate → partly delivered. Read-only comes first because it removes the actions; the holds come next because they need a confirmation. The contract renders the panel on `GET /documents/{id}` and the badge in the document list (`/queues/{id}/documents`).

**Order in the queue.** Held and partly delivered documents keep their intake order: the queue view does not jump to them or skip them. [ASSUMPTION: intake order; the overview counts them so they are not lost.]

### Partly delivered

Arises when a failed routing leaves copies downstream (see [Routing result and refusal](#routing-result-and-refusal)) or when a restart interrupts a routing after some copies were finished (`routing-incomplete`). Initiative decision: a partly delivered document records its delivered copies.

- Requirements: E02-REQ-88 (kept queued as partly delivered), E02-REQ-89 (delivered copies shown), E02-REQ-90 (missing copies only), E02-REQ-81 (wording).
- Panel title `document-partial-title` ("Partly delivered"). Body `document-partial`: "Routed with Comptabilité famille on 11 Dec, 14:03, but not finished. Delivered: Kesh famille. Missing: Paperless." Each delivered copy line carries its consumer wording ("may already have been taken" for "keeps" and "Not known").
- Every entry whose route covers each destination already holding a delivered copy (the entry used last is always one of them) stays in its place and gains a second line `document-partial-same-entry` ("Delivers only the missing copies (1)"). Tapping it routes at once, one tap, and copies only to the destinations without a delivered copy (E02-REQ-90; Winston's skip rule by destination, AD-27). The success banner then reads `routing-done-remaining` ("…: the 1 remaining copy delivered and verified. The others were delivered earlier."; where a delivered copy is gone or changed, its Details line says so, and it is not delivered again: decided 2026-12-13).
- Any other entry (its route leaves out a destination holding a delivered copy): the first tap does not route. The panel shows `document-partial-other-entry-warning` inline ("The copies already delivered stay recorded against this document. Choose for each one, then route to Santé.") with one row per delivered copy and two radio buttons, `document-partial-copy-leave` ("Leave it", preselected) and `document-partial-copy-remove` ("Remove it if unchanged"), then "Route anyway" and "Cancel". This merges Winston's per-copy decision (spine AD-35; contract form field `copy.<copy_id>` = `leave|remove`, refusal `copy_undecided`) with this spine's single confirmation: the form always sends a decision per copy, so `routing-refused-copy-undecided` only arises from a stale page. Leaving a copy journals `copy.left`. Decided by the administrator on 2026-12-12 (E02-OQ-23 a): a choice per copy, "Leave it" preselected, one confirmation.
- The skip works by destination, so a configuration change between the two routings needs no special case: an entry gains the second line exactly when its route covers every destination holding a delivered copy. Decided by the administrator on 2026-12-12 (E02-OQ-23 c): "same entry" compares by destination, which includes the same entry.
- "Remove this copy…" appears beside each delivered copy that stays because removal needs a person ([Removing a copy left downstream](#removing-a-copy-left-downstream)).

### Held duplicate (minimal guard in E02)

Requirements: E02-REQ-93 (held), E02-REQ-94 (reason and earlier document or routing shown), E02-REQ-95 (confirm before routing), E02-REQ-96 (journaled), E02-REQ-97 (person only); story S5. The route POST carries `confirm_hold=true` after the inline confirmation; without it the contract answers `routing-refused-hold-unconfirmed` (a stale page).

Initiative decision: a fingerprint already seen holds the document until a person confirms (INV-3 brought forward). E02 has only the minimal guard; the full held state, its settings and incidents stay with E03.

- Panel title `document-held-duplicate-title` ("Held: same content already routed"). Body `document-held-duplicate`: "A file with the same content was routed on 9 Dec, 10:12 with Comptabilité famille (file scan_0912.pdf). Routing it again may deliver it twice." A link `document-held-earlier-link` ("See the earlier routing") opens that routing's details (`/routings/{id}`, the Recent routings detail). WHEN the earlier document was itself never routed (still queued), the body reads `document-held-duplicate-queued` and links to that document instead.
- Entries stay visible. The first tap on an entry does not route: the panel shows `document-held-confirm-prompt` ("Route to Comptabilité famille although the same content was already routed?") with "Route anyway" and "Cancel". Confirming records the person as the confirming actor and the warning in the journal (John's initiative PRD, E03 saved notes), moves the document from held to queued and routes it, in one request. John's state diagram shows "Held → Queued: person confirms" as its own step; this design folds the confirmation into the chosen entry so a held document costs two taps, not three (point for John).
- No discard exit in E02 (administrator, 2026-12-12, E02-OQ-24): a held duplicate waits until a person confirms it; meanwhile the person can skip it. `document-held-discard` is not built. Trashing comes with E03, reserved to the administrator with confirmation (initiative decision). (2026-12-14: replaced in E03 by "Discard…", a button-link beside "Skip to next document" with a confirmation page, for whoever may use the queue; it is no entry. A held duplicate can be discarded too.)
- An agent never confirms a held document (initiative decision, person-only action); nothing in E02 lets anything but a person's tap do it.

### Possibly incomplete (not a queue-view state in E02)

John's E02-REQ-99 and Winston's input key `check_complete` (default on) settle it: a stable PDF or JPEG that fails its end-of-file check is **left in the input**, counted as possibly incomplete and checked again at each scan; it never reaches a queue. It shows only in the [input status panel](#queue-overview) (`input-not-taken-possibly-incomplete`). No queue-view panel exists for it. No "take it anyway" action exists: a file that never completes is fixed at the source (administrator, 2026-12-12, E02-OQ-25).

### Open on another screen (read-only)

From WF-M4. The claim (AD-15, E02-REQ-34) is held by someone else.

- The queue view opens the document read-only: preview, header and list work; entries and Skip are replaced by the panel `document-claimed-by-other` ("Read-only. Anna has this document open until 14:35.") and a primary button `document-claimed-next` ("Show the next document").
- Before E06 there is one implicit actor, so the claim cannot tell two people apart and this state does not arise (contract: `POST /documents/{id}/claim` answers 409 only "when another actor holds it"). The panel is designed now so E06 only switches it on. The E02 wording `document-claimed-by-other-screen` ("Read-only. This document is open on another screen until 14:35.") is kept for the case Winston keys claims per browser session.
- WHEN the claim expires, the panel changes to `document-claimed-free` ("This document is free now.") with "Open it".

### Held after a restore

Requirements: E02-REQ-100 to E02-REQ-103; story S6. The journal records `system.restored` and `document.held` (reason `restored`); confirming journals `document.confirmed`.

Initiative decision: after a restore of `/data`, documents not yet routed are held for verification (RM-B1).

- Panel title `document-held-restore-title` ("Verify before routing"). Body `document-held-restore`: "Pointsman was restored from a backup taken on 10 Dec, 02:00. This document may have been routed after that backup. Check its destinations before you route it."
- The first tap on an entry asks `document-held-restore-confirm` ("I checked the destinations: route to Comptabilité famille.") with "Route" and "Cancel".
- Every page shows the notice `restore-held-notice` ("12 documents are held after a restore. Each needs a check before routing.") until none is left; the overview counts them.
- The restore procedure itself is written documentation (E02), not a screen.

## Queue overview

Composition reference: [mockups/review-states.html](mockups/review-states.html), state "Overview".

1. One row per queue: label, document count, `overview-oldest` ("Oldest waiting: 3 days"), and, when not zero, `overview-held` ("2 held") and `overview-partial` ("1 partly delivered"). Ages under an hour read in minutes, under two days in hours, then in days (Fluent `NUMBER` with a selector).
2. WHEN exactly one queue exists and nothing needs attention, `/` opens it directly; otherwise `/` shows the overview (contract `GET /`). The queue view always shows `queue-count-oldest` ("7 documents · oldest waiting 3 days") above the document header (E02-REQ-106).
3. **Input status panel**, below the queues (E02-REQ-105): one row per input with its state (available, unavailable, source kept, error, intake paused) and, when any, `input-not-taken` ("4 files present but not taken") expanded by reason: `input-not-taken-zero-byte` (E02-REQ-115), `-subfolder` (E02-REQ-25), `-ignored` (E02-REQ-24), `-unreadable-name` (E02-REQ-76), `-possibly-incomplete` (E02-REQ-99). The help line `input-not-taken-help` says Pointsman leaves these files where they are. Counts only; no file names on the overview [ASSUMPTION: names stay in the configurator's input detail, where the administrator can act on them]. The panel hides when every input is available and nothing is left untaken.
4. **Free space of Pointsman's data folder** (E02-REQ-107, WF-I8): `data-space-low` warning on every page when free space falls below twice `store.min_free_mb` (2 GiB by default); `data-space-paused` danger notice when intake pauses below `min_free_mb` (1 GiB by default: 1024 MiB, administrator, 2026-12-12, E02-OQ-26). Routing of queued documents keeps working.
5. **Routing running too long** (E02-REQ-109 to E02-REQ-111): the overview shows the age of a running routing (`overview-routing-running`, "Routing in progress for 2 min"). WHEN the executor is stalled (contract `health`: heartbeat older than 60 s, or the routing older than its alarm time, 2 × the sum of `copy_timeout` plus 60 s), every page shows `routing-running-long` with a link to the routing's details. A step past its deadline fails with `routing-failed-timeout`.
6. **Snapshot** (E02-REQ-101): WHEN the last nightly snapshot failed, every page shows the warning `snapshot-failed` until a later one succeeds. WHEN Pointsman started on a restored snapshot, every page shows `restore-held-notice` while held documents remain.
7. The panel and notices stay out of the content-free digest (E10 "Alerts") except as kinds and counts (INV-14). The digest carries no age of waiting documents; the age shows in the interface only (administrator, 2026-12-12, initiative OQ-18). Since 2026-12-24 (E10 story 3) the digest tells the counts that this page shows when it leaves: the documents that wait and, among them, the held ones; the files present but not taken, per reason, in the words of the input status panel; the open incidents, per kind.

## Configurator

Composition reference: [mockups/configurator.html](mockups/configurator.html).

**Page structure:**

- Header: "Configuration" and the active revision line: "Active revision 7 · saved 11 Dec 2026, 14:03 · by local". Room on the right for "History" (E05).
- Section navigation (left column on wide screens, tabs on narrow): Destinations, Queues, Inputs, Entries, Settings, Import and export. The order follows the dependency order: an input names a queue; an entry names a queue and destinations. Settings holds the whole-installation values (contract `[store]`, `[snapshot]`, route `/config/settings`).
- Each section: a list of its objects (label, id, key facts) and an "Add …" button. Choosing a row or "Add" opens the object form in place (htmx swap); the list stays visible on wide screens.

**Object forms (fields shown; exact keys belong to Winston's E02 architecture):**

| Object | Fields | Notes |
| --- | --- | --- |
| Destination | Label (optional; the id shows when empty), id, folder path, **what happens to files here** (consumer behaviour), **removal without asking**, **name collision**, marker file (optional) with its place, staging folder (optional, contract AD-27) | See [Destination form](#destination-form). Path is a text field; no folder picker in E02 (E02-OQ-17, accepted) |
| Queue | Label, id | — |
| Input | Label (optional), id, folder path, queue (select), scan interval (s, default 10, 2–3600), quiet period (s, default 60, 5–86400), ignore patterns (one per line), "Check that PDF and JPEG files are complete" (checkbox, default on, `check_complete`), "Delete again a file that comes back within … days" (default 7, 0 turns it off, `reappear_days`) | Defaults shown as placeholders, not prefilled values. Help for the last two: `configurator-input-check-complete-help`, `configurator-input-reappear-help` (no product named). The list row shows the input status (available, unavailable, source kept, paused) |
| Entry | Label (≤ 80 characters), id, one-line description (≤ 200 characters), queue (select), route | Route editor below. Label unique within its queue. (2026-12-14, E04) "What this entry does" chooses between "Copy the document", with the route, and "Open another queue", with "Queue to open" (select). With scripts, only the chosen part shows and is sent; without, both show, and an entry that fills in both is refused at the field. The list marks such an entry "opens a queue" |

### Destination form

Composition reference: [mockups/review-states.html](mockups/review-states.html), states "Destination form" and "Destination warnings". Fields in this order (the last five inside the closed Advanced disclosure), each with a visible label and a one-line help text under it (`configurator-destination-*-help`). Help texts describe behaviour in generic words and never name a product (INV-11).

| Field | Control | Default | Help (English; French in [Microcopy](#microcopy)) |
| --- | --- | --- | --- |
| Label, id | Text | — | As other objects |
| Folder | Text, mono | — | "The folder that receives the copies. Pointsman never creates it." |
| What happens to files here (`consumer`) | Three radio buttons: "The receiving application takes each file away", "Files stay in the folder", "Not known" | **Not known** (initiative decision) | "Pointsman uses this to word its reports and to decide what it may clean up after a failed routing. When unsure, keep "Not known": Pointsman then treats every copy here as possibly taken." |
| Removal without asking (`allow_delete`) | Checkbox "Pointsman may remove its own unchanged copies here without asking" | Off (initiative decision: never delete without a person's confirmation by default) | "Only after a failed routing (and, later, an undo). Leave it off if anything besides the receiving application relies on files here. When off, Pointsman leaves the copy and asks a person." |
| Marker file (optional) | Text, mono (`marker`); then two radio buttons mapped to `marker_in_parent`: "In this folder" (`false`) / "In the folder above it" (`true`) | In this folder | "While the marker file is missing, Pointsman refuses to route here: it shows the share is not mounted. If the receiving application picks up or removes unknown files, put the marker in the folder above." |
| Staging folder (optional) | Text, mono | — | "Pointsman writes each copy here first and moves it into the folder above only when it is complete and verified. Use a folder next to the destination, not inside it, if the receiving application also looks into subfolders." |
| **Advanced** (a closed disclosure, `configurator-destination-advanced`) | Holds the five settings below, kept by the administrator as advanced settings (2026-12-12, E02-OQ-29, WF-C3; E02-REQ-132). Closed by default; it opens by itself when one of them differs from its default or carries an error | — | — |
| Advanced: The application also looks into subfolders | Checkbox (`watches_subfolders`) | Off | `configurator-destination-watches-subfolders-help`: "Tick this if the receiving application also picks up files in subfolders. Pointsman then refuses a staging folder inside the destination." (E02-REQ-133) |
| Advanced: When a file with the same name is already there | Two radio buttons mapped to `on_name_taken`: "Add a number: invoice (2).pdf" (`suffix`), "Do not deliver: the routing fails" (`refuse`) | Add a number (WF-C5, E02-REQ-83) | "Pointsman never overwrites a file. Choose "Do not deliver" if the receiving application cannot cope with a changed name." |
| Advanced: File mode, file group | File mode (text, mono, e.g. 0664), file group (number) | Unset | `configurator-destination-file-mode-help`, `configurator-destination-file-group-help`; keys from Winston's AD-34 (E02-REQ-134) |
| Advanced: Time limit per copy | Number, seconds | 300, that is 5 minutes (E02-REQ-128) | `configurator-destination-copy-timeout-help`; sets the step deadline of E02-REQ-109 |

Rules:

1. "What happens to files here" is always answered; "Not known" is preselected on a new destination and is never shown as an error.
2. The removal checkbox is available whatever the consumer behaviour. WHEN it is on and the behaviour is "Files stay in the folder" or "Not known", a warning shows under it: `config-allow-delete-not-takes` (contract warning `allow_delete.not_takes`; "Files here may be someone's record. Pointsman will remove its unchanged copies after a failed routing without asking anyone."). The save is allowed. The setting is per destination (E02-REQ-78). A warning, never a refusal (administrator, 2026-12-12, E02-OQ-21).
3. WHEN the staging folder lies inside the destination folder, the form shows the warning `config-staging-inside-destination` under the staging field and still saves (E02-REQ-82). WHERE "The application also looks into subfolders" is ticked, the same case is an error, `config-staging-inside-watched-destination` (contract, E02-REQ-133), the save is refused, and the Advanced disclosure opens on that field.
   WHEN the staging folder is not under the same mount as the destination folder (Docker bind mount; contract 0.4.0 warning `staging.other_mount`), the form shows the warning `config-staging-other-mount` under the staging field and still saves; routings to that destination are then refused with `routing-refused-staging-unusable`. Pointsman publishes a finished copy by renaming it, which works only within one mount.
4. WHEN the marker is "In the folder above it" (`marker_in_parent`, E02-REQ-85), the marker path is resolved against the parent of the destination folder; the help line under the field shows the resolved path in mono so the administrator sees where Pointsman will look (`configurator-destination-marker-resolved`).
5. The list row of a destination shows its consumer behaviour as a short tag ("takes files", "keeps files", "not known") and a "removes without asking" tag when the checkbox is on.
6. Reserved, hidden in E02: "Expect the file to be taken within … minutes" (contract reserved key `destination.expect_taken_within`, E03; incident "copy not taken after delay"; only when the behaviour is "takes"). See [Reserved for later epics](#reserved-for-later-epics). (2026-12-14: built in E03 as `configurator-destination-taken-within`, under the behaviour. It always shows, empty for no delay; with another behaviour it is saved with the warning `config-expect-taken-within-not-takes`. Without a marker file it is refused: `config-expect-taken-within-needs-marker`.)
7. (2026-12-14, E04) In the Advanced disclosure, first: the checkbox "A person chooses a folder here for each document" (`choose_folder`, off), then "Subfolder of the chosen folder (optional)" (`subfolder`) and "Folders that nobody can choose (optional)" (`exclude`, one pattern per line). Without the checkbox, a subfolder or a pattern is refused at its field. The list row gets the tag "folder chosen each time".

### Settings

One form for the values that belong to the whole installation (contract `[store]`, `[snapshot]`, and `[journal]` from E03; `GET`/`POST /config/settings`; each save is a revision like any other).

| Field | Control | Default | Help key |
| --- | --- | --- | --- |
| Minimum free space for Pointsman's data (MiB) | Number, 100–1048576 | 1024, that is 1 GiB (administrator, 2026-12-12, E02-OQ-26) | `configurator-settings-min-free-help` |
| Nightly snapshot | Checkbox "Write a snapshot each night" | On | `configurator-settings-snapshot-help` |
| Snapshot time | Text HH:MM | 02:30 (E02-OQ-26) | `configurator-settings-snapshot-at-help` |
| Nightly deletions (2026-12-14, E03) | Checkbox "Delete each night what was kept long enough" | Off | `configurator-settings-purge-help` |
| Period of the originals (E03) | Number of days, 7–36500 | 90 | `configurator-settings-originals-help` |
| Period of the fingerprints (E03) | Number of days, 7–36500, more than the originals | 365 | `configurator-settings-fingerprints-help` |
| Period of the journal (E03) | Number of days, 7–36500, at least that of the originals | 365 | `configurator-settings-journal-help` |

**Emails (2026-12-24, E10):** the same form goes on with two groups, each under a heading, and one last field. Contract `[smtp]`, `[alerts]` and `address`.

| Field | Control | Default | Help key |
| --- | --- | --- | --- |
| Mail server: Name of the mail server | Text | Empty | `configurator-settings-mail-host-help` |
| Port | Number, 1–65535 | 587 | `configurator-settings-mail-port-help` |
| Encryption | Radios "STARTTLS: encrypted before anything is sent", "TLS from the start"; no choice without encryption | STARTTLS | `configurator-settings-mail-security-help` |
| User name | Text | Empty | `configurator-settings-mail-user-help` |
| Sender address | Text | Empty | `configurator-settings-mail-sender-help` |
| Recipient address | Text | Empty | `configurator-settings-mail-recipient-help` |
| Emails: Incidents that send an email | One checkbox for each kind of incident, labelled as on the incidents page | The four kinds decided for E10 | `configurator-settings-alert-kinds-help` |
| Language of the emails | Radios English, Français | English | `configurator-settings-alert-language-help` |
| Send an email when new documents arrive (2026-12-24, E10 story 2) | Checkbox | Ticked | `configurator-settings-alert-arrival-help` |
| Pause between two emails about new documents (minutes) (2026-12-24, E10 story 2) | Number, 1–10080 | 60 | `configurator-settings-alert-arrival-pause-help` |
| Days of the digest (2026-12-24, E10 story 3) | One checkbox for each day of the week, from Monday; with none ticked, no digest is sent | Monday and Thursday | `configurator-settings-digest-days-help` |
| Time of the digest (2026-12-24, E10 story 3) | Text, HH:MM, local time of the container | 07:00 | `configurator-settings-digest-at-help` |
| Address of Pointsman | Text | Empty | `configurator-settings-address-help` |

- WHEN every field of the mail server is empty, the save removes the mail server. WHEN some are filled in, the missing ones are refused at their field.
- Under the form, a panel "Password of the mail server" tells only "A password is stored." or "No password is stored.", with one password field that is always empty, the button "Set or replace the password" and, when one is stored, "Remove the password". It is a form of its own (`POST /config/mail/password`): the password is in no revision.
- Under it, a panel "Test email" with the button "Send a test email" (`POST /config/mail/test`). The page then shows, in the place of the outcome of a save, that the mail server accepted the email, or one reason of the closed list. It never shows the words of the server.
- Every page shows the warning `mail-waiting` (count and reason of the last attempt) between the notice of the failed snapshot and the notice of the restore, from the first failed attempt until nothing waits.

WHEN the administrator turns the snapshot off, the warning `configurator-settings-snapshot-off` shows under it and the save is allowed [ASSUMPTION: warning only; no requirement covers it]. E03 adds retention settings to this form.

**Deletions to confirm (2026-12-14, E03):** WHEN a save turns the nightly deletions on, or shortens a period while they are on, the page shows a warning box instead of the form: the new periods, how many originals the next night would delete, that nothing brings them back, and that nothing is saved yet. "Save, and delete each night" (danger button) saves; "Cancel" leads back to the form. The import says the same in its second step, above "Replace the active configuration, and delete each night".

**Ids:** WHEN a person types a label in a new object, the form proposes an id from the label (lowercase letters, digits, single hyphens, 1–48 characters; contract `id_rule`). The person can change the proposed id before the first save. After the first save, the form shows the id as read-only text (contract AD-23; E02-OQ-12 accepted).

**Route editor (inside the entry form):**

- An ordered list of step rows. Each copy step: "Copy to" and a destination select.
- Buttons per row: move up, move down, remove. No drag and drop (iPad).
- "Add a copy step" appends a row.
- Each destination appears at most once per route: the select of a step disables destinations that another step already uses (contract `route_rule`).
- At least one copy step: "Remove" is disabled on the last remaining copy step (E02-REQ-12).
- The last row reads "Release the original" and has no controls. The contract requires exactly one release, last (Q-6, settled by the draft contract).

**Save:**

1. "Save" sends the object form. Pointsman validates the whole resulting configuration and adds a revision (AD-5).
2. WHEN validation passes, the form closes and the section shows "Saved. Active revision is now 8."
3. IF validation fails, THEN Pointsman adds no revision and keeps the form open with the person's input.
4. Each error shows under its field. An error summary at the top of the form lists every error as a link to its field.
5. IF an error concerns another object, THEN the summary names that object and links to it. Example: "Entry Comptabilité famille, step 1: the destination kesh-famille does not exist."
6. IF the configuration changed after the person opened the form, THEN Pointsman refuses the save and offers to reload the form (E02-REQ-60; contract `revision.stale`, form field `base_revision`).
7. IF a destination or input folder does not exist now, THEN the form shows a warning under the path and still saves (E02-REQ-20; contract `path.missing_now`; E02-OQ-6 accepted).

**Remove:** each object form has "Remove" (E02-REQ-02). Removal is a save: validation and the state check run (AD-5). IF another object references it, THEN the summary lists the referencing objects. IF documents still use it, or a destination holds a present copy of a document not yet routed (E02-REQ-122), THEN the error reads the contract's `state.in_use` message with the count (E02-REQ-17). E05 adds the user-facing removal rules (E02-OQ-9).

**Entry order:** the entries of a queue show in the queue view in configuration order. The Entries section offers move up / move down per entry within its queue; each move is a save (contract route `/config/{kind}/{id}/move`; E02-OQ-15 decided by the administrator).

**Unsaved changes:** IF a person leaves an object form with unsaved changes, THEN the browser asks to confirm (small script in `assets/js/`).

**Invalid active configuration (AD-5, arch AD-28):** IF the active revision is invalid at start, THEN every page shows the warning notice `configurator-invalid-active` with a link to the configurator, which lists the errors. Intake and routing both pause.

## Import and export

Composition reference: [mockups/configurator.html](mockups/configurator.html), section "Import and export".

**Export:** "Export the active configuration" downloads the active revision as TOML, file name `pointsman-config-rev-<number>-<yyyy-mm-dd>.toml` (contract; revisions carry a human `number`). The export holds no secret (AD-5).

**Import, two steps:**

1. The person chooses a `.toml` file (file picker; works with the iPad Files app) and taps "Check file". Pointsman validates the file and adds nothing yet.
2. IF the file has errors, THEN Pointsman lists every error with its line, its key path and a message, and quotes the line. Nothing is saved.
3. IF the file is valid, THEN Pointsman shows a summary: counts of inputs, destinations, queues and entries, and the warning "Importing replaces the whole active configuration."
4. "Replace the active configuration" adds the revision. Pointsman shows "Imported. Active revision is now 9." "Cancel" discards the checked file.
5. IF the state check refuses the import (a removed queue still holds documents, AD-5), THEN Pointsman lists each refused object and the number of documents that hold it.

The import uses the same validation as a configurator save (AD-20, E02-REQ-14). A round trip (export, then import) yields the same configuration (E02-REQ-15); the UI shows "No change from the active configuration" and adds no revision when the imported file equals the active revision (E02-REQ-73). A file over 1 MiB is refused before validation (contract).

## First run

Composition reference: [mockups/configurator.html](mockups/configurator.html), state "First run".

1. WHILE the database holds no revision, every URL shows the configurator, open on an empty configuration (AD-20). The nav bar shows only "Pointsman" and the version.
2. The configurator header reads "Set up Pointsman" with a checklist: 1 Add a destination, 2 Add a queue, 3 Add an input, 4 Add an entry and its route. Each item turns to a check when its kind has one object.
3. A second path sits beside the checklist: "Or import a configuration file", opening the import step.
4. Each object save adds a revision, as in normal use. An empty or partial configuration is valid (arch AD-22), so a configuration holding one destination saves.
5. WHEN the first revision exists, the full nav bar appears. Queue views with no input feeding them show their empty state.
6. WHEN the checklist is complete, the header shows "Pointsman is ready. A document dropped into À traiter appears in its queue once it has stopped changing for the time set for that folder." with a link to the queue.

## Recent routings

Kept in E02: the administrator accepted the joint recommendation on E02-OQ-8 (epic Notes, 2026-12-11). No mockup: it is a plain table.

- URL `/history` (contract), so E03 extends the same page with undo instead of adding a second one. Nav label in E02: "Recent routings"; E03 renames it "History".
- One row per routing, newest first, 50 per page with "Older": time, document file name, entry label, outcome (done, refused, failed, incomplete; "partly delivered" when copies stayed downstream; "remaining copies" for a routing that delivered only the missing copies) with icon and words, actor, and "confirmed by" when a person confirmed a hold.
- A row opens the routing's details: each destination and its outcome (the `/routings/{id}` fragment); "done" reads "delivered and verified". This is also the target of "See the earlier routing" from a held duplicate.
- Read-only. No undo, no re-route, no filter in E02.
- (2026-12-14, E03) A column "Original" tells "Original kept until 14 Mar 2027", "Original kept" while the nightly deletions are off, or "Original expired". Beside it, "Open" when the browser can show the file, "Download" otherwise. The pages of a routing and of a discard say the same. An expired original offers no undo and no return; an older page that asks for one gets a sentence that says why, and the address of its file answers with a plain page.
- Empty state: "No routing yet."

## Reserved for later epics

Decided by the administrator on 2026-12-11, built later. E02 builds none of them and shows none of them; it keeps room so later epics add them without moving what users learnt.

| Item | Decision | Where it will appear | Room kept in E02 |
| --- | --- | --- | --- |
| Trash (2026-12-13: replaced in E03 by "Discard…", a button-link beside "Skip to next document" that leads to a confirmation page; it is no entry, and the history returns the document. What follows is the earlier decision) | Reserved to the administrator role, with confirmation; "trash is an entry like any other" (John's initiative PRD, Scope) | An entry button shown to the administrator only, last in the list and separated from the others, whose first tap asks an inline confirmation naming the file and the retention (same pattern as the holds). Before E06 the implicit actor holds the administrator's rights (John's OQ-17, proposal) | The entry list and the inline confirmation pattern already exist; nothing else |
| Per-queue access rights | In v1 (settles OQ-7); E06 (administrator, 2026-12-12) | Nav bar and overview list only the queues a person may see; a queue URL without the right shows E06's permission page; the configurator's Queue form gains "Who may triage this queue" | Queue links and overview rows come from one list, so filtering is one change; the queue form keeps room under its fields |
| Incidents, including "copy not taken after delay" (2026-12-14: built in E03. The page "Incidents" has one line per problem, with its cause and one sentence on what to do next; lines without document, "Snapshot failed" and "Nightly deletions failed", show "–". Every page counts them. The answer to a copy that was not taken is "It stays there…". A partly delivered document has no link to its incident) | Content-free incident when a copy to a "takes" destination is still present after a configured delay | Nav "Incidents" slot (E03/E06); the destination form gains "Expect the file to be taken within … minutes" for "takes" destinations; a partly delivered document links its incident | Hidden nav slot; hidden destination field (see [Destination form](#destination-form) rule 6) |
| Security events | E06 (confirmed 2026-12-12): user created, role changed, logins, opening a retained original | Administrator-only page beside the journal export; opening a retained original shows a one-line notice that the opening is recorded | Reserved nav slot, administrator only |
| Journal export | v1 includes a journal export; journal retention at least as long as the retention of originals; built in E06 (administrator, 2026-12-12) | Administrator-only "Export the journal" with a date range, beside Security events, following the configuration export pattern | None needed in E02 |
| Alert emails and digest | Content-free emails: only that work is waiting or an error needs handling (CAP-9); the digest carries no age of waiting documents (INV-14). Moved to a new epic E10 "Alerts", with OKR-4 (administrator, 2026-12-12) | E10: email settings in the configurator; no new triage screen | None needed in E02: the overview counts and notices are what an alert points to |
| Retention of originals (90 days by default) (2026-12-14: built in E03, off by default, see [Settings](#settings)) | Initiative decision; setting in E03 | Configurator, E03 settings | As before (E03) |

## Voice and Tone

Plain, short, factual. Say what happened and what the person can do. Name destinations and entries by their configured labels. No exclamation marks, no blame.

| Do | Don't |
| --- | --- |
| "Not routed. The destination Kesh famille is missing. Nothing was copied." | "Error 500: ENOENT /nas/kesh/import" |
| "2 copies verified." | "Success!" |
| "Nothing waiting in À traiter." | "Hooray, inbox zero!" |
| "The destination kesh-famille does not exist." | "Invalid reference." |
| "Importing replaces the whole active configuration." | "Are you sure?" |
| "2 copies delivered and verified." | "Imported into the accounting software." |
| "The copy in Archive is gone; it may already have been taken." | "Archive consumed the copy." (for a "keeps" or "Not known" destination) |
| "The receiving application takes each file away." | "Paperless consumes the file." (in help text: no product names, INV-11) |

## Microcopy

**Update (2026-12-13).** The story [The configuration pages explain themselves](../../../../backlog/story-the-configuration-pages-explain-themselves.md) reworded several helps and gave each validation message a next step. `locales/` holds the texts in force; the table below shows those of the first design.

Fluent keys follow `<screen>-<element>` (spine conventions). Validation messages use the contract's rule: `config-<code>` with `.` and `_` turned into `-` (for example `ref.destination` → `config-ref-destination`); their English text is the contract's, which is normative, and the French text below is this spine's proposal for the story. Routing outcomes use `routing-refused-<code>` and `routing-failed-<code>` from the contract's journal codes, with `_` turned into `-`. UI labels of the configurator use the `configurator-` prefix, so they never collide with a code's key (arch-epic, Points with Sally). `{ $name }` marks a Fluent variable. French uses the same register (vous). Destination and input names in messages are their labels, or their ids when no label is set.

| Key | English | French |
| --- | --- | --- |
| `nav-configuration` | Configuration | Configuration |
| `queue-open-new-tab` | Open in new tab | Ouvrir dans un nouvel onglet |
| `queue-all-documents` | All documents ({ $count }) | Tous les documents ({ $count }) |
| `queue-skip` | Skip to next document | Passer au document suivant |
| `queue-no-preview` | No preview for this file type. | Pas d'aperçu pour ce type de fichier. |
| `queue-empty` | Nothing waiting in { $queue }. | Rien en attente dans { $queue }. |
| `queue-empty-hint` | A new file appears here once it has stopped changing for the time set for its input folder. | Un nouveau fichier apparaît ici quand il n'a plus changé pendant le temps réglé pour son dossier d'entrée. |
| `queue-empty-hint-opened` (2026-12-14, E04: a queue without an input) | Documents come here when a person chooses an entry that opens this queue. | Les documents arrivent ici quand une personne choisit une entrée qui ouvre cette file. |
| `queue-empty-hint-closed` (2026-12-14, E04) | No input fills this queue and no entry opens it, so no new document arrives here. | Aucun dossier d'entrée ne remplit cette file et aucune entrée ne l'ouvre : aucun nouveau document n'arrive ici. |
| `queue-no-entries` | This queue has no entries yet. Add one in the configuration. | Cette file n'a pas encore d'entrée. Ajoutez-en une dans la configuration. |
| `folder-place` (2026-12-14, E04) | { $destination } › { $folder } | { $destination } › { $folder } |
| `folder-entry` (2026-12-14, E04) | choose a folder | choisir un dossier |
| `folder-into` (2026-12-14, E04) | The copy goes into the subfolder { $subfolder } of the folder that you choose. | La copie va dans le sous-dossier { $subfolder } du dossier que vous choisissez. |
| `folder-search` (2026-12-14, E04) | Search a folder | Chercher un dossier |
| `folder-search-button` (2026-12-14, E04) | Search | Chercher |
| `folder-refresh` (2026-12-14, E04) | Refresh | Actualiser |
| `folder-recent` (2026-12-14, E04) | Recent folders | Dossiers récents |
| `folder-all` (2026-12-14, E04, changed 2026-12-14, review of E04) | `{ $count -> [one] 1 folder *[other] { $count } folders }` | `{ $count -> [one] { $count } dossier *[other] { $count } dossiers }` |
| `folder-found` (2026-12-14, E04) | `{ $count -> [0] No folder has these words in its name. [one] 1 folder found *[other] { $count } folders found }` | `{ $count -> [0] Aucun dossier n'a ces mots dans son nom. [one] { $count } dossier trouvé *[other] { $count } dossiers trouvés }` |
| `folder-waiting` (2026-12-14, E04) | Pointsman is reading the folders… | Pointsman lit les dossiers… |
| `folder-unavailable` (2026-12-14, E04, changed 2026-12-14, review of E04) | The folders of { $destination } cannot be shown: { $reason }. | Les dossiers de { $destination } ne peuvent pas être montrés : { $reason }. |
| `folder-delivered` (2026-12-14, E04) | this document has a copy here | ce document a une copie ici |
| `routing-refused-folder-missing` (2026-12-14, E04) | Not routed. { $destination } is not a folder that can be chosen now: it was removed, renamed or excluded. Nothing was copied. The document stays in this queue. | Non envoyé. { $destination } n'est pas un dossier que l'on peut choisir maintenant : il a été supprimé, renommé ou exclu. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-subfolder-unusable` (2026-12-14, E04) | Not routed. In { $destination }, a file or a link has the name of the subfolder that receives the copies. Nothing was copied. The document stays in this queue. | Non envoyé. Dans { $destination }, un fichier ou un lien porte le nom du sous-dossier qui reçoit les copies. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-not-readable` (2026-12-14, E04) | Not routed. Pointsman cannot read the folder of { $destination }. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne peut pas lire le dossier de { $destination }. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-folder-undecided` (2026-12-14, E04) | Not routed. The place where this entry delivers changed, or no folder was chosen. Choose the folder again. Nothing was copied. | Non envoyé. L'endroit où cette entrée livre a changé, ou aucun dossier n'a été choisi. Choisissez à nouveau le dossier. Rien n'a été copié. |
| `folder-none` (2026-12-14, review of E04) | There is no folder to choose here. Create one in { $destination }, then refresh. | Il n'y a aucun dossier à choisir ici. Créez-en un dans { $destination }, puis actualisez. |
| `folder-none-unmarked` (2026-12-14, review of E04) | Pointsman finds no folder to choose here. The share of { $destination } may not be mounted: check this first. If it is mounted, create a folder there, then refresh. | Pointsman ne trouve aucun dossier à choisir ici. Le partage de { $destination } n'est peut-être pas monté : vérifiez-le d'abord. S'il est monté, créez-y un dossier, puis actualisez. |
| `folder-unavailable-others` (2026-12-14, review of E04) | The folders of { $destination } cannot be shown: { $reason }. The entries for other places still work. | Les dossiers de { $destination } ne peuvent pas être montrés : { $reason }. Les entrées qui mènent ailleurs fonctionnent toujours. |
| `undo-copy-gone` (2026-12-14, review of E04) | `{ $consumer -> [takes] { $destination }: the copy { $file } was taken. Pointsman cannot take it back. [keeps] { $destination }: the copy { $file } is no longer there, although files stay there: somebody may have moved, renamed or deleted it. Pointsman cannot take it back. *[other] { $destination }: the copy { $file } is no longer there; it may already have been taken. Pointsman cannot take it back. }` | `{ $consumer -> [takes] { $destination } : la copie { $file } a été prise. Pointsman ne peut pas la reprendre. [keeps] { $destination } : la copie { $file } n'y est plus, alors que les fichiers y restent : quelqu'un l'a peut-être déplacée, renommée ou supprimée. Pointsman ne peut pas la reprendre. *[other] { $destination } : la copie { $file } n'y est plus ; elle a peut-être déjà été prise. Pointsman ne peut pas la reprendre. }` |
| `undo-outcome-gone` (2026-12-14, review of E04) | `{ $consumer -> [takes] { $destination }: the copy { $file } had been taken [keeps] { $destination }: the copy { $file } was no longer there; somebody may have moved, renamed or deleted it *[other] { $destination }: the copy { $file } was no longer there; it may already have been taken }` | `{ $consumer -> [takes] { $destination } : la copie { $file } avait été prise [keeps] { $destination } : la copie { $file } n'y était plus ; quelqu'un l'a peut-être déplacée, renommée ou supprimée *[other] { $destination } : la copie { $file } n'y était plus ; elle a peut-être déjà été prise }` |
| `routing-copy-shared` (2026-12-14, review of E04) | Nothing was removed: the same file is also another copy, of this document or of one that was sent. Pointsman leaves it in place. | Rien n'a été supprimé : le même fichier est aussi une autre copie, de ce document ou d'un document envoyé. Pointsman le laisse en place. |
| `routing-copy-unchecked` (2026-12-14, second review of E04) | Nothing was removed: Pointsman could not check whether the same file is also another copy. The folder of another copy is not there, or does not answer. Try again later. | Rien n'a été supprimé : Pointsman n'a pas pu vérifier si le même fichier est aussi une autre copie. Le dossier d'une autre copie n'est pas là, ou ne répond pas. Réessayez plus tard. |
| `undo-copy-shared` (2026-12-14, review of E04) | { $destination }: the file { $file } is also another copy, of this document or of one that was sent. Pointsman will leave it. | { $destination } : le fichier { $file } est aussi une autre copie, de ce document ou d'un document envoyé. Pointsman le laissera. |
| `undo-copy-unchecked` (2026-12-14, second review of E04) | { $destination }: Pointsman could not check whether the file { $file } is also another copy. It will leave it. | { $destination } : Pointsman n'a pas pu vérifier si le fichier { $file } est aussi une autre copie. Il le laissera. |
| `routing-refused-uncertain-folder` (2026-12-14, review of E04) | Not routed. Pointsman cannot tell yet what became of the copy in { $destination }, because its destination does not answer, or an earlier removal there did not end. Nothing was copied. Check that the share is mounted. If somebody renamed or deleted the folder, create an empty one with the same name. Then choose again. | Non envoyé. Pointsman ne sait pas encore ce qu'est devenue la copie dans { $destination }, car sa destination ne répond pas, ou une suppression précédente n'y est pas terminée. Rien n'a été copié. Vérifiez que le partage est monté. Si quelqu'un a renommé ou supprimé le dossier, créez-en un vide du même nom. Puis choisissez à nouveau. |
| `routing-refused-copy-unconfirmed` (2026-12-14, review of E04) | Not routed yet. Pointsman cannot tell whether an earlier copy arrived in { $destination }: the folder is not there now, or it has no trace of the copy. Nothing was copied. Look for the copy, then answer below. | Pas encore envoyé. Pointsman ne sait pas si une copie précédente est arrivée dans { $destination } : le dossier n'y est pas maintenant, ou il n'a aucune trace de la copie. Rien n'a été copié. Cherchez la copie, puis répondez ci-dessous. |
| `routing-refused-copy-going` (2026-12-14, second review of E04) | Not routed. Pointsman is removing the file in { $destination } for another document, and this document counts on the same file. Nothing was copied. Choose again in a moment. If this stays, check that the folders of the destinations are there. | Non envoyé. Pointsman supprime le fichier dans { $destination } pour un autre document, et ce document compte sur le même fichier. Rien n'a été copié. Choisissez à nouveau dans un moment. Si cela dure, vérifiez que les dossiers des destinations sont là. |
| `document-unconfirmed-title` (2026-12-14, review of E04) | Copy not confirmed | Copie non confirmée |
| `document-unconfirmed` (2026-12-14, review of E04) | An earlier routing stopped just when it placed the copy in { $destination }. Pointsman does not know whether the copy arrived. It checks again when you choose an entry. | Un envoi précédent s'est arrêté juste quand il plaçait la copie dans { $destination }. Pointsman ne sait pas si la copie est arrivée. Il vérifie à nouveau quand vous choisissez une entrée. |
| `document-unconfirmed-prompt` (2026-12-14, review of E04) | A copy may already be in { $destination }, or wherever that folder is now. If the share is not mounted, mount it first: Pointsman then checks by itself. Otherwise look for the copy. If you go on, the document may be delivered twice. Your answer counts for this choice only. | Une copie est peut-être déjà dans { $destination }, ou là où ce dossier se trouve maintenant. Si le partage n'est pas monté, montez-le d'abord : Pointsman vérifie alors lui-même. Sinon, cherchez la copie. Si vous continuez, le document peut être livré deux fois. Votre réponse vaut pour ce choix seulement. |
| `discard-copy-unconfirmed` (2026-12-14, review of E04) | { $destination }: Pointsman does not know whether the copy arrived. It checks first. If it finds no trace of the copy, it discards the document all the same: a copy may then stay in that folder, wherever it is now. | { $destination } : Pointsman ne sait pas si la copie est arrivée. Il vérifie d'abord. S'il n'en trouve aucune trace, il écarte quand même le document : une copie peut alors rester dans ce dossier, où qu'il soit maintenant. |
| `undo-refused-folder-missing` (2026-12-14, review of E04) | this folder is not there. If the share is mounted, create an empty folder with the same name, then try again | ce dossier n'y est pas. Si le partage est monté, créez un dossier vide du même nom, puis réessayez |
| `configurator-destination-tag-choose-folder` (2026-12-14, E04) | folder chosen each time | dossier choisi à chaque fois |
| `configurator-destination-choose-folder` (2026-12-14, E04) | A person chooses a folder here for each document | Une personne choisit ici un dossier pour chaque document |
| `configurator-destination-choose-folder-help` (2026-12-14, E04) | The queue view then shows the folders inside the destination, as they are at that moment. Pointsman never creates, renames or deletes them. | La vue de la file montre alors les dossiers de la destination, tels qu'ils sont à ce moment. Pointsman ne les crée, ne les renomme et ne les supprime jamais. |
| `configurator-destination-subfolder` (2026-12-14, E04) | Subfolder of the chosen folder (optional) | Sous-dossier du dossier choisi (facultatif) |
| `configurator-destination-subfolder-help` (2026-12-14, E04) | The copy goes into this subfolder. Pointsman creates it when it is missing. Leave empty to deliver into the chosen folder itself. | La copie va dans ce sous-dossier. Pointsman le crée s'il manque. Laissez vide pour livrer dans le dossier choisi lui-même. |
| `configurator-destination-exclude` (2026-12-14, E04) | Folders that nobody can choose (optional) | Dossiers que personne ne peut choisir (facultatif) |
| `configurator-destination-exclude-help` (2026-12-14, E04) | One pattern per line, such as archive*. Names that start with a dot are never shown. | Un motif par ligne, par exemple archive*. Les noms qui commencent par un point ne sont jamais montrés. |
| `routing-running` | Routing { $file } to { $entry }… | Envoi de { $file } vers { $entry }… |
| `routing-done` | `{ $file } sent to { $entry }: { $count -> [one] 1 copy delivered and verified. *[other] { $count } copies delivered and verified. }` | `{ $file } envoyé vers { $entry } : { $count -> [one] { $count } copie déposée et vérifiée. *[other] { $count } copies déposées et vérifiées. }` |
| `routing-refused-missing` | Not routed. The destination { $destination } is missing. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } est introuvable. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-marker-missing` | Not routed. The destination { $destination } is not mounted: its marker file is missing. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } n'est pas montée : son fichier témoin manque. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-not-writable` | Not routed. Pointsman cannot write to the destination { $destination }. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne peut pas écrire dans la destination { $destination }. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-not-a-directory` | Not routed. The destination { $destination } is not a folder. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } n'est pas un dossier. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-staging-unusable` | Not routed. The staging folder of { $destination } cannot be used. Nothing was copied. The document stays in this queue. | Non envoyé. Le dossier de préparation de { $destination } est inutilisable. Rien n'a été copié. Le document reste dans cette file. |
| `routing-failed-io-error` | Not routed. The copy to { $destination } failed. The document stays in this queue. | Non envoyé. La copie vers { $destination } a échoué. Le document reste dans cette file. |
| `routing-failed-copy-left-missing` (changed 2026-12-14, review of E04) | `{ $consumer -> [takes] { $destination } already took its copy; Pointsman could not take it back. [keeps] The copy in { $destination } is no longer there, although files stay there: somebody may have moved, renamed or deleted it. *[other] The copy in { $destination } is gone; it may already have been taken. }` | `{ $consumer -> [takes] { $destination } a déjà pris sa copie ; Pointsman n'a pas pu la reprendre. [keeps] La copie dans { $destination } n'y est plus, alors que les fichiers y restent : quelqu'un l'a peut-être déplacée, renommée ou supprimée. *[other] La copie dans { $destination } a disparu ; elle a peut-être déjà été prise. }` |
| `routing-failed-copy-left-changed` | The copy { $file } in { $destination } now has other content; Pointsman left it in place. | La copie { $file } dans { $destination } a maintenant un autre contenu ; Pointsman l'a laissée en place. |
| `routing-failed-copy-left-io-error` | Pointsman could not remove the copy { $file } from { $destination }. Remove it by hand. | Pointsman n'a pas pu supprimer la copie { $file } de { $destination }. Supprimez-la à la main. |
| `routing-failed-copy-left-unchecked` (2026-12-14, second review of E04) | { $destination }: copy left in place. Pointsman could not check whether the file { $file } is also another copy. | { $destination } : copie laissée en place. Pointsman n'a pas pu vérifier si le fichier { $file } est aussi une autre copie. |
| `routing-failed-verify-mismatch` | Not routed. The copy to { $destination } did not match the original. The document stays in this queue. | Non envoyé. La copie vers { $destination } ne correspond pas à l'original. Le document reste dans cette file. |
| `routing-failed-name-exhausted` | Not routed. Pointsman found no free file name in { $destination }. The document stays in this queue. | Non envoyé. Pointsman n'a trouvé aucun nom de fichier libre dans { $destination }. Le document reste dans cette file. |
| `routing-failed-source-unreadable` | Not routed. Pointsman cannot read this document's stored file. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne peut pas lire le fichier enregistré de ce document. Rien n'a été copié. Le document reste dans cette file. |
| `routing-pending-long` | Still routing. This page updates when the routing ends. | Envoi en cours. Cette page se met à jour à la fin de l'envoi. |
| `routing-already-routed` | This document is no longer in this queue: it was routed, or is being routed, from another screen. | Ce document n'est plus dans cette file : il a été envoyé, ou est en cours d'envoi, depuis un autre écran. |
| `routing-refused-config-invalid` | Not routed. The active configuration has errors, so Pointsman routes nothing until they are fixed. The document stays in this queue. | Non envoyé. La configuration active contient des erreurs ; Pointsman n'envoie rien tant qu'elles ne sont pas corrigées. Le document reste dans cette file. |
| `routing-incomplete` | Pointsman restarted during this routing. The document is back in this queue, partly delivered. Finished copies stay in place: { $copies }. Routing it again with the same entry delivers only the missing copies. | Pointsman a redémarré pendant cet envoi. Le document est de retour dans cette file, partiellement livré. Les copies terminées restent en place : { $copies }. L'envoyer à nouveau avec la même entrée ne livre que les copies manquantes. |
| `document-last-refused` | Last routing refused on { $time } ({ $destination }): { $reason }. | Dernier envoi refusé le { $time } ({ $destination }) : { $reason }. |
| `document-last-failed` | Last routing failed on { $time } ({ $destination }): { $reason }. | Dernier envoi échoué le { $time } ({ $destination }) : { $reason }. |
| `document-last-incomplete` | Last routing interrupted by a restart on { $time }. Finished copies stay in place. | Dernier envoi interrompu par un redémarrage le { $time }. Les copies terminées restent en place. |
| `configurator-active-revision` | Active revision { $number } · saved { $time } · by { $actor } | Révision active { $number } · enregistrée le { $time } · par { $actor } |
| `configurator-saved` | Saved. Active revision is now { $number }. | Enregistré. La révision active est maintenant la { $number }. |
| `configurator-errors-summary` | The configuration was not saved. Fix { $count } errors: | La configuration n'a pas été enregistrée. Corrigez { $count } erreurs : |
| `config-ref-destination` | The destination { $id } does not exist. | La destination { $id } n'existe pas. |
| `config-ref-queue` | The queue { $id } does not exist. | La file { $id } n'existe pas. |
| `config-id-duplicate` | Another { $kind } already uses the id { $id }. | Un autre élément de type { $kind } utilise déjà l'identifiant { $id }. |
| `config-label-duplicate` | Another entry of queue { $queue } already uses the label { $label }. | Une autre entrée de la file { $queue } utilise déjà le libellé { $label }. |
| `config-path-loop` | This creates a loop: { $path } and the input { $input } are the same folder, or one lies inside the other, so copies would come back as new documents. | Ceci crée une boucle : { $path } et l'entrée { $input } sont le même dossier, ou l'un est dans l'autre ; les copies reviendraient comme nouveaux documents. |
| `config-path-missing-now` | This folder does not exist now. Routes to it will be refused until it exists. | Ce dossier n'existe pas actuellement. Les envois vers lui seront refusés tant qu'il n'existe pas. |
| `config-route-no-copy` | The route must copy to at least one destination. | L'envoi doit copier vers au moins une destination. |
| `config-state-in-use` | { $kind } { $id } cannot be removed or renamed: { $count } documents still need it (queued, held, routing, or partly delivered there). | { $kind } { $id } ne peut pas être supprimé ni renommé : { $count } documents en ont encore besoin (en file, retenus, en cours d'envoi, ou partiellement livrés là). |
| `config-revision-stale` | The configuration changed since this form was opened (revision { $base } → { $active }). | La configuration a changé depuis l'ouverture de ce formulaire (révision { $base } → { $active }). |
| `configurator-reload` | Reload | Recharger |
| `configurator-invalid-active` | The active configuration has errors. Pointsman takes no new file and routes nothing until they are fixed. | La configuration active contient des erreurs. Pointsman ne prend aucun nouveau fichier et n'envoie rien tant qu'elles ne sont pas corrigées. |
| `configurator-route-release` | Release the original | Libérer l'original |
| `configurator-route-add-copy` | Add a copy step | Ajouter une copie |
| `import-too-large` | This file is larger than 1 MiB and was not checked. | Ce fichier dépasse 1 Mio et n'a pas été vérifié. |
| `import-check` | Check file | Vérifier le fichier |
| `import-error-line` | Line { $line }, { $key }: { $message } | Ligne { $line }, { $key } : { $message } |
| `import-replace-warning` | Importing replaces the whole active configuration. | L'import remplace toute la configuration active. |
| `import-replace` | Replace the active configuration | Remplacer la configuration active |
| `import-no-change` | No change from the active configuration. | Aucune différence avec la configuration active. |
| `export-active` | Export the active configuration | Exporter la configuration active |
| `firstrun-title` | Set up Pointsman | Configurer Pointsman |
| `firstrun-or-import` | Or import a configuration file | Ou importer un fichier de configuration |
| `firstrun-ready` | Pointsman is ready. A document dropped into { $input } appears in its queue once it has stopped changing for the time set for that folder. | Pointsman est prêt. Un document déposé dans { $input } apparaît dans sa file quand il n'a plus changé pendant le temps réglé pour ce dossier. |
| `input-unavailable` | The input { $input } is unavailable: { $reason }. Other inputs keep working. | L'entrée { $input } est indisponible : { $reason }. Les autres entrées continuent de fonctionner. |
| `input-source-kept` | Pointsman cannot delete files from the input { $input }: { $reason }. Documents are taken, but their source files stay. | Pointsman ne peut pas supprimer les fichiers de l'entrée { $input } : { $reason }. Les documents sont pris, mais leurs fichiers source restent. |
| `queue-download` | Download | Télécharger |
| `queue-file-unreadable` | The file cannot be read. | Le fichier ne peut pas être lu. |
| `history-title` | Recent routings | Envois récents |
| `history-empty` | No routing yet. | Aucun envoi pour l'instant. |
| `input-error-unreadable-name` | The input { $input } holds a file whose name is not valid text (UTF-8). Pointsman skips that file; rename it to have it taken. | L'entrée { $input } contient un fichier dont le nom n'est pas un texte valide (UTF-8). Pointsman ignore ce fichier ; renommez-le pour qu'il soit pris. |
| `request-cross-site-refused` | This change was refused because it did not come from a Pointsman page. Nothing changed. Reload the page and try again. | Cette modification a été refusée, car elle ne venait pas d'une page de Pointsman. Rien n'a changé. Rechargez la page et réessayez. |
| `server-unreachable` | Pointsman does not answer. Check the network, then look in "Recent routings" whether the document was routed. | Pointsman ne répond pas. Vérifiez le réseau, puis regardez dans « Envois récents » si le document a été envoyé. |

### Microcopy added after the reviews (2026-12-11)

Same rules as above. `{ $consumer }` takes `takes`, `keeps` or `unknown` (the destination's behaviour). `{ $age }` is formatted by the template (minutes, hours, days) before it reaches Fluent; `{ $time }` is a local time or date-time. Keys for validation warnings follow the contract rule `config-<code>`; codes and routes come from Winston's contract (read 2026-12-11, 22:39), which already lists these keys.

| Key | English | French |
| --- | --- | --- |
| `configurator-destination-path-help` | The folder that receives the copies. Pointsman never creates it. | Le dossier qui reçoit les copies. Pointsman ne le crée jamais. |
| `configurator-destination-consumer` | What happens to files here | Ce que deviennent les fichiers ici |
| `configurator-destination-consumer-takes` | The receiving application takes each file away | L'application qui reçoit enlève chaque fichier |
| `configurator-destination-consumer-keeps` | Files stay in the folder | Les fichiers restent dans le dossier |
| `configurator-destination-consumer-unknown` | Not known | Inconnu |
| `configurator-destination-consumer-help` | Pointsman uses this to word its reports and to decide what it may clean up after a failed routing. When unsure, keep "Not known": Pointsman then treats every copy here as possibly taken. | Pointsman s'en sert pour formuler ses comptes rendus et pour savoir ce qu'il peut nettoyer après un envoi échoué. En cas de doute, gardez « Inconnu » : Pointsman considère alors que chaque copie ici a peut-être été prise. |
| `configurator-destination-tag-takes` | takes files | enlève les fichiers |
| `configurator-destination-tag-keeps` | keeps files | garde les fichiers |
| `configurator-destination-tag-unknown` | not known | inconnu |
| `configurator-destination-allow-delete` | Pointsman may remove its own unchanged copies here without asking | Pointsman peut supprimer ici ses propres copies inchangées sans demander |
| `configurator-destination-allow-delete-help` | Only after a failed routing (and, later, an undo). Leave it off if anything besides the receiving application relies on files here. When off, Pointsman leaves the copy and asks a person. | Seulement après un envoi échoué (et, plus tard, une annulation). Laissez décoché si autre chose que l'application qui reçoit s'appuie sur les fichiers d'ici. Décoché, Pointsman laisse la copie et demande à une personne. |
| `config-allow-delete-not-takes` | Files here may be someone's record. Pointsman will remove its unchanged copies after a failed routing without asking anyone. | Les fichiers d'ici peuvent servir de pièces à quelqu'un. Pointsman supprimera ses copies inchangées après un envoi échoué sans demander à personne. |
| `configurator-destination-tag-removes` | removes without asking | supprime sans demander |
| `configurator-destination-collision` | When a file with the same name is already there | Quand un fichier du même nom s'y trouve déjà |
| `configurator-destination-collision-suffix` | Add a number: invoice (2).pdf | Ajouter un numéro : facture (2).pdf |
| `configurator-destination-collision-refuse` | Do not deliver: the routing fails | Ne pas livrer : l'envoi échoue |
| `configurator-destination-collision-help` | Pointsman never overwrites a file. Choose "Do not deliver" if the receiving application cannot cope with a changed name. | Pointsman n'écrase jamais un fichier. Choisissez « Ne pas livrer » si l'application qui reçoit ne supporte pas un nom modifié. |
| `configurator-destination-marker` | Marker file (optional) | Fichier témoin (facultatif) |
| `configurator-destination-marker-inside` | In this folder | Dans ce dossier |
| `configurator-destination-marker-parent` | In the folder above it | Dans le dossier parent |
| `configurator-destination-marker-help` | While the marker file is missing, Pointsman refuses to route here: it shows the share is not mounted. If the receiving application picks up or removes unknown files, put the marker in the folder above. | Tant que le fichier témoin manque, Pointsman refuse d'envoyer ici : cela montre que le partage n'est pas monté. Si l'application qui reçoit prend ou supprime les fichiers inconnus, placez le témoin dans le dossier parent. |
| `configurator-destination-marker-resolved` | Pointsman looks for { $path } | Pointsman cherche { $path } |
| `configurator-destination-staging` | Staging folder (optional) | Dossier de préparation (facultatif) |
| `configurator-destination-staging-help` | Pointsman writes each copy here first and moves it into the destination only when it is complete and verified. Use a folder next to the destination, not inside it, if the receiving application also looks into subfolders. | Pointsman écrit d'abord chaque copie ici et ne la place dans la destination qu'une fois complète et vérifiée. Utilisez un dossier à côté de la destination, pas à l'intérieur, si l'application qui reçoit regarde aussi les sous-dossiers. |
| `config-staging-inside-destination` | The staging folder lies inside the destination. An application that also watches subfolders may pick up unfinished copies. A folder next to the destination is safer. | Le dossier de préparation se trouve dans la destination. Une application qui surveille aussi les sous-dossiers pourrait prendre des copies inachevées. Un dossier à côté de la destination est plus sûr. |
| `routing-done-meaning` | Delivered and verified: each file is in its folder and matches the original. Whether the receiving application accepted it is checked in that application. | Déposé et vérifié : chaque fichier est dans son dossier et identique à l'original. Son acceptation par l'application qui reçoit se vérifie dans cette application. |
| `routing-done-remaining` | `{ $file } sent to { $entry }: { $count -> [one] 1 remaining copy delivered and verified. The others were delivered earlier. *[other] { $count } remaining copies delivered and verified. The others were delivered earlier. }` | `{ $file } envoyé vers { $entry } : { $count -> [one] { $count } copie manquante déposée et vérifiée. Les autres avaient été livrées auparavant. *[other] { $count } copies manquantes déposées et vérifiées. Les autres avaient été livrées auparavant. }` |
| `routing-copy-removed` | { $destination }: copy removed | { $destination } : copie supprimée |
| `routing-copy-failed` | { $destination }: copy failed | { $destination } : copie échouée |
| `routing-copy-not-attempted` | { $destination }: not attempted | { $destination } : pas tenté |
| `routing-copy-delivered` (changed 2026-12-14, review of E04) | `{ $consumer -> [takes] { $destination }: delivered and verified [keeps] { $destination }: delivered and verified *[other] { $destination }: delivered and verified; it may already have been taken }` | `{ $consumer -> [takes] { $destination } : déposée et vérifiée [keeps] { $destination } : déposée et vérifiée *[other] { $destination } : déposée et vérifiée ; elle a peut-être déjà été prise }` |
| `routing-copy-left-kept` (changed 2026-12-14, review of E04) | `{ $consumer -> [keeps] { $destination }: copy left in place. Files stay there, so somebody may already rely on it; Pointsman does not remove copies here without a person's confirmation. *[other] { $destination }: copy left in place. It may already have been taken; Pointsman does not remove copies here without a person's confirmation. }` | `{ $consumer -> [keeps] { $destination } : copie laissée en place. Les fichiers y restent, et quelqu'un s'appuie peut-être déjà dessus ; Pointsman ne supprime pas de copie ici sans la confirmation d'une personne. *[other] { $destination } : copie laissée en place. Elle a peut-être déjà été prise ; Pointsman ne supprime pas de copie ici sans la confirmation d'une personne. }` |
| `routing-copy-remove` | Remove this copy… | Supprimer cette copie… |
| `routing-copy-remove-prompt` (changed 2026-12-14, review of E04) | `{ $consumer -> [keeps] Remove { $file } from { $destination }? Files stay there, so somebody may already rely on it. Remove it only if nobody needs it. *[other] Remove { $file } from { $destination }? It may already have been taken. Remove it only if nobody has used it. }` | `{ $consumer -> [keeps] Supprimer { $file } de { $destination } ? Les fichiers y restent, et quelqu'un s'appuie peut-être déjà dessus. Ne le supprimez que si personne n'en a besoin. *[other] Supprimer { $file } de { $destination } ? Elle a peut-être déjà été prise. Ne la supprimez que si personne ne l'a utilisée. }` |
| `routing-copy-remove-confirm` | Remove the copy | Supprimer la copie |
| `routing-copy-remove-keep` | Keep it | La garder |
| `routing-copy-removed-by-person` | { $destination }: copy removed by { $actor } | { $destination } : copie supprimée par { $actor } |
| `routing-failed-name-taken` | Not routed. A different file named { $file } is already in { $destination }, and this destination does not accept a changed name. The document stays in this queue. | Non envoyé. Un autre fichier nommé { $file } se trouve déjà dans { $destination }, et cette destination n'accepte pas de nom modifié. Le document reste dans cette file. |
| `routing-failed-name-taken.short` | name already taken | nom déjà pris |
| `document-partial-title` | Partly delivered | Partiellement livré |
| `document-partial` | Routed with { $entry } on { $time }, but not finished. Delivered: { $delivered }. Missing: { $missing }. | Envoyé avec { $entry } le { $time }, mais pas terminé. Livré : { $delivered }. Manquant : { $missing }. |
| `document-partial-same-entry` | `{ $count -> [0] Every copy was delivered earlier; copies nothing *[other] Delivers only the missing copies ({ $count }) }` | `{ $count -> [0] Toutes les copies ont déjà été livrées ; ne copie rien *[other] Ne livre que les copies manquantes ({ $count }) }` |
| `document-partial-other-entry-warning` | The copies already delivered stay recorded against this document. Choose for each one, then route to { $entry }. | Les copies déjà livrées restent inscrites pour ce document. Choisissez pour chacune, puis envoyez vers { $entry }. |
| `document-partial-copy-leave` | Leave it | La laisser |
| `document-partial-copy-remove` | Remove it if unchanged | La supprimer si elle est inchangée |
| `document-route-anyway` | Route anyway | Envoyer quand même |
| `document-route-cancel` | Cancel | Annuler |
| `document-held-duplicate-title` | Held: same content already routed | Retenu : même contenu déjà envoyé |
| `document-held-duplicate` | A file with the same content was routed on { $time } with { $entry } (file { $file }). Routing it again may deliver it twice. | Un fichier au contenu identique a été envoyé le { $time } avec { $entry } (fichier { $file }). L'envoyer à nouveau risque de le livrer deux fois. |
| `document-held-duplicate-queued` | A file with the same content is already waiting in { $queue } (file { $file }). Routing both may deliver it twice. | Un fichier au contenu identique attend déjà dans { $queue } (fichier { $file }). Envoyer les deux risque de le livrer deux fois. |
| `document-held-earlier-link` | See the earlier routing | Voir l'envoi précédent |
| `document-held-confirm-prompt` | Route to { $entry } although the same content was already routed? | Envoyer vers { $entry } bien que le même contenu ait déjà été envoyé ? |
| `document-held-discard` (not built in E02, E02-OQ-24) | Discard as duplicate | Écarter comme doublon |
| `document-claimed-by-other` | Read-only. { $actor } has this document open until { $time }. | Lecture seule. { $actor } a ouvert ce document jusqu'à { $time }. |
| `document-claimed-by-other-screen` | Read-only. This document is open on another screen until { $time }. | Lecture seule. Ce document est ouvert sur un autre écran jusqu'à { $time }. |
| `document-claimed-next` | Show the next document | Afficher le document suivant |
| `document-claimed-free` | This document is free now. | Ce document est libre maintenant. |
| `document-claimed-open` | Open it | L'ouvrir |
| `document-held-restore-title` | Verify before routing | À vérifier avant l'envoi |
| `document-held-restore` | Pointsman was restored from a backup taken on { $time }. This document may have been routed after that backup. Check its destinations before you route it. | Pointsman a été restauré à partir d'une sauvegarde du { $time }. Ce document a peut-être été envoyé après cette sauvegarde. Vérifiez ses destinations avant de l'envoyer. |
| `document-held-restore-confirm` | I checked the destinations: route to { $entry }. | J'ai vérifié les destinations : envoyer vers { $entry }. |
| `document-route` | Route | Envoyer |
| `restore-held-notice` | { $count } documents are held after a restore. Each needs a check before routing. | { $count } documents sont retenus après une restauration. Chacun doit être vérifié avant l'envoi. |
| `overview-count` | { $count } documents | { $count } documents |
| `overview-oldest` | Oldest waiting: { $age } | Le plus ancien attend depuis { $age } |
| `overview-held` | { $count } held | { $count } retenus |
| `overview-partial` | { $count } partly delivered | { $count } partiellement livrés |
| `queue-count-oldest` | { $count } documents · oldest waiting { $age } | { $count } documents · le plus ancien attend depuis { $age } |
| `input-status-title` | Inputs | Entrées |
| `input-status-available` | Available | Disponible |
| `input-not-taken` | { $count } files present but not taken | { $count } fichiers présents mais non pris |
| `input-not-taken-zero-byte` | { $count } empty (0 bytes) | { $count } vides (0 octet) |
| `input-not-taken-subfolder` | { $count } in subfolders | { $count } dans des sous-dossiers |
| `input-not-taken-ignored` | { $count } with an ignored name | { $count } au nom ignoré |
| `input-not-taken-unreadable-name` | { $count } with an unreadable name | { $count } au nom illisible |
| `input-not-taken-possibly-incomplete` | { $count } possibly incomplete | { $count } peut-être incomplets |
| `input-not-taken-help` | Pointsman leaves these files where they are. Move, rename or remove them in the input folder. | Pointsman laisse ces fichiers où ils sont. Déplacez-les, renommez-les ou supprimez-les dans le dossier d'entrée. |
| `data-space-low` | Pointsman's data folder has { $free } left. Below { $threshold }, Pointsman takes no new file. | Le dossier de données de Pointsman n'a plus que { $free } de libre. En dessous de { $threshold }, Pointsman ne prend plus de nouveau fichier. |
| `data-space-paused` | Pointsman's data folder has only { $free } left, so Pointsman takes no new file. Documents already in queues can still be routed. | Le dossier de données de Pointsman n'a plus que { $free } de libre ; Pointsman ne prend donc plus de nouveau fichier. Les documents déjà en file peuvent encore être envoyés. |
| `history-outcome-partial` | partly delivered | partiellement livré |
| `history-outcome-remaining` | remaining copies | copies manquantes |
| `history-confirmed-by` | confirmed by { $actor } | confirmé par { $actor } |
| `config-staging-other-mount` | The staging folder is not under the same mount as the destination; routings to it will be refused. Mount one parent folder that holds both. | Le dossier de préparation n'est pas sur le même montage que la destination ; les envois vers elle seront refusés. Montez un seul dossier parent qui contient les deux. |
| `config-staging-inside-watched-destination` | The staging folder { $path } lies inside the destination, and the application there also watches subfolders: it would pick up unfinished copies. Use a folder next to the destination. | Le dossier de préparation { $path } se trouve dans la destination, et l'application qui reçoit surveille aussi les sous-dossiers : elle prendrait des copies inachevées. Utilisez un dossier à côté de la destination. |
| `config-value-allowed` | { $key } must be one of: { $allowed }. | { $key } doit valoir l'une de ces valeurs : { $allowed }. |
| `config-time-invalid` | { $key } must be a time of day written HH:MM. | { $key } doit être une heure écrite HH:MM. |
| `config-file-mode-invalid` | The file mode { $value } must be three or four octal digits that give the owner read and write. | Le mode de fichier { $value } doit compter trois ou quatre chiffres octaux qui donnent au propriétaire la lecture et l'écriture. |
| `configurator-destination-watches-subfolders` | The application also looks into subfolders | L'application regarde aussi dans les sous-dossiers |
| `configurator-destination-watches-subfolders-help` | Tick this if the receiving application also picks up files in subfolders. Pointsman then refuses a staging folder inside the destination. | Cochez si l'application qui reçoit prend aussi les fichiers des sous-dossiers. Pointsman refuse alors un dossier de préparation placé dans la destination. |
| `configurator-destination-advanced` | Advanced | Avancé |
| `configurator-destination-file-mode` | File mode (optional) | Mode des fichiers (facultatif) |
| `configurator-destination-file-mode-help` | Permissions given to each copy, so the receiving application can read and remove it. Leave empty to keep Pointsman's default. | Droits donnés à chaque copie, pour que l'application qui reçoit puisse la lire et la supprimer. Laissez vide pour garder le réglage par défaut de Pointsman. |
| `configurator-destination-file-group` | File group (optional) | Groupe des fichiers (facultatif) |
| `configurator-destination-file-group-help` | Numeric group given to each copy. Pointsman's container must belong to it. | Groupe numérique donné à chaque copie. Le conteneur de Pointsman doit en faire partie. |
| `configurator-destination-copy-timeout` | Time limit per copy (seconds) | Délai par copie (secondes) |
| `configurator-destination-copy-timeout-help` | A copy that takes longer fails, so a share that stopped answering does not block every routing. | Une copie qui dure plus longtemps échoue, pour qu'un partage qui ne répond plus ne bloque pas tous les envois. |
| `configurator-input-check-complete` | Check that PDF and JPEG files are complete | Vérifier que les fichiers PDF et JPEG sont complets |
| `configurator-input-check-complete-help` | A file that does not end like a complete file stays in the input and is checked again at each scan, so a scan or upload still in progress is not taken. | Un fichier qui ne se termine pas comme un fichier complet reste dans l'entrée et est revérifié à chaque passage ; un scan ou un transfert encore en cours n'est donc pas pris. |
| `configurator-input-reappear` | Delete again a file that comes back within (days) | Supprimer à nouveau un fichier qui revient dans les (jours) |
| `configurator-input-reappear-help` | Some sync tools put a deleted file back. Pointsman deletes such a file again, without a new document, if it is identical to one it took. 0 turns this off. | Certains outils de synchronisation remettent un fichier supprimé. Pointsman supprime à nouveau un tel fichier, sans nouveau document, s'il est identique à un fichier déjà pris. 0 désactive ce contrôle. |
| `configurator-settings` | Settings | Réglages |
| `configurator-settings-min-free` | Minimum free space for Pointsman's data (MiB) | Espace libre minimum pour les données de Pointsman (Mio) |
| `configurator-settings-min-free-help` | Below this, Pointsman takes no new file and skips the nightly snapshot. A warning shows below twice this value. | En dessous, Pointsman ne prend plus de nouveau fichier et saute l'instantané de la nuit. Un avertissement apparaît en dessous du double de cette valeur. |
| `configurator-settings-snapshot` | Write a snapshot each night | Écrire un instantané chaque nuit |
| `configurator-settings-snapshot-help` | A consistent copy of Pointsman's database and documents, for your backup to save. The restore procedure uses it. | Une copie cohérente de la base et des documents de Pointsman, que votre sauvegarde conserve. La procédure de restauration s'en sert. |
| `configurator-settings-snapshot-at` | Snapshot time | Heure de l'instantané |
| `configurator-settings-snapshot-at-help` | Local time of the container, written HH:MM. | Heure locale du conteneur, au format HH:MM. |
| `configurator-settings-snapshot-off` | Without a snapshot, a lost data folder loses every document still waiting. | Sans instantané, la perte du dossier de données fait perdre tous les documents en attente. |
| `snapshot-failed` | Last night's snapshot failed ({ $reason }). The last good snapshot is from { $time }. | L'instantané de cette nuit a échoué ({ $reason }). Le dernier instantané réussi date du { $time }. |
| `overview-routing-running` | Routing in progress for { $age } | Envoi en cours depuis { $age } |
| `routing-failed-timeout` | Not routed. The copy to { $destination } took too long and was stopped. The document stays in this queue. | Non envoyé. La copie vers { $destination } a pris trop de temps et a été arrêtée. Le document reste dans cette file. |
| `routing-failed-timeout.short` | copy took too long | copie trop longue |
| `routing-failed-publish-unsupported` | Not routed. The folder of { $destination } does not allow Pointsman to place a finished copy safely. Nothing was left there. The document stays in this queue. | Non envoyé. Le dossier de { $destination } ne permet pas à Pointsman de déposer une copie terminée en toute sécurité. Rien n'y a été laissé. Le document reste dans cette file. |
| `routing-failed-publish-unsupported.short` | folder does not allow a safe copy | dossier sans dépôt sûr |
| `routing-refused-hold-unconfirmed` | Not routed. This document is held and needs your confirmation first. Nothing was copied. | Non envoyé. Ce document est retenu et demande d'abord votre confirmation. Rien n'a été copié. |
| `routing-refused-hold-unconfirmed.short` | held, not confirmed | retenu, non confirmé |
| `routing-refused-copy-undecided` | Not routed. Choose what happens to each copy already delivered, then route again. Nothing was copied. | Non envoyé. Choisissez ce que deviennent les copies déjà livrées, puis envoyez à nouveau. Rien n'a été copié. |
| `routing-refused-copy-undecided.short` | delivered copies need a decision | copies livrées à décider |
| `routing-running-long` | A routing has been running for { $minutes } minutes. Other routings wait until it ends. | Un envoi dure depuis { $minutes } minutes. Les autres envois attendent qu'il se termine. |
| `routing-copy-already-there` | { $destination }: the same file was already there | { $destination } : le même fichier s'y trouvait déjà |
| `overview-queues` | Queues | Files |
| `queue-entries` | Entries | Entrées |
| `routing-details` | Details | Détails |
| `configurator-destination-title` | Destination | Destination |
| `configurator-label` | Label | Libellé |
| `configurator-destination-path` | Folder | Dossier |
| `configurator-save` | Save | Enregistrer |
| `configurator-cancel` | Cancel | Annuler |
| `nav-recent-routings` | Recent routings | Envois récents |
| `nav-incidents` (reserved, E03/E06) | Incidents | Incidents |
| `nav-security-events` (reserved, E06) | Security events | Événements de sécurité |
| `nav-journal-export` (reserved, E06) | Export the journal | Exporter le journal |
| `queue-trash` (2026-12-14: not built; E03 has `discard-ask`, "Discard…" / "Écarter…") | Move to trash… | Mettre à la corbeille… |

**Short reasons for the document header.** `document-last-refused` and `document-last-failed` take `{ $reason }`, the `.short` Fluent attribute of the outcome's code key (for example `routing-refused-missing.short`). The full messages above stay for the banner; the header needs a phrase, not a sentence. `{ $destination }` is the destination label, or its id; `routing-refused-config-invalid` and `source-unreadable` have no destination, and then the parenthesis is left out (Fluent selector on an empty argument).

| Attribute | English | French |
| --- | --- | --- |
| `routing-refused-missing.short` | folder missing | dossier introuvable |
| `routing-refused-marker-missing.short` | share not mounted (marker file missing) | partage non monté (fichier témoin absent) |
| `routing-refused-not-a-directory.short` | not a folder | n'est pas un dossier |
| `routing-refused-not-writable.short` | not writable | écriture impossible |
| `routing-refused-staging-unusable.short` | staging folder unusable | dossier de préparation inutilisable |
| `routing-refused-config-invalid.short` | configuration has errors | configuration en erreur |
| `routing-failed-io-error.short` | copy failed | copie échouée |
| `routing-failed-verify-mismatch.short` | copy did not match the original | copie différente de l'original |
| `routing-failed-name-exhausted.short` | no free file name | aucun nom de fichier libre |
| `routing-failed-source-unreadable.short` | stored file unreadable | fichier enregistré illisible |

Plurals ("1 copy delivered and verified" / "2 copies delivered and verified"; French "1 copie déposée et vérifiée") use Fluent selectors; the table shows the plural form only. Developers add the singular variant in the `.ftl` files.

**Added or changed with S3 (2026-12-13).** `server-unreachable` no longer says that nothing was routed: when the connection drops, the page cannot know. The `document-last-*` texts take a date and a time.

| Key | English | French |
| --- | --- | --- |
| `routing-waiting` | { $file } waits for its turn to be routed to { $entry }: another document is being routed. | { $file } attend son tour pour être envoyé vers { $entry } : un autre document est en cours d'envoi. |
| `routing-done-earlier` | { $file } sent to { $entry }: every copy had been delivered earlier. Nothing was copied now. | { $file } envoyé vers { $entry } : toutes les copies avaient été livrées auparavant. Rien n'a été copié maintenant. |
| `routing-done-meaning-earlier` | Delivered and verified: each file was complete in its folder and matched the original when Pointsman delivered it. Whether the receiving application accepted it is checked in that application. | Déposé et vérifié : chaque fichier était complet dans son dossier et identique à l'original quand Pointsman l'a livré. Son acceptation par l'application qui reçoit se vérifie dans cette application. |
| `routing-incomplete-no-copy` | Pointsman restarted during this routing. The document is back in this queue. | Pointsman a redémarré pendant cet envoi. Le document est de retour dans cette file. |
| `routing-broken` | Pointsman could not finish this routing because of an internal error. The document returns to its queue. The log of the container tells more. | Pointsman n'a pas pu terminer cet envoi à cause d'une erreur interne. Le document revient dans sa file. Le journal du conteneur en dit plus. |
| `routing-not-found` | There is no such routing. | Cet envoi n'existe pas. |
| `routing-over` | Pointsman no longer routes documents because of an internal error. Restart its container. The log of the container tells more. | Pointsman n'envoie plus de documents à cause d'une erreur interne. Redémarrez son conteneur. Le journal du conteneur en dit plus. |
| `routing-refused-uncertain` | Not routed. Pointsman cannot tell yet whether { $destination } received its copy, because its folder is not available. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne sait pas encore si { $destination } a reçu sa copie, car son dossier n'est pas disponible. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-uncertain.short` | earlier copy not checked yet | copie précédente pas encore vérifiée |
| `routing-refused-entry-gone` | Not routed. This entry is no longer in the configuration. Nothing was copied. The document stays in this queue. | Non envoyé. Cette entrée n'est plus dans la configuration. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-entry-gone.short` | entry no longer exists | l'entrée n'existe plus |
| `routing-refused-claimed` | Not routed. This document is open on another screen. Nothing was copied. | Non envoyé. Ce document est ouvert sur un autre écran. Rien n'a été copié. |
| `routing-refused-claimed.short` | open on another screen | ouvert sur un autre écran |
| `routing-failed-removal` | Not routed. Pointsman could not remove the earlier copy in { $destination }. No new copy was made. The document stays in this queue. | Non envoyé. Pointsman n'a pas pu supprimer la copie précédente dans { $destination }. Aucune nouvelle copie n'a été faite. Le document reste dans cette file. |
| `routing-copy-earlier` | `{ $state -> [gone] { $destination }: delivered earlier and no longer there; not copied again [changed] { $destination }: delivered earlier and changed since; not copied again *[other] { $destination }: delivered earlier; not copied again }` | `{ $state -> [gone] { $destination } : livrée auparavant, elle n'y est plus ; pas copiée à nouveau [changed] { $destination } : livrée auparavant, elle a changé depuis ; pas copiée à nouveau *[other] { $destination } : livrée auparavant ; pas copiée à nouveau }` |
| `routing-copy-uncertain` | { $destination }: Pointsman cannot tell yet whether the copy arrived | { $destination } : Pointsman ne sait pas encore si la copie est arrivée |
| `routing-copy-not-ready` | { $destination }: { $reason } | { $destination } : { $reason } |
| `routing-copy-left` | { $destination }: earlier copy left in place | { $destination } : copie précédente laissée en place |
| `routing-copy-not-removed` | Pointsman could not check or remove the copy { $file } in { $destination }: its folder is not available, or the deletion failed. The copy stays recorded. Try again later. | Pointsman n'a pas pu vérifier ou supprimer la copie { $file } dans { $destination } : son dossier n'est pas disponible, ou la suppression a échoué. La copie reste inscrite. Réessayez plus tard. |
| `routing-copy-not-ours` | Pointsman did not create the file { $file } in { $destination }, so it left the file in place. | Pointsman n'a pas créé le fichier { $file } dans { $destination } ; il l'a laissé en place. |
| `routing-copy-busy` | Nothing was removed: this document is being routed, or another copy of it is being removed. Look at the document again. | Rien n'a été supprimé : ce document est en cours d'envoi, ou une autre de ses copies est en cours de suppression. Regardez à nouveau le document. |
| `document-held-taken-confirm-prompt` | Route to { $entry } although Pointsman took the same content before? | Envoyer vers { $entry } bien que Pointsman ait déjà pris le même contenu ? |
| `document-last-failed-no-destination` | Last routing failed on { $time }: { $reason }. | Dernier envoi échoué le { $time } : { $reason }. |
| `document-badge-refused` | Last routing refused | Dernier envoi refusé |
| `document-badge-failed` | Last routing failed | Dernier envoi échoué |
| `document-badge-incomplete` | Last routing interrupted | Dernier envoi interrompu |
| `document-badge-routing` | Being routed | En cours d'envoi |
| `history-time` | Time | Heure |
| `history-document` | Document | Document |
| `history-entry` | Entry | Entrée |
| `history-outcome` | Outcome | Issue |
| `history-actor` | By | Par |
| `history-outcome-running` | running | en cours |
| `history-outcome-done` | done | terminé |
| `history-outcome-refused` | refused | refusé |
| `history-outcome-failed` | failed | échoué |
| `history-outcome-incomplete` | interrupted by a restart | interrompu par un redémarrage |
| `history-older` | Older | Plus anciens |
| `history-routing-line` | { $entry } · { $time } · by { $actor } | { $entry } · { $time } · par { $actor } |
| `move-entry-opens` | opens { $queue } | ouvre { $queue } |
| `move-done` | Now in { $queue }. Nothing was copied. | Maintenant dans { $queue }. Rien n'a été copié. |
| `move-sent-back` | Back in { $queue }. Nothing was copied. | De retour dans { $queue }. Rien n'a été copié. |
| `move-came-from` | This document came from { $queue }. | Ce document vient de { $queue }. |
| `move-send-back` | Send back to { $queue } | Renvoyer vers { $queue } |
| `move-outdated` | Nothing was changed: the document or the configuration changed meanwhile. This is the current state. | Rien n'a été modifié : le document ou la configuration a changé entre-temps. Voici l'état actuel. |
| `move-busy` | Nothing was changed: this document is being routed, or another action on it is running. Look at the document again. | Rien n'a été modifié : ce document est en cours d'envoi, ou une autre action le concernant est en cours. Regardez à nouveau le document. |
| `move-claimed` | Nothing was changed: this document is open on another screen. | Rien n'a été modifié : ce document est ouvert sur un autre écran. |
| `move-config-invalid` | Nothing was changed. The active configuration has errors, so Pointsman moves nothing until they are fixed. | Rien n'a été modifié. La configuration active contient des erreurs ; Pointsman ne déplace rien tant qu'elles ne sont pas corrigées. |
| `configurator-entry-tag-opens` | opens a queue | ouvre une file |
| `configurator-entry-does` | What this entry does | Ce que fait cette entrée |
| `configurator-entry-does-route` | Copy the document | Copier le document |
| `configurator-entry-does-open` | Open another queue | Ouvrir une autre file |
| `configurator-entry-does-help` | Either it copies the document to the destinations of its route, or it moves the document to another queue for a second choice. It never does both: leave the other part at "Choose…". | Soit elle copie le document vers les destinations de son envoi, soit elle le déplace dans une autre file pour un second choix. Jamais les deux : laissez l'autre partie sur « Choisir… ». |
| `configurator-entry-opens` | Queue to open | File à ouvrir |
| `configurator-entry-opens-help` | The queue where the document waits for the next choice. Nothing is copied. | La file où le document attend le choix suivant. Rien n'est copié. |

## Component Patterns

Visual specs: [DESIGN.md#components](DESIGN.md#components).

| Component | Used in | Behavioural rules |
| --- | --- | --- |
| Entry button | Queue view | One tap routes. Label and one-line description; the description truncates at one line on screen and stays whole in the accessible name. Disabled while a routing request runs |
| Preview frame | Queue view | Same-origin `<iframe>` (PDF) or `<img>` (image) from `/documents/{id}/file` [ASSUMPTION: URL]. Never loads anything cross-origin |
| Result banner | Queue view | `aria-live="polite"`; one per routing; replaced by the next routing's banner; "Details" disclosure lists each destination |
| Document list panel | Queue view | Rows: file name, intake time, badge "Last routing refused" when it applies. Opens over the entry column; closes on choice or "Close" |
| Section list | Configurator | One row per object: label, id in mono, key facts (path, queue). "Add …" at the top |
| Object form | Configurator | Opens in place. Save and Cancel at the bottom; Remove at the bottom left, secondary style |
| Route editor | Entry form | Step rows with move up, move down, remove; fixed final "Release the original" row |
| Error summary | Object form, import | Top of the form; heading with the error count; each item links to its field or line; receives focus after a failed save |
| Checklist | First run | Four items; each item is a link to its section; check mark when done |
| Notice | Every page | Warning variant for an invalid active configuration; neutral variant for "routed from another screen" |
| Condition panel | Queue view, entry column top | One per document (precedence in [Document conditions](#document-conditions)); warning accent, icon, title, body, optional Details; holds the inline confirmation; `role="region"` with the title as its name |
| Inline confirmation | Condition panel, Details list of a banner | Replaces the triggering row in place; a sentence naming the action and its object, one primary or danger button and "Cancel"; focus moves to the sentence; Escape or "Cancel" restores the row; never a modal |
| Entry button, second line | Queue view, partly delivered document | The entry used last shows "Delivers only the missing copies (n)" under its description, in `{colors.ink}` |
| Consumer tag | Destination list row, Details lists | Short neutral tag: "takes files", "keeps files", "not known"; plus "removes without asking" when set |
| Input status panel | Queue overview | One row per input; state with icon and words; not-taken counts by reason; hidden when everything is fine |

## State Patterns

| Surface | State | Treatment |
| --- | --- | --- |
| Queue view | Cold load | Server-rendered page with document header and entries; the preview frame shows the `{colors.surface-sunken}` backdrop until the browser renders the PDF |
| Queue view | Empty queue | "Nothing waiting in À traiter." plus the hint about the quiet period. The page polls every 10 s (htmx) and shows the first document when one arrives |
| Queue view | No entries in queue | The document shows; the entry column shows `queue-no-entries` with a link to the configurator. INV-4: the document stays queued |
| Queue view | Routing running | Pending banner; entries and Skip disabled |
| Queue view | Done | Success banner; next document shown; the banner stays until the next action (Q-13) |
| Queue view | Done, a copy was already there (E02-REQ-91) | Success banner; the Details line of that destination reads `routing-copy-already-there`; that copy is never removed on any later rollback or removal |
| Queue view | Refused / failed | Danger banner; same document kept; entries enabled again |
| Queue view | Routed from another screen | Neutral notice; next document shown |
| Queue view | File type without preview | `queue-no-preview` in the frame and "Download" |
| Queue view | Document file unreadable | Frame shows "The file cannot be read."; entries stay enabled; a routing then fails with `source_unreadable` (arch-epic accepts this treatment; Q-9). The queue view checks the file before it renders the frame, so the frame never shows a raw 500 page |
| Queue overview | No queue configured | "No queue yet." and a link to the configurator |
| Queue overview, queue view, configurator | Input unavailable (E02-REQ-31) or source kept (E02-REQ-30) | Warning notice `input-unavailable` or `input-source-kept`; the Inputs list marks the input. Data from `intake::status()` (arch AD-26) |
| Queue view | Routing still running after 30 s | Pending banner gains `routing-pending-long`; the fragment polls `/routings/{id}` |
| Every page | Server unreachable (LAN, Wi-Fi drop) | htmx request error → danger notice `server-unreachable`; entries enabled again; nothing is assumed routed |
| Every page | Active configuration invalid | Warning notice with link to the configurator |
| Every page | Change refused by the same-site guard (E02-REQ-75) | Danger notice `request-cross-site-refused`; the form keeps its input; nothing changed. A person reaches this state only through a stale or foreign page, never by normal use |
| Queue overview, queue view, configurator | File name not valid UTF-8 in an input (E02-REQ-76) | Input status notice in error, `input-error-unreadable-name`; other files of the input keep coming |
| Queue view | Failed, copies left downstream | Danger banner with one line per copy and its reason; document stays, now partly delivered; "Remove this copy…" where removal needs a person |
| Queue view | Partly delivered | Condition panel; the last entry delivers only the missing copies on one tap; any other entry asks for confirmation |
| Queue view | Held duplicate (E02 minimal guard) | Condition panel with the earlier routing and its link; first entry tap asks "Route anyway"; no discard exit in E02 (E02-OQ-24) |
| Overview | Possibly incomplete file | Not a document: counted in the input status panel and checked again each scan (E02-REQ-99) |
| Queue view | Open on another screen (from E06) | Read-only: entries and Skip replaced by the panel and "Show the next document"; panel turns to "free now" when the claim expires. Cannot arise with one implicit actor |
| Queue view | Held after a restore | Condition panel "Verify before routing"; first entry tap asks for confirmation; every page shows `restore-held-notice` while any remain |
| Queue view | Removing a copy | Inline confirmation; removal only if the copy is unchanged; outcome line replaces the row |
| Queue overview | Files present but not taken | Input status panel with counts by reason and the help line |
| Every page | Low free space for Pointsman's data | Warning `data-space-low` below twice `min_free_mb`; danger `data-space-paused` when intake pauses below `min_free_mb` |
| Every page | Last snapshot failed | Warning `snapshot-failed` until a snapshot succeeds (E02-REQ-101) |
| Every page | Executor stalled | Warning `routing-running-long` with a link to the routing (E02-REQ-110, E02-REQ-111) |
| Queue view | Stale form for a held or partly delivered document | `routing-refused-hold-unconfirmed` or `routing-refused-copy-undecided`; the panel re-renders with its confirmation |
| Configurator | Destination with removal on and behaviour "keeps" or "Not known" | Warning `config-allow-delete-not-takes` under the checkbox; save allowed |
| Configurator | Staging folder inside the destination | Warning `config-staging-inside-destination`; save allowed. With "also looks into subfolders": error `config-staging-inside-watched-destination`, save refused |
| Configurator | Staging folder under another mount than its destination | Warning `config-staging-other-mount`; save allowed; routings to that destination refused with `routing-refused-staging-unusable` |
| Configurator | Snapshot turned off in Settings | Warning `configurator-settings-snapshot-off`; save allowed |
| Configurator | First run | Checklist header; nav reduced |
| Configurator | Validation error | Field errors and the error summary; input kept; no revision added |
| Configurator | Stale form | `config-revision-stale` with a Reload button |
| Configurator | Folder missing now | Warning under the path field; save allowed |
| Import | File with errors | Error list with lines and quoted TOML; nothing saved |
| Import | File not TOML, not UTF-8, or over 1 MiB | One error from the contract: `toml.syntax` with line and column, `toml.not_utf8`, or `import-too-large` |
| Import | Valid file | Summary and replace confirmation |
| Import | Same as active | `import-no-change` |
| Every surface | Permission denied | Not applicable in E02 (one implicit actor). E06 hides Configuration from users and shows a permission page (E06 owns the error page) |
| Every surface | Offline | Not applicable beyond "server unreachable": the UI keeps no offline state |

**Keyframes — routing in place (queue view):**

`K0 Document shown, entries enabled` → tap entry → `K1 Pending banner, entries disabled` → outcome →
`K2a Success banner + next document, entries enabled` or `K2b Danger banner + same document, entries enabled`.

## Interaction Primitives

- Tap or click. Every control is at least 44px high.
- Keyboard on the PC: Tab order is header, entries in order, Skip, then the preview. Enter or Space on a focused entry routes. [Q-10: digit shortcuts 1–9 for entries are not in E02.]
- No drag and drop anywhere (iPad).
- No modal dialog on the triage path. Confirmations in E02 are all inline: the import replace step, removing a copy left downstream, and the first entry tap on a held document or on a partly delivered document with another entry. A plain queued document never asks.
- Banned: hover-only controls, infinite scroll, auto-routing of any kind (INV-4).

## Accessibility Floor

No formal WCAG target is set for Pointsman; these are the practical floor for E02.

- Every form field has a visible label. Errors link to fields with `aria-describedby`.
- After a failed save, focus moves to the error summary.
- The result banner is an `aria-live="polite"` region.
- Status always has an icon and words, not colour alone.
- Text contrast of `{colors.ink}` and `{colors.ink-muted}` on `{colors.surface-raised}` is at least 4.5:1.
- The `<html lang>` attribute matches the language shown (`en` or `fr`).

## Responsive and Platform

| Width | Queue view | Configurator |
| --- | --- | --- |
| ≥ 1024px (PC, iPad landscape) | Preview left, entry column right (340px) | Section nav left, list and form right |
| 768–1023px (iPad portrait) | Header, preview at 60 vh, entries in two columns below | Sections as tabs on top; list then form stacked |
| < 768px | Same as 768px, stacked; not a supported device | Same |

iPad Safari: PDFs in an `<iframe>` may render page one only (spine open question). "Open in new tab" stays visible at every width. File import uses `<input type="file" accept=".toml">`, which opens the Files app.

## Key Flows

### Flow 1 — A user routes a scanned invoice (UJ-1)

Anna, a household user, on the iPad, Tuesday evening. She scanned an electricity invoice ten minutes ago.

1. Anna opens Pointsman. The overview opens the only queue, "À traiter", straight away.
2. The queue view shows the invoice, the oldest document, with its first page in the preview.
3. She reads the amount and the sender in the preview.
4. She taps "Comptabilité famille — Facture ou ticket du ménage : Kesh famille et Paperless".
5. The pending banner appears; the entries dim.
6. **Climax:** under a second later the banner reads "facture-2026-12.pdf sent to Comptabilité famille: 2 copies delivered and verified." and the next document is already in the preview.
7. She carries on with the next document.

Failure branch: the Kesh share is not mounted (UJ-4). Step 6 shows "Not routed. The destination Kesh famille is missing. Nothing was copied. The document stays in this queue." The invoice stays on screen. Anna taps "Skip to next document" and tells the administrator. (E10 "Alerts" adds the email.)

Edge: the scanner is still writing a long stack. The file does not appear until it is stable (INV-7); the empty state explains the wait.

### Flow 2 — The administrator sets up Pointsman on an empty database (first run)

The administrator, on the PC, just after installing the image.

1. The administrator opens Pointsman. Every URL shows "Set up Pointsman" with the four-step checklist.
2. The administrator adds the destination "Kesh famille", picks its folder below `/nas/`, and saves. "Saved. Active revision is now 1." Checklist item 1 gets a check.
3. The administrator adds the destination "Paperless" the same way.
4. The administrator adds the queue "À traiter".
5. The administrator adds the input "A_traiter", picks its folder and the queue "À traiter"; defaults 10 s and 60 s stay.
6. The administrator adds the entry "Comptabilité famille" with its description, queue "À traiter", and two copy steps: Kesh famille, then Paperless. "Release the original" closes the route.
7. **Climax:** the header reads "Pointsman is ready. A document dropped into A_traiter appears in its queue once it has stopped changing for the time set for that folder." The administrator drops a test PDF and routes it (Flow 1).

Failure branch: in step 6 the administrator removes the destination Kesh famille while the entry still uses it. The save is refused; the summary reads "Entry Comptabilité famille, step 1: the destination kesh-famille does not exist." with a link to the step row.

### Flow 3 — The administrator adds a route (UJ-5)

1. In Configuration → Entries, the administrator taps "Add an entry".
2. The administrator fills the label "Projets — à classer", the description, the queue, and one copy step to a new destination.
3. The destination does not exist yet; the select offers only existing destinations. The administrator cancels, adds the destination, then comes back. [Q-11: allow "New destination…" from inside the route editor? Not in E02.]
4. The administrator saves. "Saved. Active revision is now 12." The entry appears at the end of the queue's entry list on the next queue view.

### Flow 4 — Export, then import elsewhere

1. In Configuration → Import and export, the administrator taps "Export the active configuration" and keeps the file as a readable backup.
2. On a test install the administrator chooses the file and taps "Check file".
3. Pointsman shows "1 input, 2 destinations, 1 queue, 1 entry" and "Importing replaces the whole active configuration."
4. **Climax:** the administrator taps "Replace the active configuration"; "Imported. Active revision is now 1."

Failure branch: the file has a duplicate id. Pointsman lists "Line 14, entry.id: Another entry already uses the id compta-famille." with the line quoted. Nothing is saved.

### Flow 5 — A routing fails after one copy was taken, and is finished later

Anna, on the iPad. The destination "Archive" is set to "Not known", removal without asking off.

1. Anna taps "Comptabilité famille" (copies to Archive, then Kesh famille).
2. The copy to Archive is delivered and verified; the copy to Kesh famille fails because the share dropped mid-copy.
3. The banner reads "Not routed. The copy to Kesh famille failed. The document stays in this queue." Details: "Archive: copy left in place. It may already have been taken; Pointsman does not remove copies here without a person's confirmation." and "Kesh famille: copy failed".
4. The document stays on screen with the panel "Partly delivered. Delivered: Archive. Missing: Kesh famille." The entry "Comptabilité famille" now reads "Delivers only the missing copies (1)".
5. **Climax:** an hour later the share is back. Anna opens the queue, taps "Comptabilité famille" once; the banner reads "…: 1 remaining copy delivered and verified. The others were delivered earlier." and the next document shows.

Failure branch: Anna taps "Santé" instead. The panel asks "The copies already delivered stay recorded against this document. Choose for each one, then route to Santé." with "Archive: Leave it" preselected; she cancels.

## Requirement map

Requirement ids are John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md#requirements) (draft 1.4.0, last read 2026-12-12 at 10:56). Story names are his slice map.

| Requirements | Handle | Where in this spine | Story |
| --- | --- | --- | --- |
| E02-REQ-01 | Empty start | [First run](#first-run), Flow 2 | S1 |
| E02-REQ-02, E02-REQ-03 | Configurator scope, save adds a revision | [Configurator](#configurator) | S1 |
| E02-REQ-04 | Live revision | Non-UI; "Saved. Active revision is now n." | S1 |
| E02-REQ-05 to E02-REQ-12, E02-REQ-17, E02-REQ-61, E02-REQ-62 | Validation rules | [Configurator](#configurator) Save rules; [Microcopy](#microcopy) `config-*` || S4, S1 |
| E02-REQ-19 | Invalid at start | [Configurator](#configurator), [State Patterns](#state-patterns) || S4, S1 |
| E02-REQ-20 | Missing path warned | [Configurator](#configurator) Save rule 7 || S4, S1 |
| E02-REQ-21 | Marker file | Destination form; `routing-refused-marker-missing` | S1, S3 |
| E02-REQ-60 | Stale save refused | [Configurator](#configurator) Save rule 6 || S4, S1 |
| E02-REQ-63 | Configuration only | Nav bar and queue view show only configured objects | S1 |
| E02-REQ-13 to E02-REQ-16, E02-REQ-73 | Export, import, round trip, errors | [Import and export](#import-and-export), Flow 4 | S4 |
| E02-REQ-18 | Repair import | Non-UI (command line) | S4 |
| E02-REQ-22 to E02-REQ-29 | Intake | Non-UI; empty-state hint | S2 |
| E02-REQ-30, E02-REQ-31 | Undeletable source, unavailable input | Input status notice ([State Patterns](#state-patterns)) | S2 |
| E02-REQ-32, E02-REQ-33, E02-REQ-34 | Counts, oldest first, claim | Nav bar badges, [Queue view](#queue-view) rules 1 and 10 | S2 |
| E02-REQ-35, E02-REQ-36, E02-REQ-37 | Empty queue, no preview, preview | [Queue view](#queue-view), [State Patterns](#state-patterns) | S2 |
| E02-REQ-38, E02-REQ-72 | Next document after done; same document after failure | [Routing result and refusal](#routing-result-and-refusal) rules 1 and 2 | S3 |
| E02-REQ-39 | No default choice (INV-4) | No auto-routing, no default entry ([Interaction Primitives](#interaction-primitives)) | S2 |
| E02-REQ-40 | Entries as written | Entry button | S2 |
| E02-REQ-41 | Choice on a moved document | "Routed from another screen" state | S3 |
| E02-REQ-64 | Local resources only (INV-13) | [Foundation](#foundation) | S2 |
| E02-REQ-69, E02-REQ-70, E02-REQ-71 | Open in new tab, skip, any document | [Queue view](#queue-view) rules 4, 8, 9 | S2 |
| E02-REQ-42 | One choice | [Queue view](#queue-view) rule 6 | S3 |
| E02-REQ-43, E02-REQ-44, E02-REQ-45 | Destination check, refusal, reason shown | [Routing result and refusal](#routing-result-and-refusal), `routing-refused-*` | S3 |
| E02-REQ-46 to E02-REQ-51, E02-REQ-53 to E02-REQ-57 | Execution | Non-UI; outcomes shown in the banner | S3 |
| E02-REQ-52 (amended) | Copies left reported | `routing-copy-left-kept`, `routing-failed-copy-left-missing`, `-changed`, `-io-error` | S3 |
| E02-REQ-58, E02-REQ-59, E02-REQ-65 to E02-REQ-67 | Journal, implicit actor, OKR-1 events | Non-UI; the revision line shows the actor `local` | S1–S3 |
| E02-REQ-74 | Staging folder | Destination form field "Staging folder (optional)" ([Configurator](#configurator)); warning `config-staging-other-mount` ([Destination form](#destination-form) rule 3); `routing-refused-staging-unusable` | S1, S3 |
| E02-REQ-75 | Same-site changes only | `request-cross-site-refused` notice ([State Patterns](#state-patterns)) | S1 |
| E02-REQ-76 | Unreadable names | Input status notice with `input-error-unreadable-name` ([State Patterns](#state-patterns)) | S2 |
| E02-REQ-68 | Recent routings | [Recent routings](#recent-routings) | S3 |

**Requirements added on 2026-12-11** (John's E02-REQ-77 to E02-REQ-122, read at 22:48; stories S1–S6 from his updated slice map). E02-REQ-51 and E02-REQ-52 are amended to the restated INV-1; their rows above still hold, with the wording in [Routing result and refusal](#routing-result-and-refusal).

| Requirements | Handle | Where in this spine | Story |
| --- | --- | --- | --- |
| E02-REQ-77, E02-REQ-78 | Consumer behaviour, deletion setting | [Destination form](#destination-form) | S1 |
| E02-REQ-79, E02-REQ-80 | No deletion without leave, confirmed removal | [Removing a copy left downstream](#removing-a-copy-left-downstream); `routing-copy-left-kept`, `routing-copy-remove-*` | S3 |
| E02-REQ-81 | Copy-left wording | [Routing result and refusal](#routing-result-and-refusal) rule 5; `{ $consumer }` selectors | S3 |
| E02-REQ-82 | Staging inside destination warned | [Destination form](#destination-form) rule 3 || S4, S1 |
| E02-REQ-83, E02-REQ-84 | Collision policy, name taken | [Destination form](#destination-form); `routing-failed-name-taken` | S1, S3 |
| E02-REQ-85 | Marker above | [Destination form](#destination-form) rule 4 | S3 (form in S1) |
| E02-REQ-86 | Destination contract (documentation) | Non-UI; help texts stay consistent with it | S3 |
| E02-REQ-87 | Routed means delivered | [Foundation](#foundation); `routing-done`, `routing-done-meaning` | S3 |
| E02-REQ-88, E02-REQ-89, E02-REQ-90 | Partly delivered, delivered copies shown, missing copies only | [Document conditions](#document-conditions), Flow 5 | S3 |
| E02-REQ-91 | Already there | [Routing result and refusal](#routing-result-and-refusal) rule 8; `routing-copy-already-there` | S3 |
| E02-REQ-92 | Published before recorded | Non-UI; the copy shows as delivered | S3 |
| E02-REQ-93 to E02-REQ-97 | Duplicate held, hold explained, confirm, journaled, person only | [Document conditions](#document-conditions), held duplicate | S5 |
| E02-REQ-98 | Reappearing file | Non-UI; input setting `reappear_days` in the [Configurator](#configurator) | S5 |
| E02-REQ-99 | Possibly incomplete left in the input | [Queue overview](#queue-overview) rule 3; input setting `check_complete` | S2 |
| E02-REQ-100 to E02-REQ-103 | Snapshot, failure shown, restore procedure, held after restore | [Settings](#settings), [Queue overview](#queue-overview) rule 6, [Document conditions](#document-conditions) | S6 |
| E02-REQ-104 | Store copy read back | Non-UI | S2 |
| E02-REQ-105, E02-REQ-115 | Files not taken by reason; empty files | [Queue overview](#queue-overview) rule 3 | S2 |
| E02-REQ-106 | Oldest waiting | [Queue overview](#queue-overview) rules 1 and 2 | S2 |
| E02-REQ-107 | Free-space floor | [Queue overview](#queue-overview) rule 4, [Settings](#settings) | S2 |
| E02-REQ-108 | Campaign advice (documentation) | Non-UI | S2 |
| E02-REQ-109, E02-REQ-110, E02-REQ-111 | Step deadline, running routing shown, stuck executor | [Queue overview](#queue-overview) rule 5; `routing-failed-timeout`; destination "Time limit per copy" | S3 |
| E02-REQ-112, E02-REQ-113, E02-REQ-114 | Logs without names, log size, triage time without identity | Non-UI | S2, S3 |
| E02-REQ-122 | Destinations keep their copies | [Configurator](#configurator) Remove: the refusal reads `config-state-in-use`, whose text already names "partly delivered there" | S4, S1 |
| E02-REQ-116, E02-REQ-117 | Entry order, move entries | [Configurator](#configurator) Entry order | S1 |
| E02-REQ-118 | Ids fixed | [Configurator](#configurator) Ids | S1 |
| E02-REQ-119 | Text limits | `config-text-too-long` (contract `text.too_long`) || S4, S1 |
| E02-REQ-120 | Language before E06 | [Foundation](#foundation) | S1 |
| E02-REQ-121 | Unreadable stored file | `queue-file-unreadable` ([State Patterns](#state-patterns)) | S2 |

**Requirements added on 2026-12-12** (John's E02-REQ-123 to E02-REQ-135, epic PRD 1.4.0, read 2026-12-12 at 10:56, from the administrator's decisions of that day). E02-REQ-90 is amended to compare by destination (E02-OQ-23 c); its row above still holds, with the wording in [Partly delivered](#partly-delivered). Stories follow John's slice map; build order S4, S2, S5, S6, S3, S1.

| Requirements | Handle | Where in this spine | Story |
| --- | --- | --- | --- |
| E02-REQ-123 | Consumer unknown by default | [Destination form](#destination-form) rule 1 ("Not known" preselected) | S1 |
| E02-REQ-124 | Deletion on a non-taking destination warns | [Destination form](#destination-form) rule 2; `config-allow-delete-not-takes` | S4, S1 |
| E02-REQ-125 | Publish order | Non-UI; outcomes shown in the banner | S3 |
| E02-REQ-126 | Another entry: leave or remove each copy | [Partly delivered](#partly-delivered); `document-partial-other-entry-warning`, `document-partial-copy-leave` (preselected), `document-partial-copy-remove` | S3 |
| E02-REQ-127 | Free-space floor 1 GiB | [Settings](#settings); [Queue overview](#queue-overview) rule 4 (warning under 2 GiB) | S2 |
| E02-REQ-128 | Step deadline 5 minutes | [Destination form](#destination-form), Advanced "Time limit per copy" | S3 |
| E02-REQ-129 | Reappearance window 7 days | [Configurator](#configurator) input form, `reappear_days` | S5 |
| E02-REQ-130 | Snapshot at 02:30 | [Settings](#settings) | S6 |
| E02-REQ-131 | Journal kept 365 days | Non-UI; E03 adds the setting | S2 |
| E02-REQ-132 | Advanced destination settings | [Destination form](#destination-form), Advanced disclosure | S1 |
| E02-REQ-133 | Watched subfolders refuse inner staging | [Destination form](#destination-form) rule 3; `config-staging-inside-watched-destination` | S4, S1 |
| E02-REQ-134 | File mode and group | [Destination form](#destination-form), Advanced; `config-file-mode-invalid` | S3 |
| E02-REQ-135 | Success shown until the next action | [Routing result and refusal](#routing-result-and-refusal), Done row; [State Patterns](#state-patterns) | S3 |

Decided items with no requirement in E02, designed as placeholders: trash (administrator only, an entry; E03; 2026-12-14: built as "Discard…" instead, see [Reserved for later epics](#reserved-for-later-epics)), incidents including "copy not taken after delay" (E03), per-queue access rights, security events and the journal export (E06), alert emails and the digest (E10 "Alerts") ([Reserved for later epics](#reserved-for-later-epics)). Kept by the administrator on 2026-12-12 (E02-OQ-29): "also looks into subfolders", the Advanced block (file mode, file group, time limit per copy) and the "Do not deliver" collision option. Designed beyond the requirements: the Settings form's snapshot-off warning.

Epic ticket Done when lines map through these requirements; the ticket's "loop" means an input and a destination or staging folder that are the same folder or nested in either direction (E02-REQ-05; the administrator still confirms it, E02-OQ-5). Queue loops wait for E04 (2026-12-14: allowed there, since only a person moves a document).
