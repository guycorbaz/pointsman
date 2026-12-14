---
type: epic
title: "E03: Safe routing"
parent: initiative-pointsman-v1
covers: [E03, CAP-2, CAP-3, CAP-4, CAP-15]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-8, INV-9, INV-10]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
refined: true
risk: high
---

# E03: Safe routing

## Description

Delivers retention (90 days by default), undo, discarding a waiting document after a confirmation (open to any person until E06 brings roles), the fingerprint index with its retention (extending E02's minimal guard), journal retention, and incidents. Failed, refused and interrupted routes, copies left downstream, and copies to a destination that takes files still there after the configured delay become incidents in the journal, which E10 alerts on. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person corrects a wrong routing from the history or discards a document dropped by mistake, learns what still needs attention, and no original is lost before its retention ends.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-2 | Documents found missing downstream (Kesh reconciliation, project review) per month | "regularly" | ≤ 1 | 0 over 3 months | 0 over 6 months | The administrator's note at each Kesh reconciliation and project review | S3, S4 |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | S1, S2 |

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall remove the copies it may remove, keep the document queued, and track copies left downstream.
- **INV-2 — Verified release:** Pointsman shall release the original of a document only after it verifies every copy against the fingerprint.
- **INV-3 — No silent double routing:** IF the fingerprint of a document is in the fingerprint index, THEN Pointsman shall hold the document until a person confirms the routing.
- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-9 — No hidden half route:** IF Pointsman restarts during a route, THEN Pointsman shall report the route as incomplete.
- **INV-10 — Retained originals:** Pointsman shall keep each released original for the configured retention period.

## Requirements

### Undo a routing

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

### Corrections left to a person

- **E03-REQ-15 — Downstream correction needed:** WHEN an undo or a discard leaves a delivered copy downstream, Pointsman shall open an incident for that copy.
- **E03-REQ-16 — Copy left by another entry:** WHEN a person leaves a copy downstream while routing with another entry, Pointsman shall open an incident for that copy.
- **E03-REQ-17 — Owner of the correction:** The web UI shall say that the owner of each receiving application corrects its records.
- **E03-REQ-18 — Incidents listed:** The web UI shall list the open incidents with their kind, document, destination and opening time.
- **E03-REQ-19 — Incidents visible:** WHILE an incident is open, every page shall show the number of open incidents.
- **E03-REQ-20 — Correction done:** WHEN a person marks an incident about a copy as settled, Pointsman shall close it.
- **E03-REQ-70 — Removed or kept there:** WHEN a person settles an incident about a copy, the web UI shall ask whether the document was removed there or kept there.
- **E03-REQ-71 — Removed there:** WHEN a person answers that the document was removed there, Pointsman shall allow a new delivery to that destination.
- **E03-REQ-72 — Kept and wanted:** WHEN a new routing counts a delivered copy for one of its destinations, Pointsman shall close the incident about that copy.
- **E03-REQ-61 — Settled once:** WHEN a person has settled an incident about a copy, Pointsman shall not open another one for the same copy and problem.
- **E03-REQ-62 — Copy removed:** WHEN Pointsman removes a copy, Pointsman shall close the incidents about that copy.
- **E03-REQ-21 — Incidents recorded:** The journal shall record the opening and the closing of each incident with its actor.

### Discard a document

- **E03-REQ-22 — Discard offered:** WHILE a document waits in a queue or is held, the web UI shall offer any person to discard it.
- **E03-REQ-23 — Discard confirmed:** WHEN a person asks to discard a document, the web UI shall ask for a confirmation that names the document and its retention period.
- **E03-REQ-24 — Discard:** WHEN a person confirms, Pointsman shall take the document out of its queue and keep its original for the retention period.
- **E03-REQ-25 — No copy made:** Pointsman shall not copy a discarded document to any destination.
- **E03-REQ-26 — Copies of a discarded document:** IF a document to discard has delivered copies, THEN the web UI shall ask the same decision for each copy as an undo.
- **E03-REQ-27 — Discard recorded:** The history shall show each discarded document with the person and the time.
- **E03-REQ-28 (OKR-3) — Discard taken back:** WHILE the original of a discarded document is retained, the history shall offer to return the document to its queue.
- **E03-REQ-63 — Hold kept:** IF a discarded document was held, THEN Pointsman shall return it to its queue as held, for the same reason.
- **E03-REQ-64 — Routed meanwhile (INV-3):** IF another document with the same fingerprint was routed since the discard, THEN Pointsman shall return the discarded document as held.
- **E03-REQ-65 — Queue of a discarded document gone:** IF the queue of a discarded document no longer exists, THEN Pointsman shall apply the rules of an undo.
- **E03-REQ-29 — Discarded file dropped again:** IF intake takes a new file with the fingerprint of a discarded document, THEN Pointsman shall hold it and say the earlier document was discarded.
- **E03-REQ-66 — Discarded file brought back:** Pointsman shall apply the reappearing-file rule of E02 (E02-REQ-98) to the source of a discarded document.

### Problems reported

- **E03-REQ-30 — Route not completed (OKR-2):** WHEN a routing is refused, failed or incomplete, Pointsman shall open an incident for the document.
- **E03-REQ-31 — One incident per problem:** WHILE an incident is open, Pointsman shall not open a second one for the same problem.
- **E03-REQ-32 — Route completed at last:** WHEN the document of a routing incident is routed or discarded, Pointsman shall close the incident.
- **E03-REQ-33 — Routing that does not end:** WHEN a routing runs longer than the routing alarm time, Pointsman shall open an incident that closes when the routing ends.
- **E03-REQ-34 — Snapshot failed:** WHEN a nightly snapshot fails or is skipped, Pointsman shall open an incident that closes at the next successful snapshot or when snapshots are turned off.
- **E03-REQ-35 — Delay per destination:** WHERE a destination takes files, the configurator shall offer a delay within which each copy is expected to be taken.
- **E03-REQ-36 — No delay set:** WHERE a destination has no such delay, Pointsman shall not open an incident for a copy still present.
- **E03-REQ-69 — Delay in both forms:** The configurator and the TOML file shall carry the delay of each destination.
- **E03-REQ-37 (OKR-2) — Copy not taken:** WHEN a copy is still present after the delay of its destination, Pointsman shall open an incident.
- **E03-REQ-38 — Copy taken late:** WHEN Pointsman finds that the copy of such an incident is gone, Pointsman shall close the incident.
- **E03-REQ-39 — Nothing deleted:** Pointsman shall not delete or move a copy because it was not taken.
- **E03-REQ-40 — Destination unreachable:** IF a destination is unreachable when Pointsman looks for a copy, THEN Pointsman shall leave the copy and its incident unchanged.

### Retention

- **E03-REQ-41 — Retention of originals (INV-10):** Pointsman shall keep the original of a routed or discarded document for 90 days unless the administrator sets another period.
- **E03-REQ-42 — Retention start:** WHEN a routing or a discard ends, Pointsman shall start the retention period of the original.
- **E03-REQ-43 — Waiting originals kept:** WHILE a document waits in a queue or is held, Pointsman shall keep its original.
- **E03-REQ-44 — Retention end:** WHEN the retention period of an original is over, Pointsman shall delete the original and keep the document in the history.
- **E03-REQ-45 — Retention shown:** The history shall show until when each original is kept, or that it has expired.
- **E03-REQ-46 — Original retrievable:** WHILE an original is retained, the history shall let a person open or download it.
- **E03-REQ-47 — Expired original:** IF an original has expired, THEN the history shall offer neither the undo nor the return to the queue.
- **E03-REQ-67 — Expired document and intake:** Pointsman shall not match an expired document in the reappearing-file rule (E02-REQ-98); the fingerprint index then holds the file.
- **E03-REQ-48 — Fingerprint index (INV-3, OKR-2):** IF a new file has a fingerprint in the fingerprint index, THEN Pointsman shall hold it until a person confirms.
- **E03-REQ-49 — Index retention:** Pointsman shall keep each fingerprint for 365 days after the last routing or discard unless the administrator sets another period.
- **E03-REQ-50 — Index floor:** WHILE a document waits or its original is retained, Pointsman shall keep its fingerprint.
- **E03-REQ-51 — Undo and the index:** WHEN a routing is undone, Pointsman shall keep the fingerprint in the index.
- **E03-REQ-52 — Journal retention:** Pointsman shall keep each journal event for 365 days unless the administrator sets another period.
- **E03-REQ-53 — Journal outlives originals:** IF the journal period is shorter than the retention of originals, THEN Pointsman shall refuse the configuration.
- **E03-REQ-54 — Open matters kept:** WHILE a document waits, has a retained original or has an open incident, Pointsman shall keep its journal events.
- **E03-REQ-74 — History follows the journal:** WHEN the last journal event of a document is purged, Pointsman shall remove the document from the history.
- **E03-REQ-55 — Shortest periods:** IF a retention period is shorter than 7 days, THEN Pointsman shall refuse the configuration.
- **E03-REQ-56 — Settings in both forms:** The configurator and the TOML file shall carry the three retention periods.
- **E03-REQ-68 — Shorter period confirmed:** WHEN a configuration shortens a retention period, Pointsman shall ask for a confirmation before it saves, also for an import.
- **E03-REQ-57 — Purges and snapshot apart:** Pointsman shall run the purges each night after the snapshot, also when the snapshot is off, skipped or failed.
- **E03-REQ-58 — Purge recorded:** WHEN a purge ends, the journal shall record its kind and the number of items removed.
- **E03-REQ-59 — Purge failed:** IF a purge fails, THEN Pointsman shall open an incident that closes at the next successful purge.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | A wrong routing is undone from the history | E03-REQ-01, E03-REQ-02, E03-REQ-03, E03-REQ-04, E03-REQ-05, E03-REQ-06, E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-10, E03-REQ-11, E03-REQ-12, E03-REQ-13, E03-REQ-14, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-18, E03-REQ-19, E03-REQ-20, E03-REQ-21, E03-REQ-60, E03-REQ-61, E03-REQ-62, E03-REQ-70, E03-REQ-71, E03-REQ-72, E03-REQ-73 | INV-1, INV-2, INV-3, INV-8, INV-9 | OKR-3 |
| **S2** | A document dropped by mistake is discarded and can come back | E03-REQ-22, E03-REQ-23, E03-REQ-24, E03-REQ-25, E03-REQ-26, E03-REQ-27, E03-REQ-28, E03-REQ-29, E03-REQ-63, E03-REQ-64, E03-REQ-65, E03-REQ-66 | INV-3, INV-8 | OKR-3 |
| **S3** | What went wrong waits on one page | E03-REQ-30, E03-REQ-31, E03-REQ-32, E03-REQ-33, E03-REQ-34, E03-REQ-35, E03-REQ-36, E03-REQ-37, E03-REQ-38, E03-REQ-39, E03-REQ-40, E03-REQ-69 | INV-8, INV-9 | OKR-2 |
| **S4** | Originals, fingerprints and journal are kept as long as decided | E03-REQ-41, E03-REQ-42, E03-REQ-43, E03-REQ-44, E03-REQ-45, E03-REQ-46, E03-REQ-47, E03-REQ-48, E03-REQ-49, E03-REQ-50, E03-REQ-51, E03-REQ-52, E03-REQ-53, E03-REQ-54, E03-REQ-55, E03-REQ-56, E03-REQ-57, E03-REQ-58, E03-REQ-59, E03-REQ-67, E03-REQ-68, E03-REQ-74 | INV-3, INV-10 | OKR-2 |

## Done when

- A routing undone from the history puts the document back in its queue, and a dropped duplicate is held through the fingerprint index (INV-3).
- Undo removes an unchanged copy only where the administrator allowed deletion or a person confirms it, reports every copy left downstream, and says each consumer's own records are corrected by their owner.
- A waiting document is discarded after a confirmation and returned to its queue from the history.
- A route interrupted by a restart, and a copy not taken within the delay of its destination, each show as an open incident until they are settled (INV-9).
- A released original stays retrievable for the configured retention period (INV-10).

## Boundaries

- Non-goal: undo inside Paperless through its API (v2).
- Non-goal: alert emails for incidents; E10 owns them.
- Non-goal: Pointsman is not an archive; legal retention belongs downstream.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E03 (saved notes)

## Notes

- Open question: OQ-8 — OKR-3 has no baseline ("unknown"); who records the current rate of corrected routings, and when? Owner: administrator; before the first monthly reading.
- Decision (2026-12-13): E03 is built next, before E04, in the order of the Epic map.
- Decision (2026-12-13): until E06 brings roles, any person may discard a waiting document, after a confirmation; the original stays recoverable for the whole retention period (settles PRD OQ-17). E06 restricts the action to the administrator.
- Decision (2026-12-13): a copy not taken after a delay is reported, with a delay per destination; Pointsman deletes nothing because of it (settles `expect_taken_within`, spine AD-34).
- Decision (2026-12-13): Kesh will later take its files by itself, like Paperless. No requirement changes: the consumer behaviour and the delay are settings of each destination. Until then its files wait for a manual import.
- Decision (2026-12-13): E03 serves any receiving application, not only the ones of this installation (INV-11): every behaviour comes from the settings of a destination, and a case they cannot describe gets a new setting, never a special case in the code.
- Assumption: no epic PRD, UX or architecture run for E03; the initiative PRD, the spine (AD-10 to AD-13, AD-18, AD-34, AD-35) and E02's UX already settle the behaviour, and each story's plan settles its screens and its migration.
- Assumption: discarding is an action Pointsman always offers, with its own document state, and not a copy to a "discarded" destination or a configured entry (settles WF-M1 and RM-I4 for E03). S2 updates spine AD-10 and AD-13 in the same change, and shows the 90-day default until S4 makes the period a setting.
- Assumption: an incident that Pointsman can check closes by itself; one about a copy also closes when a person marks it settled.
- Assumption: S1 amends the spine in the same change: an undo is written ahead and recovered like a routing (AD-11, AD-12), and Pointsman closes by itself an incident it can check, while a person settles the others (AD-38).
- Assumption: E03 records incidents only; the outbox of alert emails (AD-16) comes with E10.
- Decision (2026-12-13): settling an incident about a copy asks "removed there" or "kept there"; only "removed there" allows a new delivery to that destination. Pointsman still never delivers twice by itself; S1 amends spine AD-35 in the same change.
- Decision (2026-12-13): an undo leaves a copy at a destination since removed from the configuration and opens an incident; the administrator expects the case to be rare.
- Decision (2026-12-13): a document leaves the history, with its file name, when its last journal event is purged.
- Decision (2026-12-13): the administrator approves the split of E03 into four stories, in order S1, S2, S3, S4.
- Assumption: a deleted original can remain in the nightly snapshot and the one before it, until both are replaced.
- Assumption (2026-12-14, told to the administrator): the purges ship switched off and the administrator switches them on; this narrows E03-REQ-41, E03-REQ-44, E03-REQ-49 and E03-REQ-52. A change that purges sooner asks for a confirmation.
- Decision (2026-12-14): E03 and E04 are built without a release in between.
- Parked: a source file gone before Pointsman recorded its deletion (`deferred-work.md`); no document is lost.
