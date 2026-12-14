---
id: 2
type: story
title: "A document dropped by mistake is discarded and can come back"
parent: epic-safe-routing
covers: [E03-REQ-22, E03-REQ-23, E03-REQ-24, E03-REQ-25, E03-REQ-26, E03-REQ-27, E03-REQ-28, E03-REQ-29, E03-REQ-63, E03-REQ-64, E03-REQ-65, E03-REQ-66]
okrs: [OKR-3]
invariants: [INV-3, INV-8]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: [1]
refined: true
hitl: false
risk: high
---

# A document dropped by mistake is discarded and can come back

## Description

Any person discards a waiting or held document after a confirmation, nothing is copied, and the document can return to its queue from the history as long as its original is kept.

## Requirements

**Discard**

- **E03-REQ-22 — Discard offered:** WHILE a document waits in a queue or is held, the web UI shall offer any person to discard it.
- **E03-REQ-23 — Discard confirmed:** WHEN a person asks to discard a document, the web UI shall ask for a confirmation that names the document and its retention period.
- **E03-REQ-24 — Discard:** WHEN a person confirms, Pointsman shall take the document out of its queue and keep its original for the retention period.
- **E03-REQ-25 — No copy made:** Pointsman shall not copy a discarded document to any destination.
- **E03-REQ-26 — Copies of a discarded document:** IF a document to discard has delivered copies, THEN the web UI shall ask the same decision for each copy as an undo.
- **E03-REQ-03 — Destinations checked first:** WHEN a person asks for an undo or a discard, Pointsman shall check each destination that received a copy before it changes anything.
- **E03-REQ-04 — Undo refused:** IF a destination is unreachable, THEN Pointsman shall refuse the undo or the discard, name the destination and change nothing.
- **Removal failed:** IF a copy cannot be removed, THEN Pointsman shall keep the document in its queue, name the destination and say that nothing was discarded.
- **Choice out of date:** IF the document is routed, discarded or being routed when the person confirms, THEN Pointsman shall change nothing and show the current state.
- **What follows:** WHEN a discard ends, the web UI shall show the next document of the queue and a link to take the discard back.

**History and return**

- **E03-REQ-27 — Discard recorded:** The history shall show each discarded document with the person and the time.
- **E03-REQ-28 (OKR-3) — Discard taken back:** WHILE the original of a discarded document is retained, the history shall offer to return the document to its queue.
- **E03-REQ-63 — Hold kept:** IF a discarded document was held, THEN Pointsman shall return it to its queue as held, for the same reason.
- **E03-REQ-64 — Routed meanwhile (INV-3):** IF another document with the same fingerprint was routed since the discard, THEN Pointsman shall return the discarded document as held.
- **E03-REQ-65 — Queue of a discarded document gone:** IF the queue of a discarded document no longer exists, THEN Pointsman shall apply the rules of an undo.
- **E03-REQ-12 (OKR-3) — Undo recorded:** WHEN an undo or a discard ends, the journal shall record the document, the person and the outcome of each copy.
- **Return recorded:** WHEN a discarded document returns, the journal and the history shall record the person and the time.
- **Old address:** WHEN a person opens the address of a discarded document, the web UI shall show its discard.

**Intake**

- **E03-REQ-29 — Discarded file dropped again:** IF intake takes a new file with the fingerprint of a discarded document, THEN Pointsman shall hold it and say the earlier document was discarded.
- **E03-REQ-66 — Discarded file brought back:** Pointsman shall apply the reappearing-file rule of E02 (E02-REQ-98) to the source of a discarded document.
- **Routed document named first:** WHERE the content was both routed and discarded before, Pointsman shall name the routed document.

**Pages**

- **Two languages:** The web UI shall show every new text in English and in French.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no silent double routing), `INV-8` (actor recorded)
- Must not change: routing, the one-tap choice of an entry, skip, undo, and the rules for removing a copy.
- Must not change: every document, routing, copy and event of an existing database after the migration.
- Not in this story: incidents for failed routings (S3); the purge, the setting of the retention period, opening the original from the history (S4); roles (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-22, 23, 24, 25 | Discard a waiting document without copies | Confirmation names it and the 90 days; it leaves the queue; its original is there; no destination changed | Automated test, browser |
| E03-REQ-22, 63 | Discard a held duplicate, then one held after a restore; return each | Held again, for the same reason and with the same explanation | Automated test |
| E03-REQ-26, 03 | Discard a partly delivered document: remove one copy, leave another | Same choices as an undo; one file gone, one incident | Automated test, browser |
| E03-REQ-04, removal failed | A destination missing; then a removal that fails | Document still in its queue, destination named | Automated test |
| Choice out of date | Confirm twice from two pages; confirm while it is routed | One discard; the second page shows the current state | Automated test |
| E03-REQ-27, 28, 12 | Read the history and the journal, then return the document | Row with person and time; "returned" with person and time; one event each | Automated test, browser |
| E03-REQ-64 | Discard; take the same content again, route it; return the first | Held as a duplicate of the routed document | Automated test |
| E03-REQ-65 | Remove the queue, then also the input, and return | Queue of the input; then refused with the reason, still discarded | Automated test |
| E03-REQ-29, routed named first | Drop the discarded content again, under another name | Held; the page says that the earlier document was discarded, with a link | Automated test, browser |
| E03-REQ-66 | The same source file comes back within the reappear period | Deleted again, no new document | Automated test |
| Old address | Open `/documents/<id>` of a discarded document | The page of its discard | Automated test |
| Migration | Open a database of version 0.7.0 with documents in every state, routings, copies, incidents and claims | Same rows, same indexes, no broken reference; older databases too | Automated test, container trial |
| Two languages | Browser in French, then in English | No missing text | Automated test, browser |

Verify: Discard a waiting document: the confirmation names it, it leaves the queue and the history shows who discarded it and when; return it to its queue and route it. Discard a held duplicate: it leaves the queue without being routed. Drop the discarded file again under another name: it is held and says the earlier one was discarded.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-safe-routing/epic-safe-routing.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-7, AD-10, AD-13, AD-18, AD-35, AD-38
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, section `journal`
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#held-duplicate-minimal-guard-in-e02
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#reserved-for-later-epics
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md

## Notes

- Assumption: discarding is an action beside "skip", not an entry: it needs no configuration and no name that belongs to one installation. This replaces the reserved "trash" entry of E02's UX.
- Assumption: until S4 purges anything, the page says "at least 90 days".
- Risk high: the migration rebuilds the table of the documents.
- The word is "discard" in English and "écarter" in French.
