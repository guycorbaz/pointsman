---
title: 'A document goes into a folder chosen from the disk'
type: feature
ticket: 2
created: '2026-12-14'
status: built
baseline_revision: '14a5cb5a4786e566a72cfbb098364139d8eeb1cf'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, quick, quick]
review_loop_iteration: 2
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
- [x] `migrations/` -- the chosen folder of a step and of a copy
- [x] `src/config/`, `src/web/config/`, `locales/` -- the settings of the destination
- [x] `src/routing/` -- reading the folders, the place of a copy, the subfolder
- [x] `src/store/` -- the folder in plans, copies, history and journal
- [x] `src/web/`, `templates/`, `assets/`, `locales/` -- list, search, recents, refresh, names of folders
- [x] Tests for every row of the verification table marked "Automated test"
- [x] `docs/configuration.md`, `docs/journal.md`, `examples/pointsman.toml`, spine, `contract.yaml`, `EXPERIENCE.md`; spine rules are dated

**Acceptance Criteria:**
- WHEN Pointsman stops at any file operation or store write of a routing into a chosen folder, the next start shall treat it as any other interrupted routing.
- WHEN two persons choose two folders for the same document at the same moment, one routing shall start.
- WHILE the destination is not mounted, no folder shall be created at its place.

## Implementation Notes

**Columns, different from the design notes.** A copy into a chosen folder needs three facts: the folder of the file (`destination_path`, as before), the name of the chosen folder (`chosen_folder`), and the folder that the destination had then (`base_path`). The last one is not in the design notes. Without it, nothing tells the destination from the chosen folder in `/x/a/a`, and the marker could not be found once the path or the subfolder of the configuration changed. With it, the watch compares `base_path` with the path of the destination, whatever subfolder was configured. `routings` and `undos` have `reason_chosen_folder`: the destination that stopped one may be named with another folder than the one of its own step, when the copy of the former folder could not be removed.

**Every place that goes by the destination, decided before the code was written.** "Spot" below is the destination and the chosen folder together (`store::Spot`).

| Where | Goes by | Decision |
| --- | --- | --- |
| `copies_one_present_per_destination` (0003) | document, destination | Rebuilt over the folder too, `coalesce(chosen_folder, '')`. |
| `copies_destination_state` (0003) | destination, state | Stays. Also serves the recent folders. |
| `steps`, `copies`: `destination_path` | folder of the file | Stays the real folder, so undo, recovery and shared files go on as before. |
| `routings.reason_destination_id`, `undos.reason_destination_id` | destination | A folder beside it. |
| `undos.destinations`, reservations, `documents_needing`, `documents::removed_in_use` | destination | Stay: they keep a destination in the configuration, and no revision can drop a folder. |
| `incidents.destination_id` | destination | Stays. The folder comes from the copy, or from the undo. |
| `plan`, `left_out` | destination in the route | By spot. A copy without a folder is at another spot than one with a folder, also when `choose_folder` was turned on or off since. |
| `begin_routing` (`covered`, `to_remove`, `to_leave`) | destination | By spot. |
| `add_steps` (`earlier`) | destination | By spot: only the same folder is skipped. The subfolder does not count: the place is the chosen folder. |
| `publish` (INSERT … SELECT) | step | Copies the new columns. |
| `done_data`, `failed_data`, `recover_at_start`, `settle_step`, `change` | destination | Each names the folder beside the destination. |
| `fail_steps` (`uncertain`), banner lists `removed`, `kept`, `uncertain` | destination within one routing | Stay: a route has a destination once. |
| `failure` of the banner (is it a removal?) | destination outside the route | By spot: the copy to remove may be at the same destination, in another folder. |
| `is_shared` (now `Store::removal_twins` and `Tools::share`) | name and content, then the folder | Changed by both reviews. Between two plain destinations it stays what it was: path and name, byte for byte. When one of the two copies is in a chosen folder, the opened folders decide (device and inode), and a folder that does not tell leaves the file with a reason of its own. |
| `forget` (was `forget_twins`) | ids from the comparison | Changed by the second review. A deleted file takes along the records of waiting and discarded documents that had found it at their place (`already_present`), also through a link. A copy that Pointsman delivered keeps its record and its incidents. |
| `leave_copy`, `report_left`, `told`, `settle_copies`, `settle_incident` | id of the copy | Stay, and name the folder. |
| `late_copies`, `follow_config` | `destination_path = path` | By `coalesce(base_path, destination_path)`: every chosen folder of the destination, also when the subfolder changed or the choice was turned off. |
| `history`: earlier copy of a line | destination | By spot. |
| `history`: decided copies | journal | Read the folder too. |
| `retention`, `moves`, `claims`, `snapshot`, `discards` | document | Nothing by place. |
| `fs::Place` | folder of the copy | The marker and the configured staging belong to the folder of the destination; the files to the chosen one. |
| `is_available`, `check`, `look`, `glance`, `settle_removal` | folder of the copy | Tell a chosen folder that is gone from a destination that is not there. |
| `settle_publish` | folder of the copy | Corrected after the review. A chosen folder that is gone was taken for a copy that arrived and left. It is now `Lost`: only a person can tell, for one action at a time. The same for a file with other content (third review). A file that only a later look finds is `already_present`. The database cannot tell whether the earlier look said lost or did not answer, so both count. A file that is a later copy of the document at the same place tells nothing of the lost one. |
| `discard` | folder of the copy | Corrected after the review. The unfinished file in a chosen folder that is gone stays recorded, for when the folder is back. |
| `find_copy` (`copy.folder != destination.path`) | folder | Compares the folder of the destination. |
| `recovery::Deadlines` | folder | By destination: a share that hangs delays the start once, not once for each chosen folder. |
| `settle` (unknown), `NotStarted::Uncertain`, `TakeBackRefusal::Destinations`, `RemovalFailed` | destination | Carry the spot, for the words on the page. |
| `Shared::watched` | destination | Stays: it is about a share that hangs. |
| Validator: `no_loop`, `unique_folders` | paths | Stay: no input may lie in a destination, at any depth. |
| Web: `partial`, `missing_copies`, banner, condition, incidents, undo, discard | destination | By spot, named "destination › folder". |

**Differences from the design notes, and why.**

- The form of a choice carries `into`, a fingerprint of the destination, its path and its subfolder, beside the name of the folder. Without it, a page that was open while somebody changed the subfolder would deliver into a place that the person never saw. The transaction that starts the routing compares it with the active configuration, and answers `folder_undecided`. `exclude` is not part of it: the new reading refuses an excluded name.
- Files below a destination with chosen folders are reached through opened folders (`/proc/self/fd/<n>/<name>`), each opened without following a link. A path that was only checked could lead elsewhere when a folder is replaced by a link between the check and the copy or the removal. The folder of the destination itself may be a link, as before.
- The list is read only for the entry that the person opened, or that is the only one of its queue. One look at a document thus never waits for the destinations of the other entries. "Opens with a press" costs one more press when a queue has several entries.
- `DestFs` can now tell whether Pointsman may give a group. A subfolder whose group may not be set is refused before it exists, since Pointsman never deletes one.
- The stored original is opened before the subfolder is created, for the same reason.
- An undo at a destination without a marker whose chosen folder is gone is refused with `folder_missing`.
- The result and the history name the folder beside the entry too ("<entry> › <folder>"): in the closed details alone, a wrong press would go unseen.
- New dependency: `unicode-normalization`, for the search without accents. `rustix` has its feature `process` too, for the groups of the process.

**Limits that stay.**

- A stop between the creation of the subfolder and its rights leaves it with the usual rights of the process. The next routing uses it as it is: the frozen text forbids deleting it, and Pointsman does not change the rights of a folder that it finds.
- A second person who chooses another folder while the routing of the first one runs sees the outcome of the first one. No second routing starts.
- Renaming a chosen folder makes another place: the copy in it counts as gone there, and the new name is offered as a folder without a copy.
- A copy whose publish did not answer, in a chosen folder that is gone, needs a person. When the person goes on although the copy arrived, the document is delivered twice; the page says so before. The question comes again for each action until the disk tells: also after an undo, and when a discarded document comes back.
- An interrupted removal in a chosen folder that is gone is refused until a folder with this name exists, even an empty one. Going on could leave a file that nobody knows of.
- Where links or mounts bring two destinations together after the configuration was saved, only the warning of a later check tells. The opened folders are compared only when one of the two copies is in a chosen folder. Between two plain destinations that a link brings together, nothing is compared, as before this story: a removal in one of them may take the file of the other.
- A folder that is not there, at a destination without a marker, leaves the file of an equal copy in place for as long as it is missing. The page says that it could not be checked. A marker tells the two cases apart.
- On a file system that ignores capitals, a removal that was cut short cannot tell whether a record whose name differs in capitals went with the file: neither name is there any more. This record stays. A removal that ends normally compares before, and is not concerned.
- A removal that ended on the disk, but was cut short before its record, is recorded as gone and not as removed when its folder was replaced by an empty one: the copy then still counts as delivered.
- A routing that is refused because of a removal cut short for another document names the folder of the waiting document, not the one that must come back.
- A removal that begins and ends wholly between the look at a file that was found and its record goes unseen: the routing ends as done without the file.
- Two documents with equal content whose copies Pointsman delivered to the same path, one after the other, keep each other's file, also when the first one was taken: a person removes it by hand.
- The container trial of the verification table was made by the coordinator, not in this story's tests.

**Review after the implementation (2026-12-14).** An independent review found the nine points below. Each one is patched, with tests that fail without the patch.

1. *The entries of another document under the page of this one.* A search or a link asked for `/documents/A` in the background; when A had left, htmx followed the redirect and took the column of document B. Such a request now gets `HX-Redirect`, so the whole page changes and says why. Second defence: the column has the id of its document, and the links select that id only, so another column never fits. The other htmx requests were checked. The two forms that route, and the empty queue, replace the whole page. The list of the documents and the claim carry no form. The poll of a routing had the same fault when the routing was unknown, and now leaves the page too.
2. *One file, two copies of one document.* The validator refuses other destinations and their staging folders inside or around a destination with `choose_folder`, in both directions, and the form shows it at the field. Links and mounts give a warning and not an error: the disk may change under a valid configuration, which must not become invalid by itself. **The own staging folder inside the destination stays allowed**: a finished copy can only be moved within one mount, and where a share is mounted at `path` there is no other place. The folder that holds it is never offered, also through a link. For records that meet through an earlier configuration, see `is_shared` in the table. The removal of a file also takes along the records of waiting and discarded documents at its path, as otherwise their next routing would end as done without a copy.
3. *A copy counted as delivered that never arrived.* Rule chosen: an absence in a chosen folder proves nothing, so the step stays `uncertain`, and the page asks the person before the next routing or discard. Going on ends the step as `given_up`, and the copy is made. Counting it as delivered could lose the document; making it again without a question could deliver it twice. E04-REQ-35 stays for copies that were recorded. The unfinished file stays recorded and is deleted once the folder is back, by the next start or the next routing into it.
4. *An empty answer to a search.* A search on a page that is out of date leaves for the page that says why, with and without scripts. After an error, the list stays and the script loads the page of the document again.
5. *Names that differ in capitals only.* Folded names and the opened folders, see the table. In doubt the file stays.
6. *A folder that is gone blocks the document.* With point 3, a person can go on, also without a marker where the destination itself is there. Only an interrupted removal, or an undo of a known copy without a marker, is still refused: the page names the folder and says to create an empty one with the same name.
7. *"The other entries still work."* Said only when the queue offers an entry that does not use this destination.
8. *An empty list without a marker* says that the share may not be mounted before it speaks of creating a folder.
9. *Words for `consumer = "keeps"`* in every text that looks at the consumer, in both languages. The spine (AD-34) and the UX rules date the change.

**Second review (2026-12-14).** A second review, of the patches above, found the seven points below. Guiding rule: a plain destination, with only plain destinations around it, behaves as before this story. Points 1 to 3 of the list above are changed by it.

1. *An answer that was spent by an action that did not happen.* `given_up` is gone, and nothing replaces it. Writing it with the begin of the routing would have kept one fault: a routing that fails after its begin, or is undone, would still have spent the answer. So the answer is no state of the step. It lets one action pass, whose event names the places (`unconfirmed`), and the step stays `uncertain` until the disk tells.
2. *The record of a copy that was really delivered was dropped.* Only a record `already_present` goes with a deleted file. Since the third review, a delivered copy also keeps the file, whatever the state of its document.
3. *A folder elsewhere kept a copy, with a false reason.* See the table. The comparison has one deadline and one thread in all, and says "could not be checked".
4. *Two folders whose names differ in capitals only.* Device and inode decide alone. Folded names only choose which files to compare.
5. *A removal and a routing on one file.* The step `removing` is looked at in the transaction that begins a routing and in the one that records `already_present`; the begin of a removal checks again who counts on the file. This changes plain destinations too.
6. *A record that had reached the file through a link.* It goes with the file, as its comparison finds it.
7. *The overlap check.* Only pairs with a destination that has `choose_folder` are compared, and the mounts are read once.

**The states of a step, gone through on paper.** "The disk tells" is a look at the destination: it finds the copy, or the unfinished file, or the folder of a removed copy.

| State | What leaves it | What may start while it lasts | What the person is asked |
| --- | --- | --- | --- |
| `planned`, `staged` | The routing itself; a stop: the next start deletes the unfinished file. | Nothing on this document: it is `routing`. | Nothing. |
| `publishing` | The rename (`published`), the same file found (`already_present`), an error (`failed`), no answer (`uncertain`). After a stop, the next start looks: `not_published`, `published` or `uncertain`. | Nothing on this document. A removal of the same file for another document is refused once this one has recorded that it counts on it; before that, this one waits for the name. | Nothing. |
| `uncertain`, the destination does not tell | The next choice, discard or undo looks again; so does each start once the document left its queue. | No routing and no discard. A move to another queue. | To mount the share, or to create an empty folder with the same name. |
| `uncertain`, lost (the destination is there without a trace, or was moved or taken out of the configuration) | The same looks, when the folder is back. | A routing and a discard, each with its own answer. | "Copy not confirmed", before each of them. |
| `given_up` | Removed. | | |
| `removing` | The removal itself; after no answer or a stop, the next demand or choice on this document, an undo that was running at the next start, or the choice of another document that had found the file. It ends as `published`, with the copy removed, present, gone or changed. | No other action on this document. Another document that would count on the file is refused, or waits and fails. | To choose again in a moment; when the folder is gone, to create an empty one with the same name. |
| `published` | Only a removal (`removing`). | Everything. | What becomes of a copy that the next route leaves out. |
| `already_present` | Nothing: its file is never deleted through it. Its copy becomes `removed` when the file went with another copy. | Everything. | The same. |
| `skipped`, `failed`, `not_published` | Nothing. | Everything. | Nothing. |

Paths that the table showed, each closed and tested:

- *A second delivery without a question*: after a refused or failed routing, an undo, a refused discard, and a return (point 1). Also a lost step that was taken for the later copy at the same place, which would have hidden the first copy.
- *Done without the file*: a routing that begins or publishes while the file is being removed, and a removal that begins once another document counts on it (point 5); a record through a link (point 6); a removal that was cut short and is ended by a later look.
- *A document that nothing can release*: a lost step whose destination left the configuration while the document was discarded, or whose destination moved while the former share is gone for good (the person is asked); a removal that stopped halfway and that only its own document would have ended (the other document ends it); a removal that was cut short while an equal copy lies in a folder that is gone for good (it ends).
- *An original kept for ever*: a lost step no longer keeps the original of a document that left its queue.

What stays: a step `removing` in a folder that does not answer holds its document, and one that had found the same file, until the folder answers or an empty one has its name. Going on could leave a file that nobody knows of, or end without a file.

**Verification.** Each safeguard below was removed once in a copy of the tree, and at least one test failed: the new reading and the listed name, names with a dot, the patterns, links in the list, links on the way and as the subfolder, the second look at the marker after the reading, the marker before a folder is called gone and the look after it, the refusal without a marker, the group check, the original opened first, the subfolder that somebody else creates meanwhile, its mode, its inherited bits and its sync, the opened folders, the staging folder of a former path, a step whose folder is gone after a stop, the fingerprint of the place, the length of a name, the spot of a copy, the base in the late copies, the earlier copy in the history, both forms of the unique index, one such destination per route, the failed removal named by spot, one reading at a time and none while one hangs, the checks of all destinations before the first folder, the place written before the first file, the former path in an undo, recents that exist, the folder in the confirmation. After the review, the same was done for 33 more: the whole page in place of a part (routed, discarded, unknown routing, stale search, entry gone) and the id of the column; the overlap of paths and staging folders in both directions, its field in the form, the warnings for links and mounts, and the own staging folder out of the list; another copy of the same document, a document that is being routed, the records that go with a file (also when a later look ends the removal), folded names, the same opened folder, and each doubt that keeps the file; the lost step for an absent folder and for an absent file, not for a share that is not mounted, only with the answer of a person, and the way out; the unfinished file kept on record and deleted later; the other entries. Chrome showed points 1, 3, 4, 7, 8 and 9 in English with scripts and in French without. After the second review, the same was done for 33 more safeguards, and again for 10 of the earlier ones that its patches touch: the question before a routing and before a discard, the way out of both, the places named by their events, the later copy at the same place, the destination that moved, the look at each start, the purge; the records that go with a file and those that stay, the paths between plain destinations, each doubt of a comparison, one thread while a folder hangs, the end of a removal that was cut short, device and inode, folded names; the checks in the begin of a routing, in the record of a file that was found and in the begin of a removal, the removal that nobody runs any more; the pairs of the overlap check. One has no test: that the overlap check does nothing for pairs without `choose_folder` shows only in the time it takes, and no test may depend on that (`any_file_the_check_accepts_can_be_confirmed` is back to the time it had before this story). Chrome showed the new texts in English with scripts and in French without.

## Plan Change Log

## Review Triage Log

Three context-free quick reviews on 2026-12-14: one of the story, one of its patches, one of delivery only. The Implementation Notes describe each finding. Counts: 18 patched, 3 kept as stated limits, 0 rejected.

| Round | Severity | Finding | Verdict |
|---|---|---|---|
| 1 | high | After a partial reload, the entries of another document under the preview of the first | patch |
| 1 | high | A destination inside a folder that another one offers: one file, two copies on record | patch: refused, and the file is compared |
| 1 | high | A copy that never arrived counted as delivered and gone | patch: the person is asked |
| 1 | low | Six smaller points: stale search, names without case, way out without a marker, three texts | patch |
| 2 | high | The answer "go on without the copy" was spent by an action that did not happen | patch: it counts for one action |
| 2 | high | The record of a copy that was delivered and taken was dropped with another file | patch |
| 2 | medium, low | A failing folder blocked removals elsewhere; names with other capitals; a routing during a removal; records reached through a link | patch |
| 3 | medium | Another file with the name of a lost copy was taken for it | patch |
| 3 | low | A file of a person taken for a lost copy; the copy of a waiting document deleted with an equal one | patch |
| 3 | low | N3, N4, O2 | limits, stated in the notes |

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
