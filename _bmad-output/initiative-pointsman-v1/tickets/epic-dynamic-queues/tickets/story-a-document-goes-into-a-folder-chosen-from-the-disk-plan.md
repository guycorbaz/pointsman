---
title: 'A document goes into a folder chosen from the disk'
type: feature
ticket: 2
created: '2026-12-14'
status: ready-for-dev
baseline_revision: ''
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-dynamic-queues/tickets/story-a-document-goes-into-a-folder-chosen-from-the-disk.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E04-REQ-20 to 40 (OKR-1); INV-3, INV-6, INV-8, INV-11. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** Projects come and go. One destination and one entry for each would need a configuration change every time.

**Approach:** A destination may let the person choose one of the folders that it holds. The entry then shows these folders as choices, read from the disk at that moment, and the copy goes into the chosen one.

## Boundaries & Constraints

**Always:**
- The place of a copy is its destination and its chosen folder together, everywhere: skip of a delivered copy, copies left out, undo, removal, shared files, watch, incidents, history.
- The chosen name is checked against a new reading of the destination before anything is written. Pointsman builds a path only from a name that this reading returned.
- The only folder that Pointsman creates is the configured subfolder, directly in a chosen folder that exists, after the checks of all destinations, and just before the first file of that copy.
- Reading the folders runs under a deadline, off the page thread; a destination that hangs makes neither the page nor the other entries wait longer.
- A destination without this setting behaves as before, also for copies recorded by earlier versions.
- The migration keeps every row, index and reference.
- Settings and texts ship in English and French, with help, in both forms. No application name. Logs carry ids, never names or paths.

**Never:**
- Creating, renaming or deleting a chosen folder; deleting the subfolder; following a link; excluding a name by itself besides those that start with a dot; more than one level.
- A list kept from an earlier reading as the base of a routing.

</frozen-after-approval>

## Code Map

- `src/config/` -- `Destination`, overlaps of folders (`folders.rs`), staging rules, `globset` of the inputs for the patterns; `src/web/config/` -- form of a destination, advanced block.
- `migrations/0003_routings_steps_copies.sql` -- `copies_one_present_per_destination`, steps, copies. `src/store/routings.rs` -- `plan`, `left_out`, `add_steps` (`earlier`), `is_shared`, `COPY`, `Step`, reservations; `src/store/late.rs` -- `destination_path = path`; `history.rs`, `undos.rs`, `incidents.rs`, `discards.rs`.
- `src/routing/fs.rs` -- `Place::new` (folder, marker, staging only when the folder is the one of the destination), `check`; `src/routing/{mod,copies,recovery,tools,watch}.rs` -- `place`, `known`, `nowhere`; `DestFs` for the new operations, so that tests can make them fail.
- `src/web/{queue,routing,undo,discard,incidents}.rs`, `templates/`, `assets/` -- entries, banner, words for a destination.

## Tasks & Acceptance

**Execution:**
- [ ] `migrations/` -- the chosen folder of a step and of a copy
- [ ] `src/config/`, `src/web/config/`, `locales/` -- the settings of the destination
- [ ] `src/routing/` -- reading the folders, the place of a copy, the subfolder
- [ ] `src/store/` -- the folder in plans, copies, history and journal
- [ ] `src/web/`, `templates/`, `assets/`, `locales/` -- list, search, recents, refresh, names of folders
- [ ] Tests for every row of the verification table marked "Automated test"
- [ ] `docs/configuration.md`, `docs/journal.md`, `examples/pointsman.toml`, spine, `contract.yaml`, `EXPERIENCE.md`; spine rules are dated

**Acceptance Criteria:**
- WHEN Pointsman stops at any file operation or store write of a routing into a chosen folder, the next start shall treat it as any other interrupted routing.
- WHEN two persons choose two folders for the same document at the same moment, one routing shall start.
- WHILE the destination is not mounted, no folder shall be created at its place.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

**Settings.** `[[destination]] choose_folder = true`, `subfolder = "<name>"` (optional), `exclude = ["<pattern>"]`. `subfolder` and `exclude` without `choose_folder` are errors. Patterns follow the rules of `ignore` of an input. `marker` is looked for at the destination as today, not in the chosen folder.

**Columns.** `chosen_folder` (the name, NULL without) in `steps` and `copies`; `destination_path` stays the real folder of the file, so that undo and recovery work as today. The unique index of present copies covers the chosen folder. `routings` needs nothing: the step tells.

**Available or gone.** For a copy with a chosen folder: the marker, or without one the destination folder, tells whether the destination is available. With a marker in place and the chosen folder absent, the copy is gone. Without a marker, an absent chosen folder means not available.

**List.** Direct children that are real folders; sorted without regard to case and accents. A folder that may not be written to is listed and refused at the routing, as a destination is. Names that are not UTF-8 are left out.

**Search.** Normalised text: lower case, without accents, hyphen, underscore and dot as a space; every typed word must be contained. One function on the server; the field is a plain GET form that htmx also sends while typing. Recents come from the latest copies of this destination, at most five, hidden during a search.

**Page.** In the entry column, an entry of this kind is a block: its label and description, the search field, "Refresh", the recents, then all folders as one button each, in a box that scrolls. When it is the only entry of the queue, it is open; otherwise it opens with a press. A held document and a copy left out ask their question as for other entries, and keep the chosen folder.

**Rights of the subfolder.** Group as `file_group`; mode as `file_mode` with the right to enter wherever there is the right to read; without these settings, the defaults of the process. The folder above is synced after the creation.

**Words.** A destination with a chosen folder is named "<destination> › <folder>" wherever a destination is named.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass, three times in a row
- `make -C docs/manual check` -- expected: clean

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: search, recents, refresh, choice, result, history, undo, the form of a destination; 62 folders with long names.
