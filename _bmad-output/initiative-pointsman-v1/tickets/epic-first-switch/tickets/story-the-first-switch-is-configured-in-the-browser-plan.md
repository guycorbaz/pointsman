---
title: 'The first switch is configured in the browser'
type: feature
ticket: '1'
created: '2026-12-13'
status: built
baseline_revision: 'f39b7958c6dc7653b8bed09b9c10279cf2eea396'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-the-first-switch-is-configured-in-the-browser.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-17, E02-REQ-19, E02-REQ-20, E02-REQ-21, E02-REQ-59, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-63, E02-REQ-75, E02-REQ-77, E02-REQ-78, E02-REQ-82, E02-REQ-83, E02-REQ-116, E02-REQ-117, E02-REQ-118, E02-REQ-119, E02-REQ-120, E02-REQ-122, E02-REQ-123, E02-REQ-124, E02-REQ-132, E02-REQ-133

**Problem:** The only way to configure Pointsman is to write and import a TOML file.

**Approach:** The `/config` page lists destinations, queues, inputs and entries, with one form per object and one for the settings. Each save builds the whole configuration from the active one plus that change, and goes through the validator and `activate_revision` that the import uses. An empty database shows a checklist.

## Boundaries & Constraints

**Always:**
- INV-5 (destination check, through the marker), INV-8 (actor recorded), INV-11 (configuration only).
- One validator: a form adds no rule of its own. What the import refuses, the form refuses with the same code and message, at the field.
- A refused or stale save changes nothing, and the form keeps every value that the person typed.
- A save changes only the object of its form: every other object keeps its values and its order.
- The id of an existing object comes from the address of its form, never from a submitted field.
- Everything works without JavaScript; scripts only help (id proposal, resolved marker path, warning about unsaved changes). The CSP stays as it is: no inline script or style, no `hx-on`.
- Field names, routes, codes and English messages are those of `contract.yaml`; texts come from `EXPERIENCE.md`, the missing ones are written in both languages.
- Generic words only: no product is named in a text or an example.

**Never:**
- No change of behaviour of the validator, the canonical text or the import.
- No routing (2.3), and not its part of the state check: destinations holding a copy (E02-REQ-122), destinations and entries used by a running routing. Those need the tables of 2.3, which now comes after this story.
- No history, rollback, dry run or removal rule for entries (E05). No retention (E03). No folder picker.
- Nothing edits an invalid active revision: the page lists its errors, and an import repairs it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-01 | First run | No revision, `GET /` | `/config` with the checklist, every "Add", and the import | — |
| E02-REQ-02, 03, 59 | First switch | One save each: destination, queue, input, entry with route | Revisions 1 to 4, source `configurator`, `person:local`; each checklist item ticked; after the last, "ready" with a link to the queue | — |
| Round trip | Export after that | Import of the file | "No change" | — |
| E02-REQ-05 to 12, 61, 62, 119, 133 | Broken rule | Loop, duplicate label, 81 characters, a word in a number field, staging inside a watched destination | 422; each error under its field, and in a summary that links to the fields; values kept; Advanced open if the error is there | No revision |
| E02-REQ-07 | Error in another object | Input moved onto the folder of a destination; removal of a queue that an input uses | The summary names the other object and links to it | No revision |
| E02-REQ-60 | Two tabs | Second save from an older revision | 409, both numbers, "Reload"; values kept on the page | No revision |
| E02-REQ-20, 82, 124 | Warnings | Missing folder, staging inside the destination or on another mount, deletion on a destination that does not take files, snapshot off | Saved; the form stays open with each warning under its field | — |
| E02-REQ-77, 78, 83, 123, 132 | New destination | `GET /config/destination/new` | "Not known", no removal, "Add a number", Advanced closed; open when a value differs from its default | — |
| E02-REQ-118 | Id | Label typed; object saved; a POST that carries another id | Id proposed; shown as text; the submitted id has no effect | — |
| Id `new` | Object imported with the id `new` | Opened from its list | Its own form, not the empty one | — |
| E02-REQ-12 | Route editor | Add, remove, move a step; one step left | Form shown again with the steps changed, nothing saved; its "Remove" disabled | — |
| E02-REQ-116, 117 | Move an entry | Up or down, with an entry of another queue in between; first one up | Order changed within its queue only; nothing | — |
| E02-REQ-17 | Remove | Unused object; queue with documents; unknown id | Removed by a new revision; `state.in_use` with the number; 404 | No revision |
| E02-REQ-04 | Live | Quiet period changed | The next scan uses it | — |
| E02-REQ-19 | Invalid active revision | `GET /config`, then any form or save | Errors listed, forms not offered; a direct request leads back to `/config` | No revision |
| E02-REQ-75 | Foreign form | `Sec-Fetch-Site: cross-site` | 403 | Nothing changed |
| E02-REQ-120 | Language | French, then German | French; English | — |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-s1`, branch `feat/browser-configuration`, which starts from the unmerged 2.6.

- `src/web/config.rs` -- `Administrator`, `ConfigPage`, `Outcome`, `config_page`, `finding_lines`, `refused`: the page and the pattern of its answers; split it into files as it grows
- `src/web/mod.rs` -- routes; `/config/export` and `/config/import` beside `/config/{kind}/{id}`
- `src/config/validate.rs` -- works on a parsed TOML text with lines and paths (`destination[0].path`, `entry[2].route[1].copy`); `src/config/canonical.rs` -- the only writer of configuration text, `quoted`; `src/config/finding.rs` -- `Finding.path`
- `src/config/mod.rs` -- `Config` and its types, `StoreSettings::default`, `SnapshotSettings::default`; the ranges and other defaults are in `validate.rs`
- `src/config/folders.rs` -- `check_folders(&mut Checked)` adds the warnings that need the file system
- `src/store/mod.rs` -- `activate_revision(text, source, base, actor)`, with the state check; `Source` lacks `configurator`
- `src/web/page.rs` -- `Context.inputs` holds the status that the list of inputs shows; `Context::load` after a save, as `confirm_import` does
- `templates/config.html`, `templates/findings.html`, `assets/app.css`, `assets/js/queue.js` (how a script is served)
- `docs/configuration.md`, `README.md` -- present the import as the only way
- `tests` in `src/web/tests.rs` -- helpers for requests against the router

## Tasks & Acceptance

**Execution:**
- [x] `src/config/` -- the whole configuration with one object added, replaced, removed or moved, from typed values, through the one parser and validator
- [x] `src/web/`, `templates/`, `assets/`, `locales/` -- sections, object and settings forms, route editor, checklist, outcomes, scripts
- [x] `docs/configuration.md`, `README.md` -- both ways to configure
- [x] Tests -- every matrix row

**Acceptance Criteria:**
- E02-REQ-63: WHEN an object is removed, the overview and the queue view shall no longer show it.
- Accessibility: every field shall have a label and its help and error tied to it; the outcome shall take the focus without a script; everything shall work with the keyboard and at 800 px.
- E02-REQ-21: WHERE the marker sits in the folder above, the form shall show the resolved path.

## Implementation Notes

- `src/config/draft.rs` writes the whole configuration as TOML text with one change; `src/config/form.rs` holds typed values and turns them into the text of one object. The canonical writer is shared, so a save without a change gives the same text.
- The validator reports a duplicate label or path at the later object. When the edited object is the earlier one, the finding is moved to it, so it shows under the field just typed. Code and message are unchanged.
- A warning about another object shows in the outcome box as a link to it, not under a field.
- The form of an object whose id is `new` has the address `/config/{kind}/new?existing`.
- A form is not checked for missing folders when it opens: a share that stopped answering would block the page.
- `contract.yaml` is amended: pages instead of fragments, names of the settings fields, step buttons, answers.

## Plan Change Log

## Review Triage Log

Pass 1 (2026-12-13, quick lens): high 0, medium 2, low 6, false 0, maybe-false 0.

| # | Finding | Verdict | Evidence | Route |
| --- | --- | --- | --- | --- |
| 1 | A text field in error keeps its grey border | low | Specificity in `app.css`; the message under the field did show | patch |
| 2 | "Ready" is missing after an import that completes the checklist | medium | `confirm_import` passed no `ready` | patch |
| 3 | A save splits an imported ignore pattern that holds a line break | low | `ignore` joined, then split; an untouched field now keeps the stored patterns. Control characters in an imported path are not handled: a browser strips them from the field, where a person sees the result | patch |
| 4 | An unknown `direction` moves an entry down | low | Compared with `up` only | patch |
| 5 | A refused removal counts as unsaved changes | low | `refused` set the flag for every change | patch |
| 6 | The resolved marker path is not in mono | low | Markup and script | patch |
| 7 | The address left by an add, a removal or a move answers 405 | medium | POST-only routes; they now lead to `/config` | patch |
| 8 | The comment on `MOST_ERRORS` names one file of two | low | `configurator.ftl` | patch |

## Design Notes

- **Typed values become TOML text.** The validator reads TOML, so the form builds a text: the canonical text of the other objects, and the edited one from its fields. A number field holding a word is written as a string and gives `value.type` at its path; an empty optional field is left out. Nothing that a person types may leave its value: quote it as the canonical writer does, and test it with quotes, line breaks and `]]`.
- **Pages, not fragments.** `contract.yaml` calls the object forms fragments. They are served as the `/config` page with the form open: it works without a script, and "Back" and a bookmark too. Amend the contract.
- **Warnings after the save.** The requirement says "warn and save", so there is no second confirmation.
- **Adding a route step** is a submit button of the same form, that shows the form again and saves nothing. The Enter key must save, not press that button.
- **An entry moves past the nearest entry of its own queue**; the entries of other queues keep their places.

## Verification

**Commands:**
- `cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked` -- expected: pass
- `docker build -t pointsman:local . && scripts/smoke-test.sh pointsman:local 0.3.0 && scripts/scan-image.sh pointsman:local` -- expected: pass

**Manual checks:**
- Browser, French and English, 1400 and 800 px, with and without JavaScript, on an empty data folder: configure the first switch, see "ready", follow the link; enter a loop; export, then import: no change; no CSP error in the console
