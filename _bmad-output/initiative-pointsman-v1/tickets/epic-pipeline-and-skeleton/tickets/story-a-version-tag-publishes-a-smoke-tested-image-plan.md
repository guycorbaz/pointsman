---
title: 'A version tag publishes a smoke-tested image'
type: feature
ticket: '2'
created: '2026-12-12'
status: built
baseline_revision: 'e10bbbdff09642f859940b0d9584d7945f686f19'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-06, E01-REQ-07, E01-REQ-08, E01-REQ-09, E01-REQ-10, E01-REQ-11, E01-REQ-12, E01-REQ-14, E01-REQ-15, E01-REQ-21, INV-12

**Problem:** The image exists only on the developer's machine. Publishing it by hand would allow an untested or leaking image on public Docker Hub.

**Approach:** Pushing a `v0.x` tag builds the image, scans it for secrets, smoke-tests it, then pushes that same image to Docker Hub and records a GitHub pre-release. A Docker Compose file runs the published image on the NAS.

## Boundaries & Constraints

**Always:**
- INV-12 (no secrets shipped): credentials come only from the repository secrets `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN`; the Compose file holds placeholders, no real path, user id or address.
- The image pushed is the one scanned and tested, never a rebuild.
- Login to Docker Hub happens only after the scan and the smoke test pass.

**Never:**
- No `latest` tag, and no version outside `0.x` (E07 lifts this).
- No change to the CI checks of story 1.1.
- No user documentation (E07); no log rotation in the Compose file (E02-REQ-113, story 2.2).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-06, 09, 10 | Release | Tag `v0.1.0` | `gcorbaz/pointsman:0.1.0` (`linux/amd64`) on Docker Hub; GitHub pre-release `v0.1.0` | — |
| E01-REQ-07 | Suffix | Tag `v0.1.0-rc1`, crate 0.1.0 | Smoke test passes on `0.1.0`; image tagged `0.1.0-rc1` | — |
| E01-REQ-08 | Wrong version | Tag `v0.0.9`, crate 0.1.0 | Run fails; nothing pushed, no release | Expected and found versions in the log |
| E01-REQ-08 | Image does not answer | Container exits or stays silent | Run fails within a minute; nothing pushed | Container log shown |
| E01-REQ-15 | Outside `0.x` or malformed | Tags `v1.0.0`, `v0.1`, `v0.1.0-` | Run stops before the build; nothing pushed | Message names the rule |
| E01-REQ-14 | Secret in any layer or in the image settings | Fake token, even removed by a later layer | Run fails; nothing pushed; value redacted | Layer and file named |
| E01-REQ-21 | Missing folder | Compose mount source absent | Start refused; no folder created | Docker names the path |
| E01-REQ-12 | Missing setting | A required Compose variable unset | Compose stops and names the variable | — |

</frozen-after-approval>

## Code Map

Work in the worktree `pointsman-release`, branch `feat/release-pipeline`.

- `.github/workflows/release.yml` (new) -- tag pipeline
- `scripts/smoke-test.sh`, `scripts/scan-image.sh` (new) -- each takes an image name, so they run locally before any tag exists
- `compose.yaml`, `.env.example` (new), `.gitignore` (existing, holds `/target`) -- NAS start; `.env` must be ignored
- `.github/workflows/ci.yml` -- reuse its runner, checkout pin and gitleaks install step; do not change it
- `Dockerfile` -- user 10001, healthcheck, `POINTSMAN_PORT` default 8080; no change needed
- `src/web/mod.rs` -- `/` shows `Version <crate>` before a `<`; `/health` answers `{"status":"ok","version":"<crate>"}`
- `AGENTS.md`, section "Running and verifying", below the managed block -- add the two scripts and the release rule
- Pattern: `../kesh/.github/workflows/release.yml`, minus its `latest` handling

## Tasks & Acceptance

**Execution:**
- [x] `scripts/smoke-test.sh` -- start the image, poll `/health`, compare the version of `/health` and of the page with the expected one, always remove the container -- E01-REQ-07, 08
- [x] `scripts/scan-image.sh` -- scan every layer, the image settings and the binary's strings -- E01-REQ-14
- [x] `.github/workflows/release.yml` -- check the tag, build, scan, smoke-test, log in, push, create the pre-release -- E01-REQ-06, 08, 09, 10, 11, 15
- [x] `compose.yaml`, `.env.example`, `.gitignore` -- published image, user, `/data` and one `/nas/` folder with `create_host_path: false`, port -- E01-REQ-12, 21
- [x] `AGENTS.md` -- record the scripts and how a release is made

**Acceptance Criteria:**
- E01-REQ-09: The release pipeline shall push one tag only, the version, never `latest`.
- E01-REQ-11: The workflow shall name no credential other than the two repository secrets and the run's own GitHub token.
- E01-REQ-12: WHEN the administrator runs the Compose file on the NAS, the container shall serve the page on the LAN (person step).

## Implementation Notes

- The image is built with `--provenance=false`: the provenance data would be pushed without having been scanned.
- The host port variable of `compose.yaml` is `POINTSMAN_HOST_PORT`, distinct from the container's `POINTSMAN_PORT`.
- The image scan fails when no layer holds the binary, so an empty scan cannot pass.
- Not run locally: the tag check against sample tags and a lint of the workflow. The throwaway tags cover the first.
- On a saturated machine `docker run` itself can take minutes; the smoke test's 30 s limit starts after it.

## Plan Change Log

## Review Triage Log

Pass 1 (2026-12-12, quick lens): high 0, medium 1, low 2, false 0, maybe-false 0; one finding about this plan file.

- medium, patch -- a third tag cancels the waiting release (`release.yml`, `concurrency`). Confirmed in GitHub's documentation: the default `queue: single` replaces the pending run. Set `queue: max`.
- low, patch (comment only) -- `scan-image.sh` skips archives, `application/*` files and some paths other than the binary. Real, but the Dockerfile adds only the binary and a Debian package, so nothing is missed today. Scanning the text of every layer was tried: Debian's OpenSSL library gives a false alert, so it would need an exception. The script now says what to do when the Dockerfile adds such a file.
- low, rejected -- a re-run rebuilds and replaces an already published version. Real, but the source commit is the same and the new image is scanned and tested too; a re-run is also the way out when the push works and the pre-release fails. A guard is the administrator's choice.
- rejected, not about the code -- unticked tasks and empty Implementation Notes in this plan. Filled in.

## Design Notes

- **gitleaks does not open image layers by itself.** On the output of `docker save` it read 6 KB of a 137 MB image and reported "no leaks". Each layer must be unpacked into its own folder first, so a file deleted by a later layer is still seen. Tried on 2026-12-12: 13 MB read, no false alert on the clean image, and a fake token found both in a deleted file and in an `ENV`.
- **gitleaks skips binaries**, so the text of `pointsman` goes through `strings` and `gitleaks stdin`.
- The trigger is `v*`, not `v0.*`: a tag such as `v1.0.0` then leaves a failed run that explains the refusal.
- No third-party action: `docker login --password-stdin` and `gh release create --prerelease` are enough. Only the release step receives the GitHub token; `persist-credentials: false`.
- Tag text reaches scripts through environment variables, never through `${{ }}` inside a command.
- Never two release runs at once, and none cancelled midway.
- The gitleaks install step is repeated from `ci.yml`: sharing it would change story 1.1's checks.

## Verification

**Commands:**
- `docker build -t pointsman:local .` then `scripts/smoke-test.sh pointsman:local 0.1.0` -- expected: success; with `0.0.9`, or with an image that exits at once: failure, no container left
- `scripts/scan-image.sh pointsman:local` -- expected: success; on an image with a fake token in a deleted file or an `ENV`: failure, token not shown
- `docker compose config` without `.env` -- expected: names a missing variable; with a missing folder, `docker compose up` refuses and creates nothing; with existing folders and a local image, the page answers
- The commands listed in `AGENTS.md` -- expected: success

**Manual checks (if no CLI):**
- Person step: create the Docker Hub repository and a token, store both repository secrets.
- After merge, each with the administrator's agreement: tags `v1.0.0` and `v0.0.9` fail and publish nothing; `v0.1.0-rc1`, then `v0.1.0`, publish; `latest` stays absent. The two failed tags are then deleted.
- Person step: `docker compose up` on the NAS; the page shows `0.1.0` from a browser on the LAN; a missing folder refuses the start.
