---
title: 'The configuration pages explain themselves'
type: feature
ticket: 1
created: '2026-12-13'
status: built
baseline_revision: 'ffabe5fff00e3f5227eb6234af6e75796e02c30a'
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - AGENTS.md
  - _bmad-output/backlog/story-the-configuration-pages-explain-themselves.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - docs/configuration.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01 to REQ-18, INV-11, OKR-5. The story file in `context:` holds every clause and the verification table; both bind this plan.

**Problem:** The forms name each setting in one line. A person who does not know Pointsman cannot tell when to change a setting, how the objects work together, or what to do about an error.

**Approach:** A help button opens a longer help for each setting; each section says what its objects are; the page draws the path of a document; the destination form describes three typical situations; each message says what to do.

## Boundaries & Constraints

**Always:**
- INV-11: behaviour comes from the configuration only; no help, situation or message names a receiving application.
- The one-line help under each field stays. Opening, closing or reading a help changes no field and sends no form.
- Everything works without script, by tap, click and keyboard, under the strict CSP (no inline script or style).
- Every text exists in English and French: plain words, one idea per sentence, at most 25 words, the terms already used in `locales/`.
- A help states only facts that hold in the code and in `docs/configuration.md`.

**Never:**
- A change of a setting, its key, default or limit, of a validation rule or of the TOML format.
- A folder picker, a wizard, a button that fills fields, the LaTeX manual, a new dependency.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01, 02, 16, 17 | Help of a setting | Every field of every form, new and existing, EN and FR | One help button, one help with what, when and safe value | A missing text in either language fails a test that names it |
| REQ-03 | Example | Text, number and path settings | The help holds an example | Missing example fails the same test |
| REQ-06, 07 | Open, then close | Values typed and not saved | Values unchanged; nothing sent | - |
| REQ-11 | First setup | Nothing, then one object more each time | The next missing object is marked as next, in text too | - |
| REQ-11 | Complete configuration | All four kinds | No checklist, no "next" | - |
| REQ-12, 13, 14 | Destination form | New and existing | Three situations, advised values with reasons; selected values unchanged | - |
| REQ-15 | Each error and warning code | `finding` catalogue | States the problem and the next step | - |

</frozen-after-approval>

## Code Map

- `src/web/config/form.rs` -- `Builder::field(name, key, control)` gives each `Field` its label and `-help`; every field passes here except that `Control::MarkerPlace` has no help today. Keys `label`/`label-optional` and `id`/`id-fixed` are the same setting.
- `templates/config_field.html`, `config_controls.html` -- one branch per control; labels are `label`, `span.label` or `legend`. The macro `notes` prints the one-line help.
- `templates/config_section.html`, `src/web/config/sections.rs` -- lists; `configurator-*-none` repeats what the object is.
- `templates/config.html`, `src/web/config/mod.rs` (`checklist`, `ChecklistItem`) -- first-run list, settings and exchange panels.
- `locales/{en,fr}/*.ftl` -- `src/i18n/mod.rs` falls back to English silently, so a test must read the catalogues; `every_key_exists_in_both_languages` compares keys, check whether it sees attributes. `text("key.attribute")` reads an attribute.
- `locales/{en,fr}/config.ftl` -- one message per finding. `src/config/tests.rs:556` compares the English text with `contract.yaml` (`validation`): change both.
- `src/web/tests/configurator.rs` -- `every_form_has_its_words_in_both_languages_and_runs_no_inline_code` and `field()`; `App::furnished()`.
- `assets/app.css` -- `.field > label` rules need care when a label gets a neighbour; `--touch-target: 44px`.
- Do not change: `src/config/` rules, `assets/js/configurator.js` unless a selector breaks.

## Tasks & Acceptance

**Execution:**
- [x] `locales/{en,fr}/help.ftl` -- one message per setting with attributes `.what`, `.when`, `.safe` and, for text, number and path settings, `.example` -- the help texts
- [x] `src/web/config/form.rs`, `templates/config_field.html`, `config_controls.html`, `assets/app.css` -- help button and popover beside each label -- REQ-01 to 08
- [x] `src/web/config/{sections,mod}.rs`, `templates/config.html`, `config_section.html` -- section introductions, path of a document, next object of the first setup -- REQ-09 to 11
- [x] `templates/` and `locales/` -- three situations at the top of the destination form -- REQ-12 to 14
- [x] `locales/{en,fr}/config.ftl`, `contract.yaml` -- each message ends with what to do -- REQ-15
- [x] `docs/configuration.md` -- same facts as the help; how to open a help -- REQ-18
- [x] `AGENTS.md`, spine AD-6 -- rule: a new setting ships with its help in both languages -- story decision
- [x] `src/web/tests/configurator.rs`, `src/i18n/mod.rs` -- tests for each matrix row

**Acceptance Criteria:**
- REQ-05: WHEN a person presses the help button by tap, click, Enter or Space, the page shall show the help without a script.
- REQ-06: WHEN a help is open, Escape, a second press of its button, its close button or a tap elsewhere shall close it.
- REQ-09: The configurator shall show at the top of each section what its objects are and how they relate to the others.
- REQ-10: The configuration page shall show the path input, queue, entry chosen by a person, destinations, readable by a screen reader in this order.
- REQ-18: `docs/configuration.md` shall state no fact that contradicts a help.

## Implementation Notes

- The short help of "What happens to files here" said that the choice decides what Pointsman may clean up. The code uses it only for the order of the copies and the words of the reports, so that clause changed.
- The help opens on the side of its button that has more room, above or below, and scrolls there when it is taller.

## Plan Change Log

## Review Triage Log

Pass 1, 2026-12-13, lens `quick` and the reading of the pages: high 0, medium 4, low 3, false 0, maybe-false 0. All patched.

| Verdict | Finding | Route and evidence |
|---|---|---|
| medium | Two situations advised the marker in the folder above without "on the same share" | patch: above a mount point the marker always exists, so an unmounted share passes; condition and alternative added, also in `docs/destination-contract.md` |
| low | "Keep the snapshot on" showed while it is off | patch: says to turn it on again |
| medium | The file mode was said to let an application remove copies | patch: the rights of the folder decide; corrected in the help, the short help and the docs |
| medium | `route.action` gave a next step for one of its three cases only | patch: one action in each step, with both forms |
| low | `configurator-not-found` had no next step | patch: added |
| low | The test of a next step could not fail for two codes | patch: proven to fail when the next step is deleted |
| medium | The three situations pushed the first field down by 1000 px | patch: each one is closed under its title; the advice common to all shows once |

## Design Notes

**Popover, not script.** `<button type="button" popovertarget="ID-more" aria-label="Help: LABEL">?</button>` and `<div popover id="ID-more">` give tap, keyboard, Escape and light dismiss in the browser itself. Add a close button inside (`popovertargetaction="hide"`): some iPad versions miss the tap elsewhere. `type="button"` keeps it from sending the form. Place it near its button with CSS anchor positioning inside `@supports`; elsewhere the browser's centred default is fine. It never exceeds the width of the screen and scrolls when tall.

**Beside the label, not inside.** A button inside `label` or `legend` would join the name of the control.

**Keys follow the form.** The help key comes from the same `key` as the label, so a new field without help fails the test by itself. Tests walk the rendered forms, not a list to maintain.

**Situations.** A `details` at the top of the destination form, open for a new destination: for each situation, what it looks like, then the advised values with the reason, named by the exact labels of the form:
- takes the files away: `consumer` takes; deletion without asking is safe only if nothing else uses the folder; marker in the folder above, since the application may remove unknown files;
- keeps the files: `consumer` keeps; deletion without asking off, since somebody may rely on the copy; marker in the folder itself is fine;
- not known: `consumer` not known; deletion off; marker above; watch what happens to one test file, then choose.
Staging in all three: needed when the application reads files whose name starts with a dot, or cannot ignore unfinished files.

**Messages.** Keep the statement of the problem, add the next step: "The queue inbox does not exist. Choose an existing queue, or add this one first." A message that already tells what to do stays as it is. They serve the forms and the TOML import alike: word them for both.

**Short "none" texts.** The introduction now says what the object is, so `configurator-*-none` shrinks to "No destination yet."

## Verification

**Commands:**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: clean
- `cargo build --locked && cargo test --locked` -- expected: all pass

**Manual checks (if no CLI):**
- Chrome at 1200 and 820 px, EN and FR, scripts on and off: open and close a help by click and keyboard with typed values; look at the new-destination form, the first run and the complete page.
