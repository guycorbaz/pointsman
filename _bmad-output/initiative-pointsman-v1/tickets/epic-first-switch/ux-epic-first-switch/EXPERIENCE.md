---
name: Pointsman — E02 First switch
status: draft
created: "2026-12-11"
updated: "2026-12-11"
sources:
  - ../epic-first-switch.md
  - ../../../initiative-pointsman-v1.md
  - ../../../prd-pointsman/prd-pointsman.md
  - ../../../arch-spine-pointsman/arch-spine-pointsman.md
  - ../prd-epic-first-switch/prd-epic-first-switch.md
  - ../arch-epic-first-switch/contract.yaml
  - DESIGN.md
---

# Pointsman E02 — Experience spine

Screens, flows, states and copy for the [E02 First switch](../epic-first-switch.md) epic. Requirements are John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md) (E02-REQ-01 to E02-REQ-76, frozen by John on 2026-12-11; ids are grouped by topic, not in numeric order); configuration keys, validation codes and web routes are Winston's [contract](../arch-epic-first-switch/contract.yaml) (draft). Winston's prose [technical design](../arch-epic-first-switch/arch-epic-first-switch.md) (AD-21 to AD-33) settles most points this spine raised. All were read on 2026-12-11 while still in draft; the [Requirement map](#requirement-map) ties this spine to them. Visual tokens: [DESIGN.md](DESIGN.md) (standalone, set by this epic). Mockups in [mockups/](mockups/) illustrate this spine; **the spine wins on conflict**.

Shared nouns come verbatim from the PRD [Shared nouns and seams](../../../prd-pointsman/prd-pointsman.md#shared-nouns-and-seams) (Input, Document, Queue, Entry, Route, Destination, Actor, Journal, Configuration) and the spine's technical names (Routing, Step, Claim). The UI shows them in English and French through Fluent (AD-4); names and descriptions written in the configuration show as written.

## Foundation

- **Rendering:** server-rendered askama pages; htmx swaps fragments; a few small files under `assets/js/` (AD-2). No SPA, no Node.
- **Network:** every asset embedded; `Content-Security-Policy: default-src 'self'` (AD-3). Consequence for templates: no inline `<script>`, no inline `style`, no `hx-on` attribute handlers. Behaviour lives in `assets/js/*.js`; styles in `assets/css/*.css`.
- **Devices:** a PC browser or an iPad (Safari) on the local network. Phones are not users (PRD). The layout supports widths from 768px upward and does not block narrower windows; it stacks.
- **Actor:** until E06 every request runs as the implicit actor `local` (AD-14). There is no login, no role, no user menu in E02. Every screen leaves a slot for them.
- **Languages:** every UI string has an English and a French Fluent message (AD-4). [ASSUMPTION: the language follows the browser's `Accept-Language`, English as fallback, until E06 adds a choice — see open question Q-5.]
- **Speed target:** median triage time ≤ 30 s per document (initiative counter-metric). The queue view therefore opens on a document, routes in one tap, and shows the next document without a page load.

## Information Architecture

| Surface | URL (AD convention) | Reached from | Purpose | Covers |
| --- | --- | --- | --- | --- |
| **Queue overview** | `/` | Nav bar product name; start page | Lists queues with document counts; opens the only queue directly when exactly one queue exists | CAP-6 |
| **Queue view** | `/queues/{id}` | Nav bar queue link; overview | Shows one document with its preview and the queue's entries; routes it in one choice | CAP-6, UJ-1, INV-4 |
| **Document list (panel)** | `/queues/{id}` (fragment) | "All documents (n)" toggle in the queue view | Lists every document in the queue to open another one | CAP-6 |
| **Routing result banner** | fragment in queue view | After an entry is chosen | Reports done, refused or failed, per destination | INV-1, INV-2, INV-5 |
| **Configurator** | `/config` | Nav bar "Configuration"; forced on an empty database | Edits inputs, destinations, queues, entries and their routes; each save adds a revision (AD-5, AD-20) | CAP-7, UJ-5 |
| **Object form** | `/config/{kind}/{id}` and `/config/{kind}/new` (fragments) | "Add" or a row in a configurator section | Edits one input, destination, queue or entry, with field errors | CAP-7 |
| **Import and export** | `/config/import`, `/config/export` | "Import and export" section of the configurator | Imports a TOML file as a new revision; downloads the active revision | CAP-7 |
| **First run** | `/` redirects to `/config` | Any URL while the database holds no revision | The configurator alone, with a setup checklist | AD-20 |
| **Recent routings** (conditional) | `/history` | Nav bar "Recent routings" | Read-only list of the latest routings: time, document, entry, outcome, actor. Exists only if E02-OQ-8 keeps E02-REQ-68; E03 extends the same page with undo | E02-REQ-68 |
| **Input status notice** | fragment on `/`, `/queues/{id}`, `/config` | An input folder missing or unreadable, or a source Pointsman cannot delete | Says which input is unavailable and why; other inputs keep working | E02-REQ-30, E02-REQ-31 |

Navigation: one nav bar on every page (see [DESIGN.md](DESIGN.md#components), `nav-bar`). Left: "Pointsman" and version. Middle: one link per queue with its count. Right: "Configuration". Reserved, hidden in E02: History (E03; shown in E02 as "Recent routings" only if E02-REQ-68 stays), Incidents (E06), user menu and language (E06).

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
6. WHEN a person taps an entry button, Pointsman starts the routing at once. No confirmation dialog appears.
7. WHILE a routing request runs, the queue view disables every entry button and "Skip".
8. "Skip to next document" releases the claim and shows the next unclaimed document by intake time, wrapping to the first.
9. "All documents (n)" opens the document list panel over the entry column; choosing a row opens that document.
10. WHILE the queue view shows a document, the page renews the claim every 60 s (arch AD-32; the lease is 5 min by AD-15).

**Document header fields:** original file name (truncated in the middle, full name in a tooltip and the accessible name), intake time in the container's time zone, size, input label. No fingerprint and no internal id in the UI.

## Routing result and refusal

Composition reference: [mockups/queue-view.html](mockups/queue-view.html), states "Routing", "Done", "Refused", "Failed".

The result appears as a banner at the top of the queue view, above the document header. It names the document, the entry and each destination.

| Outcome | What the person sees | What happens next |
| --- | --- | --- |
| **Running** | Pending banner: "Routing *facture-2026-12.pdf* to Comptabilité famille…" (shown by the client at once, before the server answers) | Entries stay disabled until the outcome arrives. The server waits up to 30 s for the outcome, then returns a pending fragment that polls `/routings/{id}` (contract) |
| **Done** (every copy verified) | Success banner: "*facture-2026-12.pdf* sent to Comptabilité famille: 2 copies verified." Details: one line per destination with a check | The next document shows at once under the banner. The banner stays until the next routing or 10 s, whichever comes first [ASSUMPTION: 10 s — Q-13] |
| **Refused** (destination missing, INV-5) | Danger banner: "Not routed. The destination Kesh famille is missing. Nothing was copied. The document stays in this queue." | The same document stays on screen. The person can choose another entry, skip, or wait for the share to come back |
| **Failed** (a copy failed, INV-1) | Danger banner: "Not routed. The copy to Paperless failed. Pointsman removed the other copies. The document stays in this queue." Details: one line per destination | The same document stays on screen |
| **Failed, a copy already consumed** | Same as Failed, plus: "Paperless already took its copy; Pointsman could not remove it." | As Failed; the person decides what to do in Paperless |
| **Already routed** (another screen routed it) | Neutral notice: "This document was routed from another screen." | The next document shows |

Rules:

1. WHEN a routing ends as done, the queue view shows the next unclaimed document in the same response.
2. IF a routing is refused or failed, THEN the queue view keeps the same document on screen.
3. The refusal banner names every refused destination by its label (its id when it has no label) and the reason code in words: see [Microcopy](#microcopy), `routing-refused-*`.
4. The failure banner names each destination whose copy failed and each copy Pointsman could not remove (AD-11).
5. WHEN a person reopens a document whose last routing was refused, failed or incomplete, the document header shows `document-last-refused`, `document-last-failed` or `document-last-incomplete`. Example: "Last routing refused at 14:03 (Kesh famille): folder missing."
6. The banner never shows a raw error message; it uses a Fluent message (spine Consistency conventions).

Incidents, the error page and alert emails are E03 and E06. In E02 the refusal is visible only in this banner and the document header. [Point for John, see the run summary.]

## Configurator

Composition reference: [mockups/configurator.html](mockups/configurator.html).

**Page structure:**

- Header: "Configuration" and the active revision line: "Active revision 7 · saved 11 Dec 2026, 14:03 · by local". Room on the right for "History" (E05).
- Section navigation (left column on wide screens, tabs on narrow): Destinations, Queues, Inputs, Entries, Import and export. The order follows the dependency order: an input names a queue; an entry names a queue and destinations.
- Each section: a list of its objects (label, id, key facts) and an "Add …" button. Choosing a row or "Add" opens the object form in place (htmx swap); the list stays visible on wide screens.

**Object forms (fields shown; exact keys belong to Winston's E02 architecture):**

| Object | Fields | Notes |
| --- | --- | --- |
| Destination | Label (optional; the id shows when empty), id, folder path, marker file (optional), staging folder (optional, contract AD-27) | Path is a text field. A "Browse…" folder picker below `/nas/` is a proposal, not in the contract yet ([Q-12](ux-epic-first-switch.md#open-questions)) |
| Queue | Label, id | — |
| Input | Label (optional), id, folder path, queue (select), scan interval (s, default 10, 2–3600), quiet period (s, default 60, 5–86400), ignore patterns (one per line) | Defaults shown as placeholders, not prefilled values. The list row shows the input status (available, unavailable, source kept) |
| Entry | Label (≤ 80 characters), id, one-line description (≤ 200 characters), queue (select), route | Route editor below. Label unique within its queue |

**Ids:** WHEN a person types a label in a new object, the form proposes an id from the label (lowercase letters, digits, single hyphens, 1–48 characters; contract `id_rule`). The person can change the proposed id before the first save. After the first save, the form shows the id as read-only text (contract AD-23; John's E02-OQ-12 still open — Q-7).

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
7. IF a destination or input folder does not exist now, THEN the form shows a warning under the path and still saves (E02-REQ-20; contract `path.missing_now`; John's E02-OQ-6 still open — Q-4).

**Remove:** each object form has "Remove" (E02-REQ-02). Removal is a save: validation and the state check run (AD-5). IF another object references it, THEN the summary lists the referencing objects. IF documents still use it, THEN the error reads the contract's `state.in_use` message with the count (E02-REQ-17). E05 adds the user-facing removal rules (E02-OQ-9).

**Entry order:** the entries of a queue show in the queue view in configuration order. The Entries section offers move up / move down per entry within its queue; each move is a save (contract route `/config/{kind}/{id}/move`; John's E02-OQ-15 still open — Q-8).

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
6. WHEN the checklist is complete, the header shows "Pointsman is ready. Documents dropped into À traiter appear in its queue after about a minute." with a link to the queue.

## Recent routings (conditional)

Exists only if the administrator keeps E02-REQ-68 (John's E02-OQ-8). No mockup: it is a plain table.

- URL `/history` (contract), so E03 extends the same page with undo instead of adding a second one. Nav label in E02: "Recent routings"; E03 renames it "History".
- One row per routing, newest first, 50 per page with "Older": time, document file name, entry label, outcome (done, refused, failed, incomplete) with icon and words, actor.
- A row opens the routing's details: each destination and its outcome (the `/routings/{id}` fragment).
- Read-only. No undo, no re-route, no filter in E02.
- Empty state: "No routing yet."

## Voice and Tone

Plain, short, factual. Say what happened and what the person can do. Name destinations and entries by their configured labels. No exclamation marks, no blame.

| Do | Don't |
| --- | --- |
| "Not routed. The destination Kesh famille is missing. Nothing was copied." | "Error 500: ENOENT /nas/kesh/import" |
| "2 copies verified." | "Success!" |
| "Nothing waiting in À traiter." | "Hooray, inbox zero!" |
| "The destination kesh-famille does not exist." | "Invalid reference." |
| "Importing replaces the whole active configuration." | "Are you sure?" |

## Microcopy

Fluent keys follow `<screen>-<element>` (spine conventions). Validation messages use the contract's rule: `config-<code>` with `.` and `_` turned into `-` (for example `ref.destination` → `config-ref-destination`); their English text is the contract's, which is normative, and the French text below is this spine's proposal for the story. Routing outcomes use `routing-refused-<code>` and `routing-failed-<code>` from the contract's journal codes, with `_` turned into `-`. UI labels of the configurator use the `configurator-` prefix, so they never collide with a code's key (arch-epic, Points with Sally). `{ $name }` marks a Fluent variable. French uses the same register (vous). Destination and input names in messages are their labels, or their ids when no label is set.

| Key | English | French |
| --- | --- | --- |
| `nav-configuration` | Configuration | Configuration |
| `queue-open-new-tab` | Open in new tab | Ouvrir dans un nouvel onglet |
| `queue-all-documents` | All documents ({ $count }) | Tous les documents ({ $count }) |
| `queue-skip` | Skip to next document | Passer au document suivant |
| `queue-no-preview` | No preview for this file type. | Pas d'aperçu pour ce type de fichier. |
| `queue-empty` | Nothing waiting in { $queue }. | Rien en attente dans { $queue }. |
| `queue-empty-hint` | New files appear here about a minute after they stop changing in the input folder. | Les nouveaux fichiers apparaissent ici environ une minute après leur dernière modification dans le dossier d'entrée. |
| `queue-no-entries` | This queue has no entries yet. Add one in the configuration. | Cette file n'a pas encore d'entrée. Ajoutez-en une dans la configuration. |
| `routing-running` | Routing { $file } to { $entry }… | Envoi de { $file } vers { $entry }… |
| `routing-done` | { $file } sent to { $entry }: { $count } copies verified. | { $file } envoyé vers { $entry } : { $count } copies vérifiées. |
| `routing-refused-missing` | Not routed. The destination { $destination } is missing. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } est introuvable. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-marker-missing` | Not routed. The destination { $destination } is not mounted: its marker file is missing. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } n'est pas montée : son fichier témoin manque. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-not-writable` | Not routed. Pointsman cannot write to the destination { $destination }. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne peut pas écrire dans la destination { $destination }. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-not-a-directory` | Not routed. The destination { $destination } is not a folder. Nothing was copied. The document stays in this queue. | Non envoyé. La destination { $destination } n'est pas un dossier. Rien n'a été copié. Le document reste dans cette file. |
| `routing-refused-staging-unusable` | Not routed. The staging folder of { $destination } cannot be used. Nothing was copied. The document stays in this queue. | Non envoyé. Le dossier de préparation de { $destination } est inutilisable. Rien n'a été copié. Le document reste dans cette file. |
| `routing-failed-io-error` | Not routed. The copy to { $destination } failed. Pointsman removed the other copies. The document stays in this queue. | Non envoyé. La copie vers { $destination } a échoué. Pointsman a supprimé les autres copies. Le document reste dans cette file. |
| `routing-failed-copy-left-missing` | { $destination } already took its copy; Pointsman could not take it back. | { $destination } a déjà pris sa copie ; Pointsman n'a pas pu la reprendre. |
| `routing-failed-copy-left-changed` | The copy { $file } in { $destination } now has other content; Pointsman left it in place. | La copie { $file } dans { $destination } a maintenant un autre contenu ; Pointsman l'a laissée en place. |
| `routing-failed-copy-left-io-error` | Pointsman could not remove the copy { $file } from { $destination }. Remove it by hand. | Pointsman n'a pas pu supprimer la copie { $file } de { $destination }. Supprimez-la à la main. |
| `routing-failed-verify-mismatch` | Not routed. The copy to { $destination } did not match the original. Pointsman removed the other copies. The document stays in this queue. | Non envoyé. La copie vers { $destination } ne correspond pas à l'original. Pointsman a supprimé les autres copies. Le document reste dans cette file. |
| `routing-failed-name-exhausted` | Not routed. Pointsman found no free file name in { $destination }. Pointsman removed the other copies. The document stays in this queue. | Non envoyé. Pointsman n'a trouvé aucun nom de fichier libre dans { $destination }. Pointsman a supprimé les autres copies. Le document reste dans cette file. |
| `routing-failed-source-unreadable` | Not routed. Pointsman cannot read this document's stored file. Nothing was copied. The document stays in this queue. | Non envoyé. Pointsman ne peut pas lire le fichier enregistré de ce document. Rien n'a été copié. Le document reste dans cette file. |
| `routing-pending-long` | Still routing. This page updates when the routing ends. | Envoi en cours. Cette page se met à jour à la fin de l'envoi. |
| `routing-already-routed` | This document is no longer in this queue: it was routed, or is being routed, from another screen. | Ce document n'est plus dans cette file : il a été envoyé, ou est en cours d'envoi, depuis un autre écran. |
| `routing-refused-config-invalid` | Not routed. The active configuration has errors, so Pointsman routes nothing until they are fixed. The document stays in this queue. | Non envoyé. La configuration active contient des erreurs ; Pointsman n'envoie rien tant qu'elles ne sont pas corrigées. Le document reste dans cette file. |
| `routing-incomplete` | Pointsman restarted during this routing. The document is back in this queue. These copies were finished and stay in place: { $copies }. Check them before you route the document again. | Pointsman a redémarré pendant cet envoi. Le document est de retour dans cette file. Ces copies étaient terminées et restent en place : { $copies }. Vérifiez-les avant d'envoyer à nouveau le document. |
| `document-last-refused` | Last routing refused at { $time } ({ $destination }): { $reason }. | Dernier envoi refusé à { $time } ({ $destination }) : { $reason }. |
| `document-last-failed` | Last routing failed at { $time } ({ $destination }): { $reason }. | Dernier envoi échoué à { $time } ({ $destination }) : { $reason }. |
| `document-last-incomplete` | Last routing interrupted by a restart at { $time }. Check the finished copies before you route again. | Dernier envoi interrompu par un redémarrage à { $time }. Vérifiez les copies terminées avant d'envoyer à nouveau. |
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
| `config-state-in-use` | { $kind } { $id } cannot be removed or renamed: { $count } documents are still queued or routing with it. | { $kind } { $id } ne peut pas être supprimé ni renommé : { $count } documents l'utilisent encore en file ou en cours d'envoi. |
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
| `firstrun-ready` | Pointsman is ready. Documents dropped into { $input } appear in its queue after about a minute. | Pointsman est prêt. Les documents déposés dans { $input } apparaissent dans sa file après environ une minute. |
| `input-unavailable` | The input { $input } is unavailable: { $reason }. Other inputs keep working. | L'entrée { $input } est indisponible : { $reason }. Les autres entrées continuent de fonctionner. |
| `input-source-kept` | Pointsman cannot delete files from the input { $input }: { $reason }. Documents are taken, but their source files stay. | Pointsman ne peut pas supprimer les fichiers de l'entrée { $input } : { $reason }. Les documents sont pris, mais leurs fichiers source restent. |
| `queue-download` | Download | Télécharger |
| `queue-file-unreadable` | The file cannot be read. | Le fichier ne peut pas être lu. |
| `history-title` | Recent routings | Envois récents |
| `history-empty` | No routing yet. | Aucun envoi pour l'instant. |
| `input-error-unreadable-name` | The input { $input } holds a file whose name is not valid text (UTF-8). Pointsman skips that file; rename it to have it taken. | L'entrée { $input } contient un fichier dont le nom n'est pas un texte valide (UTF-8). Pointsman ignore ce fichier ; renommez-le pour qu'il soit pris. |
| `request-cross-site-refused` | This change was refused because it did not come from a Pointsman page. Nothing changed. Reload the page and try again. | Cette modification a été refusée, car elle ne venait pas d'une page de Pointsman. Rien n'a changé. Rechargez la page et réessayez. |
| `server-unreachable` | Pointsman does not answer. Check the network. Nothing was routed by this action. | Pointsman ne répond pas. Vérifiez le réseau. Cette action n'a rien envoyé. |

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

Plurals ("1 copy verified" / "2 copies verified"; French "1 copie vérifiée") use Fluent selectors; the table shows the plural form only. Developers add the singular variant in the `.ftl` files.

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

## State Patterns

| Surface | State | Treatment |
| --- | --- | --- |
| Queue view | Cold load | Server-rendered page with document header and entries; the preview frame shows the `{colors.surface-sunken}` backdrop until the browser renders the PDF |
| Queue view | Empty queue | "Nothing waiting in À traiter." plus the hint about the quiet period. The page polls every 10 s (htmx) and shows the first document when one arrives |
| Queue view | No entries in queue | The document shows; the entry column shows `queue-no-entries` with a link to the configurator. INV-4: the document stays queued |
| Queue view | Routing running | Pending banner; entries and Skip disabled |
| Queue view | Done | Success banner; next document shown |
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
- No modal dialog on the triage path. The only confirmation in E02 is the import replace step, rendered inline.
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
6. **Climax:** under a second later the banner reads "facture-2026-12.pdf sent to Comptabilité famille: 2 copies verified." and the next document is already in the preview.
7. She carries on with the next document.

Failure branch: the Kesh share is not mounted (UJ-4). Step 6 shows "Not routed. The destination Kesh famille is missing. Nothing was copied. The document stays in this queue." The invoice stays on screen. Anna taps "Skip to next document" and tells the administrator. (E06 adds the email.)

Edge: the scanner is still writing a long stack. The file does not appear until it is stable (INV-7); the empty state explains "about a minute".

### Flow 2 — The administrator sets up Pointsman on an empty database (first run)

The administrator, on the PC, just after installing the image.

1. The administrator opens Pointsman. Every URL shows "Set up Pointsman" with the four-step checklist.
2. The administrator adds the destination "Kesh famille", picks its folder below `/nas/`, and saves. "Saved. Active revision is now 1." Checklist item 1 gets a check.
3. The administrator adds the destination "Paperless" the same way.
4. The administrator adds the queue "À traiter".
5. The administrator adds the input "A_traiter", picks its folder and the queue "À traiter"; defaults 10 s and 60 s stay.
6. The administrator adds the entry "Comptabilité famille" with its description, queue "À traiter", and two copy steps: Kesh famille, then Paperless. "Release the original" closes the route.
7. **Climax:** the header reads "Pointsman is ready. Documents dropped into A_traiter appear in its queue after about a minute." The administrator drops a test PDF and routes it (Flow 1).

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

## Requirement map

Requirement ids are John's [epic PRD](../prd-epic-first-switch/prd-epic-first-switch.md#requirements) (draft, read 2026-12-11). Story names S1–S4 are his slice map.

| Requirements | Handle | Where in this spine | Story |
| --- | --- | --- | --- |
| E02-REQ-01 | Empty start | [First run](#first-run), Flow 2 | S1 |
| E02-REQ-02, E02-REQ-03 | Configurator scope, save adds a revision | [Configurator](#configurator) | S1 |
| E02-REQ-04 | Live revision | Non-UI; "Saved. Active revision is now n." | S1 |
| E02-REQ-05 to E02-REQ-12, E02-REQ-17, E02-REQ-61, E02-REQ-62 | Validation rules | [Configurator](#configurator) Save rules; [Microcopy](#microcopy) `config-*` | S1 |
| E02-REQ-19 | Invalid at start | [Configurator](#configurator), [State Patterns](#state-patterns) | S1 |
| E02-REQ-20 | Missing path warned | [Configurator](#configurator) Save rule 7 | S1 |
| E02-REQ-21 | Marker file | Destination form; `routing-refused-marker-missing` | S1, S3 |
| E02-REQ-60 | Stale save refused | [Configurator](#configurator) Save rule 6 | S1 |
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
| E02-REQ-52 | Consumed copies reported | `routing-failed-copy-left-missing`, `-changed`, `-io-error` | S3 |
| E02-REQ-58, E02-REQ-59, E02-REQ-65 to E02-REQ-67 | Journal, implicit actor, OKR-1 events | Non-UI; the revision line shows the actor `local` | S1–S3 |
| E02-REQ-74 | Staging folder | Destination form field "Staging folder (optional)" ([Configurator](#configurator)); `routing-refused-staging-unusable` | S1, S3 |
| E02-REQ-75 | Same-site changes only | `request-cross-site-refused` notice ([State Patterns](#state-patterns)) | S1 |
| E02-REQ-76 | Unreadable names | Input status notice with `input-error-unreadable-name` ([State Patterns](#state-patterns)) | S2 |
| E02-REQ-68 | Recent routings | Conditional "Recent routings" page ([Information Architecture](#information-architecture)) | S3 |

Epic ticket Done when lines map through these requirements; the ticket's "loop" means an input and a destination or staging folder that are the same folder or nested in either direction (E02-REQ-05; the administrator still confirms it, E02-OQ-5). Queue loops wait for E04.
