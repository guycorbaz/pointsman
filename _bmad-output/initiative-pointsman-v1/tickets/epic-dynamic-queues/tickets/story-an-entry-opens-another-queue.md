---
id: 1
type: story
title: "An entry opens another queue"
parent: epic-dynamic-queues
covers: [E04-REQ-01, E04-REQ-02, E04-REQ-03, E04-REQ-04, E04-REQ-05, E04-REQ-06, E04-REQ-07, E04-REQ-08, E04-REQ-09, E04-REQ-10, E04-REQ-11, E04-REQ-12]
okrs: [OKR-3]
invariants: [INV-4, INV-11]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
after: ["3.4"]
refined: true
hitl: false
risk: medium
---

# An entry opens another queue

## Description

An entry of a queue sends the document to another queue, where the person goes on with the next choice, and can send it back.

## Requirements

- **E04-REQ-01 — Entry that opens a queue:** The configuration shall let an entry either follow a route or open a queue, never both.
- **E04-REQ-02 — Document moved (INV-4):** WHEN a person chooses an entry that opens a queue, Pointsman shall move the document to that queue and copy nothing.
- **E04-REQ-03 — Same document next:** WHEN a document has moved, the web UI shall show that document in its new queue.
- **E04-REQ-04 — Hold and copies kept:** Pointsman shall keep the hold and the delivered copies of a document that moves.
- **E04-REQ-05 — Way back:** WHILE a document waits in a queue that an entry opened for it, the web UI shall offer to send it back to the queue it came from.
- **E04-REQ-06 — Queue before gone:** IF the queue that a document came from no longer exists, THEN the web UI shall not offer the way back.
- **E04-REQ-07 — Move recorded:** WHEN a document moves or goes back, the journal shall record the person, both queues and the entry.
- **E04-REQ-08 — Choice out of date:** IF the document left its queue or is being routed when a person chooses, THEN Pointsman shall change nothing and show the current state.
- **E04-REQ-09 — Undo after a move:** WHEN a routing is undone, Pointsman shall return the document to the queue where its entry was chosen, with its way back.
- **E04-REQ-10 — Opened queue checked:** IF an entry opens an unknown queue or its own queue, THEN Pointsman shall refuse the configuration.
- **E04-REQ-11 — Queue in use:** IF a configuration removes a queue where documents wait, THEN Pointsman shall refuse it, also when the queue is fed by entries only.
- **E04-REQ-12 — Back to the queue before:** WHEN a document that came by a move was routed or discarded and its queue offers no other document, the web UI shall go on with the queue that the document came from.
- **Two languages:** The web UI shall show every new text in English and in French, with the help of the new settings.

## Invariants & Boundaries

- Binding invariants: `INV-4` (when in doubt, nothing), `INV-11` (settings only, no application name)
- Must not change: what an entry with a route does; the order of the documents; skip, discard, undo.
- Not in this story: folders to choose (S2); rights per queue (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E04-REQ-01, 10 | Entry with a route and a queue, with neither, with an unknown queue, with its own queue | Refused at the field, in both forms; a valid one makes the round trip | Automated test, browser |
| E04-REQ-02, 03, 07 | Choose the entry | Document in the other queue and on the screen; no copy, no routing; one event | Automated test, browser |
| E04-REQ-04 | Move a held document, and a partly delivered one | Still held for the same reason; same copies | Automated test |
| E04-REQ-05, 06 | Two moves in a row, back twice; then remove a queue | Back one step each time; no offer when the queue is gone | Automated test, browser |
| E04-REQ-08 | Choose from two pages; choose while it is routed | One move; the second page shows the current state | Automated test |
| E04-REQ-09 | Move, route, undo; move, discard, return | In the second queue, with its way back | Automated test |
| E04-REQ-11 | Remove a queue where a moved document waits | Refused | Automated test |
| E04-REQ-12 | Move and route with the second queue empty, then with another document in it; two moves, then route; discard in the second queue | Next document of the first queue; of the second queue; of the nearest queue before that offers one | Automated test, browser |
| Restart, restore | Stop after a move; restore from a snapshot | Document in its queue; held after the restore | Automated test |
| Upgrade | Database of 0.8.0 | Same rows | Automated test, container trial |

Verify: Configure an entry that opens a second queue. Choose it: the same document shows in the second queue and nothing was copied. Send it back, then choose again and route it from there; undo the routing: the document is back in the second queue.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-dynamic-queues/epic-dynamic-queues.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-5, AD-6, AD-10, AD-11, AD-15, AD-34, AD-35
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#reserved-for-later-epics

## Notes

- Assumption: moving a held document needs no confirmation, because nothing is copied. The hold is confirmed at the routing.
- Assumption: two queues may open each other; each step is a person's choice.
