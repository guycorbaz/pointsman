---
title: 'One choice copies to every destination, verified'
type: feature
ticket: '3'
created: '2026-12-13'
status: built
baseline_revision: 'ca3292e8bbd7e850f5291b593c69e34680767af3'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-one-choice-copies-to-every-destination-verified.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-17, E02-REQ-19, E02-REQ-38, E02-REQ-41, E02-REQ-42, E02-REQ-43, E02-REQ-44, E02-REQ-45, E02-REQ-46, E02-REQ-47, E02-REQ-48, E02-REQ-49, E02-REQ-50, E02-REQ-51, E02-REQ-52, E02-REQ-53, E02-REQ-54, E02-REQ-55, E02-REQ-56, E02-REQ-57, E02-REQ-58, E02-REQ-66, E02-REQ-67, E02-REQ-68, E02-REQ-72, E02-REQ-74, E02-REQ-79, E02-REQ-80, E02-REQ-81, E02-REQ-84, E02-REQ-85, E02-REQ-86, E02-REQ-87, E02-REQ-88, E02-REQ-89, E02-REQ-90, E02-REQ-91, E02-REQ-92, E02-REQ-95, E02-REQ-96, E02-REQ-97, E02-REQ-109, E02-REQ-110, E02-REQ-111, E02-REQ-114, E02-REQ-122, E02-REQ-125, E02-REQ-126, E02-REQ-128, E02-REQ-134, E02-REQ-135; INV-1, INV-2, INV-3, INV-5, INV-8, INV-9; OKR-1, OKR-2

**Problem:** Pointsman takes documents and shows them, but cannot send them anywhere.

**Approach:** One choice runs the entry's route: check every destination, stage and verify every copy, publish each by a rename that never replaces, then mark the document routed. Whatever fails, stops or hangs is recorded, shown, and can be finished later without a second delivery.

**Decision (administrator, 2026-12-13) — never deliver twice by itself.** A copy that was delivered and is no longer at its path, or changed there, still counts as delivered, whatever the consumer. Pointsman says so and does not copy it again. To deliver it again, a person takes the file from Pointsman's page. This replaces the skip rule of AD-27 and AD-35, which delivered it again.

## Boundaries & Constraints

**Always:**
- INV-1, INV-2, INV-3, INV-5, INV-8, INV-9 as the architecture states them; the contract's outcome codes, journal events and routes.
- **Delivered** means a copy row in state `present`, `gone`, `changed` or `left`; only `removed` is not delivered. A destination with a delivered copy is skipped, whatever the entry. A document is partly delivered while it waits with a delivered copy.
- Every state change of a document, routing, step or copy commits with its journal event, in `store`.
- A file is deleted at a destination only if Pointsman created it, its content still matches, and the destination allows it or a person confirmed.
- No file operation at a destination runs without a deadline, also at the start and in a web request.
- The log holds ids and codes only.

**Never:** overwrite a file; a hard link at a destination; create a folder; resume a routing after a restart; undo, retention, trash, incidents (E03); delete a released original; release or tag a version.

## I/O & Edge-Case Matrix

The fault tests of AD-33 that name S3 are part of this matrix, under their names; `crash_between_publish_and_commit_consumed` holds as written. The cases below add to them.

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-42, 53, 58, 66, 125 | Two destinations, one `takes` listed last | Choose the entry | Both staged and verified, `takes` published first; one `routing.done`; document routed; original kept | No error expected |
| E02-REQ-38, 135 | Same, in the browser | Outcome within 30 s | Success message over the next document, until the next action | After 30 s: a pending fragment that polls `/routings/{id}` |
| E02-REQ-43, 44, 45, 72 | Any destination check fails, also for one to skip | Choose the entry | No file created; every failed destination named with its reason; same document, entries enabled | `refused` |
| E02-REQ-90 | A delivered copy is gone or changed | Choose an entry that covers it | State recorded and journaled; nothing copied there; the missing copies published; routing done | The result says which copies were delivered earlier, never that they are in place |
| E02-REQ-90 | Every destination already holds a delivered copy | Choose the entry | No copy made; routing done | No error expected |
| E02-REQ-126 | Route leaves out delivered copies | First tap | One confirmation; leave or remove for each `present` copy; a `gone` or `changed` one is listed without a choice | Without decisions: `copy_undecided`, nothing written |
| E02-REQ-80 | Remove a copy that changed, is gone, or was already there before Pointsman | Confirm | File untouched; state recorded; the page says why | — |
| E02-REQ-95, 96 | Held and partly delivered | Choose and confirm | One confirmation covers both; `document.confirmed` with the person | Without: `hold_unconfirmed` |
| E02-REQ-55 | Two documents chosen at once | Second while the first runs | Second waits, and its page says so | — |
| E02-REQ-41 | Double tap on one document | Second submit while the first waits or runs | Joins the first one's result; never starts a second routing, even when the first fails | After the end: the document's state is shown |
| E02-REQ-109 | Publish passes its deadline | `uncertain` step | Routing failed; next routing settles the step before it plans | Cannot tell: refused `uncertain`, nothing written |
| E02-REQ-56, 92 | Start with a hung or unmounted share | A running routing | Pointsman starts; the document is back in its queue; the step stays `uncertain` | Settled by the next routing |
| E02-REQ-111 | A share hangs during a routing | Deadline or alarm time passed | Other pages answer; `/health` says `degraded` with 200 | 503 only when the executor ended or the database cannot be read |
| E02-REQ-17, 122 | A revision drops an entry or destination in use | Waiting or running routing; `present` copy or `uncertain` step of a waiting document | Refused `state.in_use`, objects listed | — |
| E02-REQ-134 | Mode or group cannot be set | Stage | Step fails `io_error`; nothing published | `.part` removed |

</frozen-after-approval>

## Design Notes

The sources leave these open, or the safe reading is clear.

- **A share that is not mounted proves nothing.** The probe (AD-29) reads an absent file as `gone`. It does so only when
  the folder exists and its marker is there; otherwise the step stays `uncertain`, and the next routing of the document
  probes again before it plans, and is refused while the probe cannot tell.
- **Removing the `.part` file decides, not looking at it.** Deleting it succeeds: not published, and a publish still
  blocked in an abandoned thread can no longer succeed. It is not there: the rename happened.
- **An abandoned operation cleans up after itself.** It checks a flag between two pieces, and removes its own `.part`.
  Recovery also removes the `.part` files of steps that failed on their deadline.
- **Removals asked for with another entry run after the destination check**, so that a refused routing deletes nothing.
- **Order of the start:** recovery of running routings, then the hold after a restore, then the web server, intake and
  jobs. The documents that recovery returns to a queue are held too.
- **The executor is a thread like `intake` and `jobs`** (`src/task.rs`), with a channel. Deadlines are injected, and the
  tests use short ones; no paused tokio time.
- **No script is needed** to confirm a held document or another entry: the first tap answers with the panel and its
  confirmation.
- **`uncertain` becomes a refusal code**, `routing-refused-uncertain`: "Pointsman cannot tell yet whether *destination* received its copy, because its folder is not available." The contract and EXPERIENCE.md get it in English and French.
- **The id of a routing is reserved when it is submitted**, so that a page can poll a routing that waits its turn.
- **The triage time ends at the tap**, not when the routing gets its turn.
- **At the start, each destination gets a short deadline** (10 s), so that a hung share delays the start and never prevents it.
- **A routing starts at once**: the executor wakes on a submission, not on the next tick of `Task`.
- **A stop of the process ends the routing between two operations**; the next start reports it incomplete.
- **`routing-done-remaining` says "The others were delivered earlier."** instead of "All copies are now in place".
- **File operations shared with intake** (`pump`, `read_back`, `hex`, `sync_folder`) move to one place; they are not written twice.

## Code Map

- `src/store/documents.rs` -- `find_document`, `Place`, `Hold`, `waiting`, `removed_queues_in_use` (the state check to
  extend with destinations and entries, E02-REQ-17 and 122); `src/store/claims.rs` -- `next_free`, `taken_at` for the
  triage time; `src/store/journal.rs` -- `Event` lacks `routing_id`; `src/store/migrations.rs`
- `src/store/snapshot.rs` -- `hold_after_restore` looks at `queued` only
- `src/intake/files.rs` -- `pump`, `read_back`, `hex`, `sync_folder`, the trait that tests make fail
- `src/config/folders.rs` -- `mount_id`, private, for `staging_unusable`
- `src/web/queue.rs`, `templates/queue.html` -- disabled entries, `condition`; `src/web/overview.rs`; `src/web/mod.rs`
  `health`
- `assets/js/htmx-4.0.2.min.js` -- attribute names to check, as in 2.2
- `src/task.rs` -- `Task`, `Work`; `src/main.rs` -- start order, `stop_all`
- `src/web/page.rs` -- `Context`, notices on every page; `src/web/tests.rs` -- the test application to reuse
- `src/config/mod.rs` -- `Destination`, `Entry`, `Action`; `config::parse_toml` reads the recorded revision

## Tasks & Acceptance

**Execution:** in this order, each part tested before the next.
- [x] `src/store/migrations.rs`, `src/store/routings.rs` -- migration 0003 and the routing functions of the architecture's seam contracts, with the journal and the state check
- [x] `src/routing/` -- destination file operations behind a trait that tests can make fail, the executor, the probe, the recovery at the start, the health
- [x] `src/routing/tests.rs` -- every S3 fault test of AD-33 under its name, and the matrix; no sleep longer than a short injected deadline
- [x] `src/main.rs` -- recovery, then the hold after a restore, then the web server and the tasks
- [x] `src/web/`, `templates/`, `assets/`, `locales/{en,fr}/` -- the route form, the confirmations, the result, the condition panels, the removal of a copy, `/routings/{id}`, `/history`, the overview, `/health`; every form also works without JavaScript
- [x] `docs/destination-contract.md` (new), `docs/configuration.md`, `docs/journal.md`, `README.md` -- what Pointsman guarantees, what the installer checks, "routed" means delivered and verified, deletions do not reach the NAS recycle bin; documents are routed from now on
- [x] `contract.yaml`, `arch-epic-first-switch.md` (AD-27, AD-29), `arch-spine-pointsman.md` (AD-35), `EXPERIENCE.md` -- the administrator's decision, with its date, and the texts above

**Acceptance Criteria:**
- Every row of the story's Verification table whose check is an automated test, a fault test, a browser or SQLite holds. The rows on the NAS are the administrator's.
- E02-REQ-67, 114: a routing adds one triage time, with no actor and no document.
- E02-REQ-19: WHILE the active revision is invalid, no routing starts.
- E02-REQ-87: no text says that a receiving application accepted a document.

## Implementation Notes

Choices that the plan left open:

- **New journal kind `routing.settled`** {destination_id, final_name, state}: the plan asks that every change of a step commits with an event, and no listed kind told what a later probe found. It is in `docs/journal.md` and `contract.yaml`.
- **The `.part` file is renamed, then deleted.** To decide that a publish did not happen, the probe renames it to `.pointsman-<step>.void.part`; a stop before the commit then still finds the proof. A copy to delete is first recorded (step state `removing`), renamed to `.pointsman-<step>.removed.part`, checked there, and put back when it changed.
- **`copy.left` is written when the routing is done**, so that a refused or failed routing decides nothing. A removal that fails ends the routing `failed` with `io_error`, with `failed_step` null.
- **A destination check past its deadline** ends the routing `failed` with `timeout`: the contract has no refusal code for it.
- **A choice that waits its turn** protects its entry and destinations in memory. `pointsman config import -` runs in another process and cannot see it; such a choice is then refused, because its entry is gone.
- **`last_routing`, a hidden field of the form**, recognises a second tap that comes after the first one ended. Without it, that tap would start a second routing.
- **POST answers 303** to the page that tells the outcome (`?routing=<id>`), with and without JavaScript. A reload never repeats a choice.
- **`/health` stays `ok` before the first configuration**, although intake has nothing to take: the release smoke test reads it there.
- **`server-unreachable`** no longer says that nothing was routed: the page cannot know.
- **htmx 4** has `hx-disable` instead of `hx-disabled-elt`.

## Plan Change Log

## Review Triage Log

| # | Finding | Verdict | Evidence | Route |
| --- | --- | --- | --- | --- |
| 1 | A stop while a failed publish is cleaned up makes a copy that never arrived count as delivered | high | `fail` deletes the temporary file of a `publishing` step before `end_routing` commits the failure; `settle_publish` then finds neither file and answers `gone` (INV-1, INV-2) | patch |
| 2 | A second removal demand after one that was cut short records `gone` and leaves a file behind | high | `Tools::remove_copy` looks at the final name without settling the `removing` step; the destination is never served again (found twice, independently) | patch |
| 3 | The temporary file of a removal is in the destination although a staging folder is set | medium | `withdrawn` joins the destination folder; a consumer that does not ignore dot files sees it (E02-REQ-74) | patch |
| 4 | The alarm time leaves out skipped copies and removals | low | `route` filters skipped steps, `check` and `look_at` give them a full deadline (AD-41) | patch |
| 5 | Health says `idle` while earlier steps are settled on a hung share | low | `state.running` is set in `route`, after `settle` | patch |
| 6 | Health says `idle` while a recovery that fails blocks every routing | low | `tick` returns before it takes a choice | patch |
| 7 | A document being routed counts as partly delivered | medium | `COLUMNS` and `waiting` use every state of the queue; seen in each routing to several destinations | patch |
| 8 | `routing.failed` differs from its description for `source_unreadable` and for a failed check | low | `failed_data` always writes the destination and the step (found while reading the code) | patch |
| 9 | Changes of steps commit without a journal event | low | The events of the contract tell the outcome of every copy at the end of the routing. Only an `uncertain` step after a stop is not named: `routing.incomplete` gets it | patch |
| 10 | `/health` does not count abandoned operations | low | Written in AD-27, absent from the code and from the body in `contract.yaml` | patch |
| 11 | The success of a routing is not shown when the next document is being routed already | low | `told` prefers the routing of the document shown; found by a CI run that failed on `a_routing_that_takes_long_shows_that_it_runs` (E02-REQ-38) | patch |

## Verification

**Commands:**
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` -- expected: no finding, all pass
- `docker build -t pointsman:local .`, `scripts/smoke-test.sh pointsman:local 0.4.0`, `scripts/scan-image.sh pointsman:local` -- expected: all pass

**Manual checks:**
- In a container with two destinations on a bind mount: one routing; one with a folder removed; one whose second publish fails, finished afterwards; a stop in the middle of a routing.
- In a browser, French and English, with and without JavaScript: the same cases, no CSP error.
