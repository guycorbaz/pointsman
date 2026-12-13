---
id: 1
type: story
title: "The configuration pages explain themselves"
okrs: [OKR-5]
invariants: [INV-11]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - docs/configuration.md
after: []
refined: true
hitl: false
risk: low
---

# The configuration pages explain themselves

## Description

A person who has never configured Pointsman understands each setting, how the objects work together, which settings suit a receiving application, and what to do about an error, without leaving the configuration pages.

## Requirements

**Help of a setting**

- **REQ-01 — Help on each setting:** The configurator shall show a help button beside the label of each setting.
- **REQ-02 — Help content:** WHEN a person opens the help of a setting, the configurator shall say what it does, when to change it and which value is safe when in doubt.
- **REQ-03 — Example:** WHERE a setting takes free text, a number or a path, its help shall give an example.
- **REQ-04 — Short help kept:** The configurator shall keep the one-line help under each field visible.
- **REQ-05 — Touch and keyboard:** The help shall open with a tap, a click or the keyboard, and never need the pointer to hover.
- **REQ-06 — Closing the help:** The help shall close with the Escape key, with a second press of its button, or with a tap elsewhere.
- **REQ-07 — Fields untouched:** WHEN a person opens or closes a help, the configurator shall keep every value typed in the form.
- **REQ-08 — Without script:** IF scripts do not run, THEN the help shall still open and close.

**Help of a section**

- **REQ-09 — Section explained:** Each section of the configurator shall say at its top what its objects are and how they relate to the others.
- **REQ-10 — Path of a document:** The configuration page shall show the path of a document: input, queue, entry chosen by a person, destinations.
- **REQ-11 — Order of the first setup:** WHILE a needed object is missing, the configuration page shall say which one to create next.

**Typical situations**

- **REQ-12 — Situations of a destination:** The destination form shall describe three situations: the application takes the files away, the folder keeps the files, the behaviour is not known.
- **REQ-13 — Advised settings:** For each situation, the destination form shall name the advised value of the settings that depend on it, with the reason.
- **REQ-14 — Advice only:** The configurator shall not change a field because a person reads a situation.

**Messages**

- **REQ-15 — What to do:** Each error and warning of the configuration shall say what is wrong and what to do.

**Rules**

- **REQ-16 — Two languages:** The configurator shall give every help and message in English and in French.
- **REQ-17 — New settings documented:** IF a setting has no help in one of the languages, THEN the test suite shall fail.
- **REQ-18 — Same facts in the documentation:** The configuration documentation shall agree with the help of each setting.

## Invariants & Boundaries

- Binding invariants: `INV-11` (configuration only); no help names a receiving application.
- Must not change: the settings, their keys, defaults and limits, the validation rules, the TOML format.
- Not in this story: a folder picker, a wizard that fills the form, the LaTeX manual (E07).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-01, 02, 16, 17 | Every setting of every form, in both languages | A help button and a help text each; a missing text fails the test | Automated test |
| REQ-03 | Text, number and path settings | An example in each help | Review |
| REQ-05, 06, 07 | Tab, Enter, Escape; tap at iPad width; values typed before | Help opens and closes; values unchanged | Browser |
| REQ-08 | Scripts turned off | Help opens and closes | Browser |
| REQ-09, 10, 11 | Empty database, then one object added at a time | Introductions, path, and the next object to create | Automated test, browser |
| REQ-12, 13, 14 | Destination form | Three situations with advised values; no field changes | Automated test, browser |
| REQ-15 | Each validation code | A message with a next step | Review |
| REQ-18 | `docs/configuration.md` | Same facts as the help | Review |

Verify: On an empty Pointsman, a person who does not know it configures an input, a queue, two destinations and an entry with the pages alone, on a computer and on an iPad.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities (CAP-7), OKRs (OKR-5)
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#configurator
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `configuration`, `validation`

## Notes

- Decision (2026-12-13): the administrator asks for well-documented configuration pages with help bubbles, and approves the four parts: setting help, section help, typical situations, messages that say what to do.
- Decision (2026-12-13): built after the undo story and before the discard story of E03, so that E03's new settings follow the same model.
- Decision (2026-12-13): from this story on, a new setting ships with its help in both languages; the story adds this rule to `AGENTS.md` and to AD-6 of the spine.
