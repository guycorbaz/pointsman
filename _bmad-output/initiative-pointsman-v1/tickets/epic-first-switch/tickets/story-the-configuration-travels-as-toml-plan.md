---
title: 'The configuration travels as TOML'
type: feature
ticket: '4'
created: '2026-12-12'
status: built
baseline_revision: 'e92e6ee0f3531a12b8a875d0250b167cd5f347f1'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/tickets/story-the-configuration-travels-as-toml.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/migration-0001.sql
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/pointsman.example.toml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/configurator.html
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19, E02-REQ-20, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-73, E02-REQ-82, E02-REQ-119, E02-REQ-124, E02-REQ-133, INV-11, INV-12

**Problem:** Pointsman has no configuration, and every later E02 story needs one that is validated, stored and reloadable.

**Approach:** Build the configuration core (types, one validator, canonical TOML, revision store, journal, implicit actor) and a `/config` page that imports a TOML file in two steps and exports the active revision, plus a repair command `pointsman config import -`.

## Boundaries & Constraints

**Always:**
- INV-11 (configuration only), INV-12 (no secrets shipped): the example holds placeholders; no real path or name in code, tests or docs.
- Keys, defaults, ranges, finding codes, English messages, routes and journal kinds are those of `contract.yaml`; French texts come from `EXPERIENCE.md`, the missing ones are written here.
- One validator for web and command line; it reports every error and never reads the file system.
- The revision and its journal event commit in one transaction. A stored revision never changes.
- A request that changes state and comes from another site is refused (architecture AD-30): this story brings the first such request.
- Logs hold ids and error kinds, never a path, a label or the submitted text.

**Never:**
- No object or settings forms, no first-run checklist (story 2.1); no intake or queue (2.2); no routing (2.3). No check that a removed object holds documents (2.2, 2.3, 2.1). `/health` stays as it is (2.3).
- No htmx and no JavaScript: the import works with plain forms.
- No change to the release workflow. **One exception:** `scripts/smoke-test.sh` follows redirects, because `/` now leads to `/config` on an empty database and the release test would fail.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| Empty database | First start | `GET /` and any unknown page | 303 to `/config`, which offers the import; `/health` and `/assets/*` unaffected | — |
| E02-REQ-14 | Import | Valid file, then confirm | Summary with counts; then "Active revision is now 1"; `revision.activated` with `person:local` | Nothing stored before the confirmation |
| E02-REQ-13, 15, 73 | Round trip | Unchanged export | "No change"; no revision | — |
| E02-REQ-05 to 12, 61, 62, 119, 133 | Broken rule | One file per rule; then one with several | Every error with code, line, key path and quoted line | Nothing stored; active revision kept |
| E02-REQ-16 | Bad file | Syntax error, not UTF-8, unknown key, `schema` absent or 99 | Refused, located | As above |
| Size limit | Upload | Exactly 1 MiB / one byte more / 20 MiB | Checked / refused unread / refused unread, with the message page | `import-too-large` |
| E02-REQ-20, 82, 124 | Warnings | Missing path, staging inside destination or on another mount, deletion on a non-taking consumer | Listed before the confirmation, which stays possible | — |
| E02-REQ-60 | Stale | Confirm after another revision became active | Refused, both numbers shown | `revision.stale` |
| E02-REQ-18 | Command line | `pointsman config import -`, server running | Valid: stored with `system:cli`, seen by the next page. Invalid: every error with its line | Non-zero exit |
| E02-REQ-19 | Invalid active revision | Text broken in the database | Server starts; every page shows the notice, `/config` the errors | A valid import repairs it |
| Cross-site | Foreign form | `Sec-Fetch-Site: cross-site`, or `Origin` host other than `Host` | 403 | Nothing changed |
| Data folder | Start | `POINTSMAN_DATA` missing or not writable; database from a newer version | Does not start; folder never created | Message names the variable or the version |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-s4`, branch `feat/toml-configuration`.

- `src/main.rs` -- `run()` dispatches arguments and parses `POINTSMAN_PORT`; add `POINTSMAN_DATA` (default `/data`) and `config import -` the same way
- `src/web/mod.rs` -- `router()`, CSP layer added last so it covers 404; split handlers into files as it grows. `GET /` stays the E01 home page once a revision exists (2.2 replaces it)
- `src/i18n/mod.rs` -- `Language`, `negotiate` (already the rule of E02-REQ-120), `text_with` takes one argument: extend to several. The parity test covers every `.ftl` file
- `templates/home.html`, `assets/app.css` -- become the shared layout with the nav bar (name, version, Configuration) and the DESIGN.md tokens. `scripts/smoke-test.sh` reads `Version <x><` on the page: keep that text
- New: `src/config/`, `src/store/`, `src/auth/`, `migrations/0001_config_and_journal.sql` (section 0001 of `migration-0001.sql`, verbatim), `examples/pointsman.toml`, `docs/configuration.md`, `docs/journal.md`
- `Dockerfile` -- no `/data` today; `.dockerignore` is an allow-list: add `migrations`
- `tests/cli.rs` -- starts the binary: give it a temporary `POINTSMAN_DATA`
- `compose.yaml` -- already mounts `/data`; no change
- `contract.yaml` `web.health.body` -- lacks the `version` that E01-REQ-16 and the release test need

## Tasks & Acceptance

**Execution:**
- [x] Tracer bullet: `src/config/`, `src/store/`, `migrations/`, `src/auth/`, `src/web/`, `src/main.rs`, `Dockerfile` -- import a minimal file through the page, store revision 1 with its journal event, show it after a restart
- [x] `src/config/` -- all types, the full validator with lines, canonical writer, separate path check through `/proc/self/mountinfo` -- AD-21, 22, 24
- [x] `src/store/` -- migration runner, connection settings, increasing ids, `activate_revision` with stale and unchanged results, live snapshot reloaded on use -- AD-23, 25, 28
- [x] `src/web/`, `templates/`, `assets/`, `locales/` -- layout, `/config`, check, confirm, export, empty-database redirect, invalid-configuration notice, cross-site refusal, `nosniff` and the AD-30 CSP on every response
- [x] `src/main.rs` -- `config import -`
- [x] `examples/`, `docs/`, `contract.yaml` (add `version` to the health body), `AGENTS.md` (`POINTSMAN_DATA` for `cargo run`), `.gitignore`, `scripts/smoke-test.sh`
- [x] Tests -- every matrix row; one case per error and warning code of the contract except `state.in_use`; a check that every such code has its message in both languages; the example imports without error; migration on an empty and on an up-to-date database

**Acceptance Criteria:**
- E02-REQ-13: WHEN the administrator exports, Pointsman shall send `pointsman-config-rev-<number>-<yyyy-mm-dd>.toml`, whose bytes equal the stored canonical text.
- E02-REQ-06: IF any error exists, THEN no revision and no journal event shall be added.
- Accessibility: every field shall have a label, and the error summary shall take the focus without a script.

## Implementation Notes

- A missing staging folder also gives `path.missing_now`; two inputs on one path give `path.duplicate` and `path.input_overlap`.
- The stale check comes before the unchanged check: a double click on "Replace" reports a stale import although the first click worked.
- A file over the limit is received and dropped, up to 256 MiB: a browser shows no answer before its upload ends.
- `jiff` bundles its time zones, so `TZ` does not depend on the image.
- A test compares codes and English messages with `contract.yaml`; moving that file breaks it.
- Not tested: Safari on iPad, Firefox.

## Plan Change Log

## Review Triage Log

Pass 1 (2026-12-12, quick lens): high 0, medium 2, low 6, false 0, maybe-false 0.

- medium, patch -- past 1,000 errors the title gave a wrong total (`validate.rs`, `config.ftl`). The cap stays, against the letter of E02-REQ-07: one small file can hold hundreds of millions of overlapping pairs. The title now says "1,000 errors or more" and that the first 1,000 are listed.
- medium, patch -- pair comparisons went on after the cap. They stop there now: 27,000 inputs on one path are refused in 0.25 s (debug build).
- low, deferred -- the export of a configuration with thousands of objects can exceed 1 MiB and be refused at import, against E02-REQ-15. Documented; a fix needs a decision on the limit in `contract.yaml`.
- low, patch -- the page that refuses a cross-site request lacked the invalid-configuration notice and the link to `/config`. Added. The internal-error page still lacks them: reading the revision may be what failed.
- low, deferred to story 2.2 -- the live revision does not carry its id (AD-28). Nothing reads it yet.
- low, patch -- `TZ` was documented but `compose.yaml` did not pass it. Added there and in `.env.example`.
- low, patch -- a damaged database was reported as an unusable folder (`main.rs`). Only a missing or read-only place is, now.
- low, deferred -- the status sentence of `AGENTS.md` is out of date. It lies in the block that `bmad-project-context` manages.

## Design Notes

- **`web` calls `store` for configuration only.** The spine's module table forbids it, but AD-23 has the handler call `store::activate_revision`. The later and more precise rule wins; a pass-through module would add nothing. `store` takes the actor types of `auth`.
- **Image and `/data`:** the folder is created in the image for user 10001, so the release smoke test starts without a mount. On the NAS the mounted folder must be writable by the configured user.
- **Confirmation form:** browsers send a hidden field with CRLF line ends and percent-encoding, so the confirmed text is parsed and written canonically again, and the request limit must accept any text the check accepted.
- **Upload limit:** axum stops bodies at 2 MB by default; the import route needs its own handling, or a large file gets a bare 413 instead of the message.
- **Export date** is the day of the download, in the container's `TZ`.
- **Logs:** `tracing` needs `tracing-subscriber` (0.3.23), which the spine's Stack omits. Added here: from this story on, a database error in a handler must be traceable.
- **Parser detail** in `toml.syntax` stays in English on the French page.

## Verification

**Commands:**
- The format, lint, build, test and image commands of `AGENTS.md` -- expected: success
- `scripts/smoke-test.sh pointsman:local 0.1.0` with no mount -- expected: success; `scripts/scan-image.sh pointsman:local` -- expected: success
- In the container with a mounted folder: `docker exec -i <name> pointsman config import - < examples/pointsman.toml` -- expected: revision 1, shown by the running server; an invalid file exits non-zero
- The container with `TZ=Europe/Zurich` -- expected: the page shows local time

**Manual checks (if no CLI):**
- Browser: the story's "Verify" line, in French and in English; two tabs for the stale import; no CSP error in the console.
