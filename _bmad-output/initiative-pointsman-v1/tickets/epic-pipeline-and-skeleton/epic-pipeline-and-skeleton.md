---
type: epic
title: "E01: Pipeline and skeleton"
parent: initiative-pointsman-v1
covers: [E01, CAP-13]
okrs: []
invariants: [INV-11, INV-12, INV-13]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
refined: true
risk: low
---

# E01: Pipeline and skeleton

## Description

Delivers the whole CI chain on GitHub and an image published to Docker Hub, with a minimal web page that shows the container runs. Every later epic ships through this pipeline. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

The administrator gets a published Pointsman image from a version tag, with no manual build step.

## OKRs

Moves no OKR directly; every later epic ships through it.

## Invariants

- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.
- **INV-12 — No secrets shipped:** Pointsman's repository, images and example configuration shall contain no password, token, key or personal information.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.

## Requirements

- **E01-REQ-01 — Checks on every change:** WHEN a branch is pushed or a pull request is opened, CI shall run the format check, lint, build and tests.
- **E01-REQ-02 — Failing checks block:** IF a CI check fails, THEN GitHub shall refuse to merge the pull request into `main`.
- **E01-REQ-03 — Secret scan:** WHEN CI runs, CI shall scan the repository for passwords, tokens and keys, and fail on a finding (INV-12).
- **E01-REQ-04 — Image sanity build:** WHEN CI runs on a pull request, CI shall build the container image without pushing it.
- **E01-REQ-05 — Minimal web page:** WHEN a browser opens the container's web port, Pointsman shall serve a page showing its name and version.
- **E01-REQ-06 — Image on tag:** WHEN a version tag `vX.Y.Z` or `vX.Y.Z-suffix` is pushed, the release pipeline shall build a `linux/amd64` image.
- **E01-REQ-07 — Smoke test:** WHEN the release pipeline has built an image, it shall check the running image's page reports the tag's version without its suffix.
- **E01-REQ-08 — No push on failure:** IF the smoke test fails, THEN the release pipeline shall push no image to Docker Hub.
- **E01-REQ-09 — Version tag only:** WHEN the smoke test passes, the release pipeline shall push the image under its version tag only, never `latest`.
- **E01-REQ-10 — Release record:** WHEN the release pipeline pushes an image, it shall create a GitHub Release marked as pre-release.
- **E01-REQ-11 — Credentials as secrets:** The release pipeline shall read Docker Hub credentials from repository secrets only (INV-12).
- **E01-REQ-12 — Compose start:** WHEN the administrator runs the Docker Compose file on the NAS, the container shall start and serve the minimal web page.
- **E01-REQ-13 — Self-contained page:** The minimal web page shall load no resource from outside the container (INV-13).
- **E01-REQ-14 — Image secret scan:** WHEN the release pipeline has built an image, it shall scan the image for passwords, tokens and keys, and push nothing on a finding (INV-12).
- **E01-REQ-16 — Health endpoint:** WHEN `/health` is requested, Pointsman shall answer that it runs and report its version.
- **E01-REQ-17 — Port from the environment:** Pointsman shall listen on the port the container's environment sets, with a default when none is set.
- **E01-REQ-18 — Container health:** The image shall report the container's health to Docker without any extra tool in the image.
- **E01-REQ-19 — Non-root:** The container shall run Pointsman without root privileges.
- **E01-REQ-20 — Translations complete:** IF a UI string exists in English or French only, THEN CI shall fail.
- **E01-REQ-21 — Missing NAS folder:** IF a folder the Docker Compose file mounts is missing on the NAS, THEN the container shall not start.
- **E01-REQ-15 — Pre-release tags only:** IF a version tag is outside `0.x`, THEN the release pipeline shall build and push nothing; E07 lifts this rule.

## Done when

- A version tag produces a published image that starts on the NAS from a Docker Compose file and shows its minimal web page.
- CI builds, tests, lints, builds the `linux/amd64` image and smoke-tests it through the minimal web page before pushing to Docker Hub.
- A secret scan of the repository and the image finds nothing (INV-12).

## Boundaries

- Non-goal: user documentation on GitHub or Docker Hub; E07 owns it.
- Non-goal: moving the `latest` tag; only pre-release `0.x` versions are published before E07.
- Non-goal: any routing behaviour; E02 owns it.
- Touch point: GitHub Actions and Docker Hub — build and publish; owner: administrator.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E01 (saved notes)
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-1 to AD-4, AD-17, AD-19, Stack, Structural seed and operations
- pattern — Kesh release pipeline (`.github/workflows/release.yml` in the Kesh repository): build on tag, smoke-test, then push

## Notes

- Decision (2026-12-11): the image is published as `gcorbaz/pointsman` (architecture spine, Deployment).
- Decision (2026-12-11): the architecture spine settles the stack and container contract: AD-2 (axum, askama, htmx), AD-3, AD-4 (Fluent from E01), AD-17, AD-19 (Rust 1.100.1, edition 2024); E01-REQ-16 to E01-REQ-21 come from it.
- Assumption: the image builds on Debian trixie (architecture spine, Structural seed); story 1 confirms the tags.
- Decision (2026-12-11): the administrator wants the architecture reviewed with Winston before the Rust stack is chosen; story 1 waits on it.
- Assumption: E01-REQ-04 (image sanity build on pull requests) is derived, not from the PRD nor Kesh; it catches a broken image before a tag.
- Decision (2026-12-11): story 2 waits on story 1 for the Cargo project, the Dockerfile and the version page.
- Decision (2026-12-11): the page shows the `Cargo.toml` version; the smoke test compares it with the tag stripped of its suffix, as in Kesh.
- Decision (2026-12-11): failing CI blocks merging into `main` through branch protection, which the administrator sets.
- Decision (2026-12-11): the release pipeline refuses tags outside `0.x` until E07.
- Story 1 records the build, test and lint invocations in AGENTS.md, closing its TODO.
- Assumption: no dependency-advisory audit in E01; the PRD lists build, tests, lint, image build and publication only.
