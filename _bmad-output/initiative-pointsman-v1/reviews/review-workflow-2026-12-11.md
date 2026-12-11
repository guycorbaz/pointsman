---
title: "Independent review — document workflow and routing"
date: "2026-12-11"
reviewer: "independent subagent, workflow and routing specialist"
scope: PRD v1.6.0, initiative, architecture spine, E02 drafts (prd-epic, arch-epic, contract.yaml, EXPERIENCE.md)
status: final
---

# Independent review — document workflow and routing

Read-only review requested by the product owner. Findings are the reviewer's; decisions taken on them are recorded in the initiative Notes (2026-12-11).

## Blocking

- **WF-B1 — A partly delivered routing has no state.** PRD state diagram, INV-1; spine AD-10..12; E02 AD-27, AD-29. A failed or incomplete routing returns the document to plain `queued` although some destinations already hold a copy; with a consuming destination INV-1 cannot hold. Scenario: Paperless consumes its copy, the Kesh copy fails; the next person re-routes and Paperless gets a second copy, or picks another entry and a stray copy stays untracked. Direction: a `partially_delivered` flag or sub-state with the delivered copies; re-routing with the same entry delivers only the missing copies (compensation pattern); an incident ("copy left in X") open until a person resolves it; publish to consuming destinations last; restate INV-1 honestly.
- **WF-B2 — Crash between publish and commit.** E02 AD-27, AD-29, AD-33. `final_name` is chosen at run time and recorded only when `finish_step` commits, after the hard link. A kill in between leaves the step `planned`; recovery reports "no finished copies"; re-routing makes Kesh import twice. Direction: record the chosen final name before linking (write-ahead); at recovery probe it and compare the fingerprint; add fault test `crash_between_publish_and_commit`.

## Important

- **WF-I1 — Hard-link publish may not wake an inotify consumer.** E02 AD-27. Consumers react to close-after-write and rename-into; a hard link produces neither. Paperless-ngx's inotify consumer may listen for exactly those (from memory, unverified). Direction: prefer `renameat2(RENAME_NOREPLACE)`, keep hard link as fallback; add to the NAS trial with Paperless in inotify mode.
- **WF-I2 — Rollback and undo can delete a file Pointsman did not create.** E02 AD-27; spine AD-18. A step marked `already_present` counts as done, and a pre-existing file matches the fingerprint. Direction: exclude `already_present` steps from rollback and undo; report "was already there".
- **WF-I3 — Undo cannot tell consumed from unreachable.** Spine AD-18; E03. Direction: run the INV-5 destination check before undo; refuse or defer when unreachable; each copy undo could not remove opens an incident until a person resolves it.
- **WF-I4 — One serial executor, no timeout.** Spine AD-11; E02 AD-27, AD-30. A hung mount freezes all routing; `/health` stays green. Direction: per-step deadline (blocking thread with timeout) → `failed`; executor liveness and age of the oldest running routing in `/health` and the overview; incident "routing for longer than N minutes".
- **WF-I5 — A quiet period does not prove completeness.** Spine AD-7; E02 AD-26. Sheet-feeder pauses and slow Drive uploads exceed 60 s. Direction: mechanical completeness check per type (PDF ends with `%%EOF`, JPEG with end-of-image); incomplete files held as "possibly incomplete"; document a longer quiet period for Drive-fed inputs.
- **WF-I6 — Files never taken are invisible; so is the age of waiting work.** E02 AD-26; spine AD-16. Direction: input status counts "present but not taken" by reason; overview shows the age of the oldest document per queue; the E06 digest carries counts and oldest age (content-free).
- **WF-I7 — Files that Synology Drive brings back.** Spine AD-7, risk R1; E02 AD-26. Recognition only matches rows whose source is not yet deleted. Direction: extend it to rows whose source was deleted, matching path, size, mtime and fingerprint within a time window; delete again and journal.
- **WF-I8 — Archive campaigns: one FIFO queue, no limit on `/data`.** Spine AD-9. Direction: refuse intake below a free-space threshold (input status + incident); document "a campaign gets its own input and queue"; possibly cap files taken per scan.

## Minor

- **WF-M1 — Held state gaps.** No direct "discard as duplicate" exit; no link to the routing it duplicates; after undo the index still holds the fingerprint. Direction: discard exit, show the earlier routing, decide whether undo removes or marks the index entry.
- **WF-M2 — Undo to a queue that no longer exists.** Spine AD-18, AD-5. Direction: fall back to the input's queue or refuse with a message.
- **WF-M3 — Read-back from the page cache.** E02 AD-27. Direction: `posix_fadvise(DONTNEED)` before read-back, or state the limit.
- **WF-M4 — Opening a document someone else holds.** E02 AD-32. Direction: read-only, with "held by X until hh:mm".

## Decisions proposed to the owner

- **WF-D1** — Are E02..E05 really trials? Either test destinations or a minimal duplicate hold in E02.
- **WF-D2** — INV-1: "all or nothing" or "all, or reported and tracked".
- **WF-D3** — v2 agent boundary now: a proposal is its own noun; an agent never holds a claim nor executes; accepting records the person as actor with `proposed_by`; person-only actions: confirm a held document (OQ-5), undo, resolve an incident, change the configuration.
- **WF-D4** — E02 scope: build S2/S3 against a TOML-imported configuration first (S4 before S1); trim: revision per object save, the 5 s watcher.

## Addendum — assumptions about an arbitrary consumer

Unstated assumptions: a file gone was consumed and one present was not; "routed" means accepted; the consumer ignores `.pointsman-*.part`; it notices a hard-linked file; it tolerates any name and ` (2)` suffixes; it accepts any type; it can read, move and delete Pointsman's files; a marker inside the folder is safe; the consumer is running.

- **WF-C1 (important)** — Undo and rollback infer consumption from presence; wrong for consumers that keep files (ERP, sync client, backup job, a person who opened it) and for unmounted shares. Direction: per-destination consumer behaviour `deletes` / `keeps` / `unknown` (default `unknown`, generic words, INV-11); for `keeps`/`unknown`, undo and rollback say "may already have been taken" and deletion needs a person's confirmation.
- **WF-C2 (important)** — "Done" means delivered, not accepted; nothing watches after delivery. Direction: for `deletes` destinations an optional `expect_taken_within` (minutes) opening a content-free incident; optional `accept` list of extensions checked before the first copy; state in the PRD that routed = delivered and verified.
- **WF-C3 (important)** — Copies may be written so the consumer cannot remove them (owner, group, mode follow the container). Direction: per-destination file mode and group (umask at least); install guide states the permission requirement; the pre-copy check is Pointsman-side only, stated in the contract.
- **WF-C4 (important)** — Temporary files reach consumers that watch subfolders (staging inside the destination). Direction: warn when staging lies inside its destination; recommend a sibling folder; `watches_subfolders` turns the warning into an error.
- **WF-C5 (minor)** — Names and the ` (2)` suffix. Direction: per-destination collision policy `suffix` (default) or `refuse` → `failed` with `name_taken`; document name pass-through.
- **WF-C6 (minor)** — A marker inside a consumed folder may be ingested or deleted. Direction: allow the marker in the destination's parent; recommend it for consumed folders.
- **WF-C7 (minor)** — Never probe a consumer with a test file; observe real copies only; keep E05's dry run write-free.
- **WF-D5** — Make the consumer explicit: a written destination contract (final name appears in one step, complete and verified; never overwrite; may add ` (2)`; temporary files only `.pointsman-*.part` in staging or destination; deletes only its own unchanged copies, only on rollback or undo; routed = delivered and verified; pre-copy check is Pointsman-side only) plus what the installer must check; and generic per-destination consumer settings with safe defaults. WF-B1's "consuming last" ordering uses that setting.

## Sound, should not change

Write-ahead routing, report-never-resume on restart, `attempt_id` idempotency, one running routing per document; temporary name → verify → no-replace publish with same-device staging; SQLite as single record with state change and journal event in one transaction; claims as a lease; intake copy → commit → delete with crash recovery; polling for bind mounts; alerts via an outbox of kinds and counts (INV-14 by types); three records with three purges; configuration revisions tied to routings; fault tests in CI from E02; no broker, one process.
