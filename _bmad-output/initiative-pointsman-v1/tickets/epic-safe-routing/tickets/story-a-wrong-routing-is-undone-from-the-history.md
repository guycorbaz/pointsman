---
id: 1
type: story
title: "A wrong routing is undone from the history"
parent: epic-safe-routing
covers: [E03-REQ-01, E03-REQ-02, E03-REQ-03, E03-REQ-04, E03-REQ-05, E03-REQ-06, E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-10, E03-REQ-11, E03-REQ-12, E03-REQ-13, E03-REQ-14, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-18, E03-REQ-19, E03-REQ-20, E03-REQ-21, E03-REQ-60, E03-REQ-61, E03-REQ-62, E03-REQ-70, E03-REQ-71, E03-REQ-72, E03-REQ-73]
okrs: [OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-8, INV-9]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: ["2.1", "2.3", "2.6"]
refined: true
hitl: true
risk: high
---

# A wrong routing is undone from the history

## Description

From the history a person undoes a routing: the document returns to its queue, Pointsman removes the copies it may remove, and each copy that stays downstream waits on an incident page until a person marks it settled. The administrator checks one real undo on the NAS, with a document that the receiving application has already taken.

## Requirements

**Undo**

- **E03-REQ-01 — Undo offered:** WHILE the original of a routed document is retained, the history shall offer to undo its routing.
- **E03-REQ-02 — Whole document:** Pointsman shall apply an undo to every copy of the document, including the copies of its earlier routings.
- **E03-REQ-03 — Destinations checked first:** WHEN a person asks for an undo or a discard, Pointsman shall check each destination that received a copy before it changes anything.
- **E03-REQ-04 — Undo refused:** IF a destination is unreachable, THEN Pointsman shall refuse the undo or the discard, name the destination and change nothing.
- **E03-REQ-73 — Destination no longer configured:** IF a destination was removed from the configuration, THEN Pointsman shall leave its copy and open an incident.
- **E03-REQ-05 — Undo explained:** WHEN a person asks for an undo, the web UI shall list each copy and what will happen to it before the confirmation.
- **E03-REQ-06 — Removal allowed:** WHEN a person confirms an undo, Pointsman shall remove each unchanged copy from a destination that allows deletion.
- **E03-REQ-07 — Removal asked:** WHERE a destination does not allow deletion, the web UI shall ask whether to remove or leave each unchanged copy, with leave preselected.
- **E03-REQ-08 — Never removed:** Pointsman shall not delete a copy that has changed or that was at the destination before the routing.
- **E03-REQ-09 — Back to the queue:** WHEN an undo ends, Pointsman shall return the document to the queue it was routed from.
- **E03-REQ-10 — Queue gone:** IF that queue no longer exists, THEN Pointsman shall return the document to the queue of its input.
- **E03-REQ-11 — No queue left:** IF neither queue exists, THEN Pointsman shall refuse the undo and give the reason.
- **E03-REQ-12 (OKR-3) — Undo recorded:** WHEN an undo or a discard ends, the journal shall record the document, the person and the outcome of each copy.
- **E03-REQ-13 — Undo interrupted:** IF Pointsman restarts during an undo, THEN Pointsman shall open an incident and let a person start the undo again.
- **E03-REQ-60 — Interrupted undo keeps the original:** WHILE an undo is running or incomplete, Pointsman shall keep the original of the document.
- **E03-REQ-14 — Routed again after an undo:** WHEN a document is routed after an undo, Pointsman shall copy it only to destinations that hold no delivered copy of it.
- **Latest routing only:** The history shall offer the undo only on the latest completed routing of a document.
- **Copy already there:** WHERE a copy was at the destination before the routing, Pointsman shall report it as already there and open no incident.
- **Copy changed meanwhile:** IF a copy changes between the confirmation and its removal, THEN Pointsman shall leave it and report it as changed.
- **Request out of date:** IF the document is no longer routed when the person confirms, THEN Pointsman shall change nothing and show the current state.
- **Result shown:** WHEN an undo ends, the web UI shall show the outcome of each copy and a link to the document in its queue.

**Incidents**

- **E03-REQ-15 — Downstream correction needed:** WHEN an undo or a discard leaves a delivered copy downstream, Pointsman shall open an incident for that copy.
- **E03-REQ-16 — Copy left by another entry:** WHEN a person leaves a copy downstream while routing with another entry, Pointsman shall open an incident for that copy.
- **E03-REQ-17 — Owner of the correction:** The web UI shall say that the owner of each receiving application corrects its records.
- **E03-REQ-18 — Incidents listed:** The web UI shall list the open incidents with their kind, document, destination and opening time.
- **E03-REQ-19 — Incidents visible:** WHILE an incident is open, every page shall show the number of open incidents.
- **E03-REQ-20 — Correction done:** WHEN a person marks an incident about a copy as settled, Pointsman shall close it.
- **E03-REQ-70 — Removed or kept there:** WHEN a person settles an incident about a copy, the web UI shall ask whether the document was removed there or kept there.
- **E03-REQ-71 — Removed there:** WHEN a person answers that the document was removed there, Pointsman shall allow a new delivery to that destination.
- **E03-REQ-61 — Settled once:** WHEN a person has settled an incident about a copy, Pointsman shall not open another one for the same copy and problem.
- **E03-REQ-62 — Copy removed:** WHEN Pointsman removes a copy, Pointsman shall close the incidents about that copy.
- **E03-REQ-72 — Kept and wanted:** WHEN a new routing counts a delivered copy for one of its destinations, Pointsman shall close the incident about that copy.
- **E03-REQ-21 — Incidents recorded:** The journal shall record the opening and the closing of each incident with its actor.
- **Kept there:** WHEN a person answers that the document was kept there, Pointsman shall go on counting the copy as delivered.
- **Incomplete undo closed:** WHEN an interrupted undo is started again and ends, Pointsman shall close its incident.

**Pages**

- **History named:** The web UI shall name the list of routings "History" in the navigation and on its page.
- **Two languages:** The web UI shall show every new text in English and in French.

## Invariants & Boundaries

- Binding invariants: `INV-1` (all or nothing), `INV-2` (verified release), `INV-3` (no silent double routing), `INV-8` (actor recorded), `INV-9` (no hidden half route)
- Must not change: the routing itself, its checks, its publish order and the one-tap choice of an entry.
- Must not change: Pointsman acts only on files in folders; it changes nothing inside a receiving application.
- Not in this story: discarding (S2), incidents for failed routings, snapshots and copies not taken (S3), purges (S4). No original expires yet, so every completed routing can be undone.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-01, 05, 06, 09 | Undo a routing to a folder that allows deletion | Confirmation lists the copy as "will be removed"; the file is gone; the document is back in its queue | Automated test, browser |
| E03-REQ-07, 15 | Undo where deletion is not allowed, "leave" preselected | Leave: the file stays, one incident. Remove: the file is gone, no incident | Automated test, browser |
| E03-REQ-15, 17, 70, 71, 14 | Undo after the copy was taken; settle as "removed there"; route again to the same destination | One incident naming the destination; after settling, a new verified copy is delivered | Automated test, NAS |
| Kept there | Same, settled as "kept there" | The new routing skips that destination and says so | Automated test |
| E03-REQ-02 | A document delivered by two routings (partly delivered, then completed) | The undo lists and treats the copies of both | Automated test |
| E03-REQ-03, 04 | One of two destinations missing or without its marker | Undo refused, destination named, every file and the document unchanged | Automated test |
| E03-REQ-73 | Destination removed from the configuration after the routing | Undo done, copy left, one incident | Automated test |
| E03-REQ-08, copy already there, changed meanwhile | Copy edited, or present before the routing | File untouched; "changed" opens an incident, "already there" does not | Automated test |
| E03-REQ-10, 11 | Queue removed; then queue and input removed | Document in the queue of its input; then undo refused with the reason | Automated test |
| E03-REQ-13, 60, incomplete undo closed | Stop between two removals, start again | Incident "undo incomplete"; original present; a second undo ends and closes it | Fault test |
| Request out of date | Confirm the same undo from two pages | One undo; the second page shows the current state | Automated test |
| E03-REQ-16, 61, 62, 72 | Leave a copy with another entry; settle it; remove it; route to it again | One incident, never opened again once settled; closed by a removal or by a routing that counts on the copy | Automated test |
| E03-REQ-18, 19, 20 | Two open incidents, settle one | List and counter go from two to one on every page | Automated test, browser |
| E03-REQ-12 (OKR-3), 21 | Read the journal after the cases above | One undo event per undo, with person and copies; opening and closing events with their actor | SQLite |
| Two languages | Browser in French, then in English | No missing text | Automated test, browser |

Verify: On the NAS, undo a routing whose copy Paperless has taken: the document is back in its queue and the incident page asks to correct Paperless; settle it as removed there, the counter goes down and the document can be routed to Paperless again. Undo a routing to an ordinary folder and choose to remove the copy: the file is gone. Make a destination unreachable: the undo is refused and nothing changes.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-10 to AD-12, AD-18, AD-34, AD-35, AD-38
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `journal`, `reserved_names`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#routing-result-and-refusal
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#removing-a-copy-left-downstream
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#reserved-for-later-epics
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md

## Notes

- Person step: on the NAS, the administrator undoes one real routing after Paperless has taken the copy, corrects Paperless, settles the incident and routes the document again.
- The same change updates the spine (AD-11, AD-12, AD-35, AD-38) and `docs/destination-contract.md`, which says today that a person must place the file again by hand.
- Risk high: an undo deletes files in real folders. Check beyond the criteria: the fault test stops Pointsman at every step of an undo, and no file or original is lost.
- Decision (2026-12-13): the administrator approves this story, with risk high.
- Decision (2026-12-13): while an undo is incomplete, its incident closes only when the undo is started again and ends.
