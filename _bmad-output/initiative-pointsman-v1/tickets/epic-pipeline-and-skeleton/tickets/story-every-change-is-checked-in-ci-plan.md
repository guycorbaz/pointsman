---
title: 'Every change is checked in CI'
type: feature
ticket: '1'
created: '2026-12-12'
status: built
baseline_revision: '91ceb1b9a62c8d2302380c1bcf68728951bec146'
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-13, E01-REQ-16, E01-REQ-17, E01-REQ-18, E01-REQ-19, E01-REQ-20, INV-11, INV-12, INV-13

**Problem:** The repository holds no code and no CI, so nothing stops a broken change or a leaked secret from reaching `main`.

**Approach:** Create the Cargo project with a minimal bilingual web page, `/health` and a container image, and a GitHub Actions workflow that checks every push and pull request. The administrator then makes those checks required on `main`.

## Boundaries & Constraints

**Always:**
- INV-11 (configuration only): no household name, path or destination in code.
- INV-12 (no secrets shipped): no real secret anywhere, test data included.
- INV-13 (data stays inside): every asset is embedded; no outbound connection.
- Stack versions and the module layout follow the architecture spine; Rust 1.100.1, edition 2024, `Cargo.lock` committed.
- The UI language follows the settled rule of `contract.yaml` `web.language`: `Accept-Language`, English otherwise.

**Never:**
- No push to Docker Hub, release workflow, version tag, image scan or Compose file (story 1.2).
- No routing, queue, configuration, database or language setting (E02, E06); no empty modules for them, and no htmx until a page swaps a fragment.
- No user documentation (E07).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-05 | Page | `GET /` | 200 HTML with "Pointsman" and the `Cargo.toml` version | — |
| E01-REQ-20 | French browser | `Accept-Language: fr-CH, en;q=0.5` | French strings, `<html lang="fr">`, `Vary: Accept-Language` | — |
| E01-REQ-20 | Other, absent, malformed or `fr;q=0` | `Accept-Language: de` | English page | Never an error |
| E01-REQ-20 | Key in one language only | Remove a key from `locales/fr` | Test fails and names the key | CI red |
| E01-REQ-13 | Any response, 404 included | Any URL | `Content-Security-Policy: default-src 'self'` | — |
| E01-REQ-16 | Health | `GET /health` | 200 JSON `{"status":"ok","version":"<Cargo.toml>"}` | — |
| E01-REQ-17 | Port | `POINTSMAN_PORT` unset / `9000` | Listens on 8080 / 9000 | — |
| E01-REQ-17 | Bad port | `0`, `abc`, empty, `70000` | Does not start | Message names the variable; non-zero exit |
| E01-REQ-18 | Healthcheck | `pointsman healthcheck` | Exit 0 on a 200 from local `/health` | Non-zero on refusal, other status or timeout |
| E01-REQ-03 | Secret committed | Fake token in a commit | Secret scan fails, value redacted in the log | CI red |

</frozen-after-approval>

## Code Map

Greenfield; everything below is new unless marked. Work in the worktree `pointsman-ci`, branch `feat/ci-skeleton`.

- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` -- crate `pointsman` 0.1.0, `MIT OR Apache-2.0`, `publish = false`; toolchain with `rustfmt` and `clippy`
- `src/main.rs` -- port parsing, serve or `healthcheck`, SIGTERM
- `src/web/`, `src/i18n/` -- router and handlers; Fluent lookup and language choice
- `templates/`, `assets/`, `locales/{en,fr}/` -- askama page, CSS, Fluent files
- `Dockerfile`, `.dockerignore` -- image
- `.github/workflows/ci.yml` -- checks
- `AGENTS.md`, `CLAUDE.md` (copied in, untracked) -- AGENTS.md block markers: text inside is replaced on refresh
- `README.md` (existing) -- only the "Status" line becomes outdated
- Pattern: `../kesh/.github/workflows/ci.yml` (pinned binary checked by SHA-256), `../kesh/Dockerfile` (build stage copies `rust-toolchain.toml`)

## Tasks & Acceptance

**Execution:**
- [x] `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/main.rs`, `src/web/` -- serve `/health` with the port rule, healthcheck and SIGTERM stop -- thinnest end-to-end path
- [x] `Dockerfile`, `.dockerignore` -- build on `rust:1.100.1-trixie`, run on `debian:trixie-slim` with `ca-certificates` as numeric non-root user, `HEALTHCHECK` in exec form -- AD-17
- [x] `src/i18n/`, `locales/`, `templates/`, `assets/`, `src/web/` -- page, language choice, embedded CSS, CSP on every response -- AD-2, AD-3, AD-4
- [x] `src/` tests -- every matrix row except the secret scan, plus Fluent key parity (messages and attributes) -- E01-REQ-20
- [x] `.github/workflows/ci.yml` -- jobs `Format`, `Lint`, `Build`, `Tests`, `Secret scan`, `Image` -- E01-REQ-01, 03, 04
- [x] `AGENTS.md`, `CLAUDE.md`, `README.md` -- commit both agent files; record the build, test and lint commands in "Running and verifying", moved below the managed block; correct the two "no code yet" statements

**Acceptance Criteria:**
- E01-REQ-01: WHEN a branch is pushed or a pull request is opened, CI shall run `Format`, `Lint` (warnings as errors), `Build` and `Tests`.
- E01-REQ-02: IF a CI check fails, THEN GitHub shall refuse to merge into `main` (person step, after the first run).
- E01-REQ-04: WHEN CI runs on a pull request, CI shall build the image; the workflow shall hold no registry login and no push.
- E01-REQ-19: The container shall run with a non-zero user id.
- Commands recorded: AGENTS.md shall list the build, test and lint commands.

## Implementation Notes

- `tests/cli.rs` runs the built binary (bad port, serving, healthcheck, SIGTERM): a test in `src/` cannot start it.
- tokio is locked at 1.54.1, the spine's version, although 1.54.2 exists.
- No log output yet: `tracing` needs a subscriber crate that the spine's Stack does not list.
- A stop waits at most 3 s for open connections.
- Not done: removing a French key to see the parity test fail; left to the throwaway branch of the manual checks.
- 2026-12-12: the six checks passed on pull request 5. They are now required by the ruleset "Protect main" (GitHub Actions only, branch up to date).
- 2026-12-12: throwaway pull request 6 (closed, branch deleted): a lint warning, a missing French key and an invented token turned `Lint`, `Tests` and `Secret scan` red. The parity test named `home-tagline`, the token was redacted in the log, and GitHub reported the merge as blocked. This settles the "Not done" note above.

## Plan Change Log

## Review Triage Log

- Pass 1 (2026-12-12, quick lens): no finding. high 0, medium 0, low 0, false 0, maybe-false 0. The reviewer recalled two checks that need GitHub: the required checks of the ruleset (E01-REQ-02) and the red-path throwaway branch.

## Design Notes

- **Six separate jobs**, so the pull request names the failing check. The job names become the ruleset's required checks: renaming one later blocks merging.
- **`Image` also runs on pushes.** A job skipped on push would report success under the same required name.
- **Secret scan scope:** gitleaks 8.30.1 (SHA-256 `551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb` for `linux_x64`) on the commits reachable from `HEAD`, then on the files of `HEAD`. Its default scans every fetched branch, so one throwaway branch would turn every pull request red. Needs `fetch-depth: 0`.
- **Workflow rights:** `contents: read`, no secret used, `actions/checkout` pinned to `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1), `persist-credentials: false`.
- **Healthcheck** uses a standard-library TCP request with a timeout: no HTTP client dependency.
- **SIGTERM** is handled because the binary is PID 1; otherwise `docker stop` waits 10 s.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: no output
- `cargo clippy --locked --all-targets -- -D warnings` -- expected: success
- `cargo build --locked` and `cargo test --locked` -- expected: success; the test run fails after removing one key from `locales/fr`
- `docker build -t pointsman:local .`, then run it with and without `POINTSMAN_PORT=9000` -- expected: page and `/health` answer on 9000 and 8080; `docker inspect` says `healthy`; `id -u` is non-zero; `curl -I /` shows the CSP

**Manual checks (if no CLI):**
- Pull request: the six checks are green. A throwaway branch with a lint warning, a fake token and a missing French key turns `Lint`, `Secret scan` and `Tests` red.
- Person step: add the six checks to the ruleset "Protect main" as required, branches up to date; a red pull request cannot be merged.
- Browser network panel: every request goes to the container.
