---
title: "Independent review — records management and SME obligations"
date: "2026-12-11"
reviewer: "independent subagent, records-management specialist"
scope: PRD v1.6.0, initiative, architecture spine, E02 prd-epic and arch-epic, E03, E06, E07 epic files
status: final
---

# Independent review — records management and SME obligations

Read-only review requested by the product owner. Legal references are the reviewer's recollection with a stated confidence; a qualified Swiss fiduciary or lawyer must verify them before they enter any user-facing document. Decisions taken on these findings are recorded in the initiative Notes (2026-12-11).

## Blocking

- **RM-B1 — Backup and restore of `/data` are not designed, yet from E02 it holds the only copy of every waiting document.** Spine AD-7..9, AD-17, operational envelope; E07; PRD risks. File-level backups of SQLite in WAL can be inconsistent with `documents/`; no restore procedure; restoring last night's `/data` brings back as `queued` documents routed since, unknown to the restored fingerprint index. Scenario: restore after a volume failure; six invoices routed that morning reappear; Kesh imports them twice. Direction: a consistent snapshot by `jobs` (`VACUUM INTO` plus referenced files) into one backed-up folder; a written restore procedure; after restore, every non-routed document starts `held` ("verify before routing"); backups from day one of the E02 trials.

## Important

- **RM-I1 — The PRD never says Pointsman is not the archive (OQ-6).** Legal retention belongs to the archive: CO art. 958f, 10 years (high confidence on 10 years); MWSTG art. 70, 10 years, ~26 for immovable property (moderate); GeBüV arts. 2–10 integrity and readability (moderate). Direction: settle OQ-6 as "defaults unchanged; legal retention is the archive's job"; a "Never: Pointsman is not an archive" line; a manual chapter "Pointsman in your records chain"; optional destination flag `archive = true` with a configurator warning when a route has no archive destination.
- **RM-I2 — Verified delivery is not ingestion; 30 days is shorter than the reconciliation cycle.** INV-2, AD-11/27, AD-13, OKR-2. Paperless may reject (duplicate checksum, corrupt) — from memory, check in J2; Kesh moves unsupported files to `failed/`. Direction: default retention ≥ one reconciliation cycle (90 days); "routed" means "delivered" in UI and docs; optional digest count of originals expiring this week.
- **RM-I3 — Re-routing after undo, failure or incomplete can duplicate downstream.** AD-12/29, AD-18, E03, UJ-3. Direction: on re-route show which destinations already consumed this fingerprint (from the journal) and offer to skip them; undo keeps the fingerprint in the index; a "downstream correction needed" incident closed by a named person.
- **RM-I4 — Trash destroys a business record with one tap.** UJ-7, E03, E02-OQ-19. Options: longer retention for trashed documents; trash restricted to the administrator or confirmed; trash as a copy to a "discarded" destination.
- **RM-I5 — Every triager sees every document (OQ-7).** nLPD art. 8 and art. 6 (moderate-to-high). Direction: decide before E06 — one instance per confidentiality stream, or per-queue visibility tied to the Actor check.
- **RM-I6 — Per-person triage times amount to monitoring employee behaviour.** E02-REQ-67; AD-31/32. ArGV 3 art. 26 (moderate-to-high). Direction: compute the median without the actor, or make the measure optional for business installs; keep the actor on routings (accountability).
- **RM-I7 — The journal is operational, not yet an SME audit trail.** AD-13 (365-day default is an assumption), AD-31, OQ-9, E06. Direction: journal export (CSV or JSON with fingerprint, actor, entry, destinations, final names), optionally a scheduled export into the archive itself; E06 security events (user created, role changed, password reset, logins, opening or downloading a retained original); journal default at least as long as the retention of originals.
- **RM-I8 — Personal data outlives the retentions where nobody purges.** Logs may carry file names; Docker logs unrotated; snapshots and NAS backups keep originals; an off-site backup sends data out (nLPD art. 16 if abroad, moderate); no early erasure of one document (nLPD art. 6 para 4, GDPR art. 17). Direction: log ids, never names or paths; log rotation in `compose.yaml`; install guide states the backup destination and encryption are the installer's duty; an administrator-only, journaled "purge this document now" with a reason.

## Minor

- **RM-M1** — Intake deletes the source without reading the store copy back (AD-7, AD-26). Re-read and compare before deleting.
- **RM-M2** — No lower bounds on retentions (AD-5, AD-13). Validation floors (e.g. ≥ 7 days) and journal ≥ originals.
- **RM-M3** — "Trials" before E06 move real data; say so plainly.
- **RM-M4** — Heavier than the load needs: 60 s lease renewal plus attempt UUIDs, the 5 s revision watcher, the SIGKILL test behind a feature, a schema-conversion chain before a second schema exists. Keep staging, hard-link publish and fault tests.

## Addendum — what Pointsman assumes about an arbitrary consumer

Unstated model: a file still present has not been consumed, so Pointsman may delete it (AD-11/27 rollback, AD-18 undo, INV-1). Many consumers keep files in place (DMS indexing a folder, shared archive, project folders), where presence means already recorded.

- **RM-D1 (blocking)** — Undo and rollback can destroy the record of reference in an in-place archive (GeBüV art. 3, moderate). Direction: per-destination `consumer = "takes" | "keeps"` or `may_delete`; on `keeps`, never delete — report and open a "downstream correction needed" incident; publish to `keeps` destinations last; safe default: no deletion unless the administrator declares the destination deletable.
- **RM-D2 (important)** — Nobody says who holds the record of reference once a copy is consumed. Direction: PRD and manual rule — once a destination consumed a copy, that consumer's copy and trail are the record of reference; the retained original exists only to correct a routing; the journal is supporting evidence; undo always reports that each consumer's own records must be corrected by its owner, journaled with the confirming person.
- **RM-D3 (important)** — Destinations that keep files become a second uncontrolled archive (nLPD art. 6, moderate). Direction: per-destination free-text `retention_owner` shown in the configurator; manual chapter: every `keeps` destination needs an owner and a retention rule; optional warning when a route sends to two `keeps` destinations.
- **RM-D4 (important)** — The destination contract is implicit; no consumer acknowledges receipt. Direction: a short destination contract in `docs/` and the manual (atomic publish under the final name; never overwrite, ` (n)` for a different file; temporary files only `.pointsman-*` or staging; never touch a published file except under RM-D1; a changed hash is never deleted; delivery to the folder, not acceptance); the consumer must ignore dot files or the installer sets a staging folder; test each new consumer once with a dry run (E05); explicit per-destination settings: staging, collision policy, consumer kind.
- **RM-D5 (minor)** — "Writable" is not "fit to receive" (WORM share, paused consumer). Present the marker file in the manual as the consumer's readiness signal.

## Sound, should not change

Pointsman decides nothing; all-or-nothing routing with verify and no-overwrite publish; report-never-resume; source deleted only after commit with crash dedupe; three records with three retentions; the actor on every mutation and configuration revisions tied to routings (good procedure documentation, GeBüV art. 4, moderate); INV-13/14 by construction; marker file and `create_host_path: false`; one container, SQLite, polling with a quiet period; generic destinations (INV-11); staging per destination; a changed hash is never deleted; consumed copies reported.
