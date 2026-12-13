---
title: 'A document seen twice waits for a person'
type: feature
ticket: '5'
created: '2026-12-13'
status: built
baseline_revision: '4111cc7f0f4dc9cec4d65e0b7513e62c8bd6d172'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-a-document-seen-twice-waits-for-a-person.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-93, E02-REQ-94, E02-REQ-98, E02-REQ-129, INV-3, OKR-2

**Problem:** A file dropped twice, or brought back by a sync client, becomes a second ordinary document, so it could be routed twice without anyone noticing.

**Approach:** `take_document` holds a document whose fingerprint another document already has, and the web UI shows why with a link to the earlier one. Intake deletes again a file that comes back unchanged within the input's `reappear_days`, and journals it.

## Boundaries & Constraints

**Always:**
- INV-3 (no silent double routing).
- The look-up of the earlier document, the new row and its events are in one transaction.
- A reappearing source is deleted only under the rules of S2 for a committed source: equal fingerprint, the stored copy of the document it matches read back equal, and the source unchanged right before the deletion. Any doubt keeps the source.
- A held document keeps its place in the queue, and can be opened, previewed, downloaded, claimed and skipped like any other.
- Logs hold ids and error kinds; never a file name or a path.
- Texts in English and French, with the keys of `EXPERIENCE.md` where it has them.

**Never:**
- No confirmation, no release of a hold and no routing (2.3). No discard or delete action. No hold after a restore (2.6).
- No fingerprint index of its own, no trash, no setting for holds (E03). No new migration: 0002 has every column.
- No other change to the intake rules of S2. No code path deletes a file under `<data>/documents/`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-93 | Same content again | Same or another name, same or another input | `held`, reason `duplicate`, `duplicate_of` the latest earlier document with this fingerprint; source deleted | — |
| E02-REQ-93 | Third copy | Two documents exist, the second held | Held; `duplicate_of` the second | — |
| E02-REQ-93 | Journal | A document is held | `document.taken` with `state: held`, `held_reason`, `duplicate_of`; and `document.held` with `reason: duplicate` and `duplicate_of` | Neither without the row |
| E02-REQ-94 | Held document opened | Earlier one still in a queue | Condition panel with its reason, file and queue, and a link to it | — |
| E02-REQ-94 | Held document opened | Earlier one left its queue | Panel says that the same content was taken before; no dead link | — |
| Held in order, skip | Older queued, then held, then queued | Skip | Each in intake order; the held one is not passed over | — |
| No routing before confirmation | Held document | Claim, skip, view, list, restart | Stays `held` | — |
| No discard exit | Held document's page | — | No discard or delete action | — |
| E02-REQ-98 | File comes back | Same path, size, time and fingerprint, within the window | Deleted again; one `document.source_reappeared` with the document and the input; no new document | — |
| E02-REQ-98 | File comes back with other content | Same path, size and time; other fingerprint | Taken as new | — |
| E02-REQ-98 | Stored copy damaged or missing | File comes back unchanged | Source kept and shown, as after a crash (`copy_unverified`) | No deletion |
| E02-REQ-98 | Source cannot be deleted again | Read-only folder | Kept and shown in error; hashed once; tried again; the event only once it is deleted | — |
| E02-REQ-129 | Window | No `reappear_days`; `0`; deletion older than the window | 7 days; no check; taken as new, hence held | — |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-s5`, branch `feat/duplicate-hold`.

- `src/store/documents.rs` -- `take_document` always inserts `'queued'`; `pending_sources` finds sources never seen deleted; `record_source_deleted` sets `source_deleted_at`; `Waiting` has count and oldest; `Document` has no state; `IN_QUEUE` already includes `held`
- `src/store/journal.rs` -- `record`, `Event`
- `src/intake/mod.rs` -- `finish_earlier` hashes the source, compares, reads the stored copy back and deletes: the reappearance check takes the same path. `delete_source` and `keep_source` record the result; `Observation::document` holds what is needed to try again
- `src/intake/tests.rs` -- `World` with its injected clock and file operations. `a_second_file_with_the_same_content_is_another_document` changes: the second one is now held
- `src/config/mod.rs` -- `Input::reappear_days`, validated 0 to 90, default 7; unused so far
- `src/web/queue.rs`, `templates/queue.html`, `templates/document_list.html` -- queue view and list; the panel goes at the top of the entry column, the badge beside the file name in the header and in each list row
- `src/web/page.rs` (`QueueLine`), `templates/layout.html` -- the attention dot after the count of a queue
- `src/web/overview.rs` -- `needs_attention` and the queue rows (`overview-held`)
- `locales/*/queue.ftl`, `assets/app.css`, `docs/journal.md`, `docs/configuration.md`, `README.md`

## Tasks & Acceptance

**Execution:**
- [x] `src/store/` -- the hold with its events; documents deleted within a window by path, size and time; the event `document.source_reappeared`, in the transaction that updates the document; the held count per queue
- [x] `src/intake/` -- the reappearance check, before a file is taken as new
- [x] `src/web/`, `templates/`, `locales/`, `assets/` -- condition panel and badge, attention dot with its accessible name, `overview-held`; a held document needs attention on `/`
- [x] `docs/journal.md`, `docs/configuration.md` (what is held, what `reappear_days` does), `README.md`
- [x] Tests -- every matrix row, among them `duplicate_held` and `reappearing_source_deleted_again` of the AD-33 table; the log check of `World` stays in force

**Acceptance Criteria:**
- E02-REQ-94: WHILE a held document is open, the web UI shall show its panel in English and in French, at 1400 and 800 px, with no CSP error.
- INV-3: WHILE a document is held, no request of this version shall change its state.

## Implementation Notes

- One query, `earlier_documents`, gives the pending sources first, then the deleted ones within the window, the latest first; each part uses its partial index of 0002.
- A returned file that disappears before Pointsman deletes it is not journaled: Pointsman did not delete it.
- A returned file that stays also writes `document.source_kept`, once per document as before.
- Titles of the hold: `document-held-duplicate-queued-title` and `document-held-duplicate-taken-title`. The key `document-held-duplicate-title` of `EXPERIENCE.md` is left to 2.3, for an earlier document that was routed.

## Plan Change Log

## Review Triage Log

| # | Finding | Verdict | Evidence | Route |
| --- | --- | --- | --- | --- |
| 1 | A kept returned file is still deleted after its window, or with `reappear_days = 0` | medium | `scan` retries `kept` without `reappearance_start`; a restart would give another result | patch |
| 2 | No event when the database fails, or the process stops, right after the second deletion | low | Real, as for the first deletion in S2. The document and its copy are safe; a fix needs one more stored state | rejected |
| 3 | A returned file is taken for a crash leftover when the first deletion was never recorded | low | The row stays pending although the source is gone; the file is deleted without `document.source_reappeared`. The document is safe. Comes from S2 | defer |
| 4 | Title and text of the panel come from different conditions | low | `condition_title` looks at the state, `condition` also at the queues of the person; reachable from 2.3 on | patch |
| 5 | `contract.yaml` describes `document.held` for a restore only | low | Stories 2.3 and 2.6 read it; updated with the change | patch |

## Design Notes

- **Risk medium, not low as in the ticket:** the story adds a second case in which intake deletes a source.
- **`document.held` for duplicates:** the ticket asks for this event with the reason and the earlier document; `contract.yaml` describes it only for a restore, and puts the reason in `document.taken`. Both are written: the approved ticket governs, and nothing of the contract is lost. The actor is `system:intake`.
- **Texts missing in `EXPERIENCE.md`:** its title says "already routed", which is false while nothing was routed. For an earlier document that waits, the title is "Held: same content already waiting" / "Retenu : même contenu déjà en attente", with the body `document-held-duplicate-queued` and a link "See the earlier document" / "Voir le document précédent". For one that left its queue, which cannot happen before 2.3, a neutral sentence is enough; 2.3 replaces it.
- **The time of `source_deleted_at` after a reappearance** becomes the new deletion, so that a client which brings the file back each day stays covered.
- **Order of the two look-ups:** a pending source first (a crash), then a reappearance. A match of the second kind never becomes a pending source: if its deletion fails, the observation remembers it, and a restart finds it again by the same look-up.
- **The window uses the wall clock** of the stored times, not the monotonic clock of the scans; tests set the stored time.

## Verification

**Commands:**
- The format, lint, build, test and image commands of `AGENTS.md` -- expected: success
- `scripts/smoke-test.sh` and `scripts/scan-image.sh` on the image -- expected: success
- Container: drop a PDF, then the same PDF under another name, then put the first back with its old time (`cp -p`) -- expected: one queued and one held document; the returned file is gone and journaled; `docker logs` without name or path

**Manual checks (if no CLI):**
- Browser, French and English, 1400 and 800 px: panel, badge, link to the earlier document, dot, overview, skip.
