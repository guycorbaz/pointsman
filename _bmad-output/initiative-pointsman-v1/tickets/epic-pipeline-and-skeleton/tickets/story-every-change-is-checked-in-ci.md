---
id: 1
type: story
title: "Every change is checked in CI"
parent: epic-pipeline-and-skeleton
covers: [E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-13, E01-REQ-16, E01-REQ-17, E01-REQ-18, E01-REQ-19, E01-REQ-20]
okrs: []
invariants: [INV-11, INV-12, INV-13]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
after: []
refined: true
hitl: true
risk: low
---

# Every change is checked in CI

## Description

A pull request on the new Cargo project runs format, lint, build, tests, a secret scan and an image sanity build, and the minimal web page answers from a locally built container, which the release story reuses. The story also records the build, test and lint commands in AGENTS.md, and the administrator protects `main` so failing checks block merging.

## Requirements

- **E01-REQ-01 — Format check:** WHEN a branch is pushed or a pull request is opened, CI shall run the format check.
- **E01-REQ-01 — Lint:** WHEN a branch is pushed or a pull request is opened, CI shall run the linter with warnings treated as errors.
- **E01-REQ-01 — Build:** WHEN a branch is pushed or a pull request is opened, CI shall build the project.
- **E01-REQ-01 — Tests:** WHEN a branch is pushed or a pull request is opened, CI shall run the tests.
- **E01-REQ-02 — Failing checks block:** IF a CI check fails, THEN GitHub shall refuse to merge the pull request into `main`.
- **E01-REQ-03 — Secret scan:** WHEN CI runs, CI shall scan the repository for passwords, tokens and keys.
- **E01-REQ-03 — Secret found:** IF the secret scan finds a password, token or key, THEN CI shall fail.
- **E01-REQ-04 — Image sanity build:** WHEN CI runs on a pull request, CI shall build the container image.
- **E01-REQ-04 — No push from CI:** CI shall push no image to Docker Hub.
- **E01-REQ-05 — Name on the page:** WHEN a browser opens the container's web port, Pointsman shall serve a page showing the name Pointsman.
- **E01-REQ-05 — Version on the page:** WHEN a browser opens the container's web port, Pointsman shall show the version from `Cargo.toml` on the page.
- **E01-REQ-13 — Self-contained page:** The minimal web page shall load no resource from outside the container.
- **E01-REQ-13 — Same-origin policy:** Pointsman shall send a content security policy that allows resources from its own origin only.
- **E01-REQ-16 — Health endpoint:** WHEN `/health` is requested, Pointsman shall answer that it runs and report its version.
- **E01-REQ-17 — Port from the environment:** Pointsman shall listen on the port set by `POINTSMAN_PORT`, 8080 when unset.
- **E01-REQ-18 — Container health:** The image shall declare a healthcheck that runs `pointsman healthcheck`.
- **E01-REQ-19 — Non-root:** The container shall run Pointsman as a non-root user.
- **E01-REQ-20 — Strings from Fluent:** Pointsman shall take every string of the minimal page from the English and French Fluent files.
- **E01-REQ-20 — Translations complete:** IF a Fluent key exists in one language only, THEN CI shall fail.
- **Toolchain pinned:** The repository shall pin the Rust toolchain and edition that AD-19 names.
- **Commands recorded:** AGENTS.md shall list the build, test and lint commands in its "Running and verifying" section.

## Invariants & Boundaries

- Binding invariants: `INV-11` (configuration only), `INV-12` (no secrets shipped), `INV-13` (data stays inside)
- Must not change: no publication to Docker Hub and no version tag; story 2 owns them.
- Must not change: no routing, queue or configuration behaviour; E02 owns them.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-01 | Pull request with clean code | Format, lint, build and test checks pass | GitHub checks tab |
| E01-REQ-01 | Pull request with a lint warning | Lint check fails | Throwaway branch |
| E01-REQ-02 | Pull request with a failing check | Merge button disabled on `main` | GitHub pull request page |
| E01-REQ-03 | Commit adding a fake token string | Secret scan check fails | Throwaway branch |
| E01-REQ-04 | Pull request | Image builds; Docker Hub shows no new tag | Checks tab, Docker Hub |
| E01-REQ-05 | `docker run` of the local image, browser on its port | Page shows "Pointsman" and the `Cargo.toml` version | Manual browser check |
| E01-REQ-13 | Page loaded with the network panel open | Every request goes to the container | Browser developer tools |
| E01-REQ-13 | `curl -I` on `/` | `Content-Security-Policy: default-src 'self'` header | CLI |
| E01-REQ-16 | `curl` on `/health` | Success status and the `Cargo.toml` version | CLI |
| E01-REQ-17 | `docker run -e POINTSMAN_PORT=9000` | Page served on port 9000; on 8080 without the variable | CLI |
| E01-REQ-18 | `docker inspect` on a running container | Health status `healthy` | CLI |
| E01-REQ-19 | `docker exec` running `id -u` | A non-zero user id | CLI |
| E01-REQ-20 | Remove one key from the French file | CI check fails | Throwaway branch |
| Commands recorded | Read AGENTS.md | Build, test and lint commands listed | Review |

Verify: Open a pull request: every CI check is green; push a commit with a fake token: the secret scan fails and merging is refused; run the image locally: the page shows Pointsman and its version and loads nothing from outside the container.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-2, AD-3, AD-4, AD-17, AD-19, Stack, Structural seed and operations (directory scaffold, pre-ship gates)
- rules — AGENTS.md, sections Policy, Running and verifying

## Notes

- Person step: the administrator turns on branch protection for `main`, requiring the CI checks to pass before merging.
- Decision (2026-12-11): stack, toolchain and image follow the architecture spine (AD-2, AD-3, AD-4, AD-17, AD-19); the image base tags (Debian trixie) are confirmed here.
- Done (2026-12-12): ruleset "Protect main" is active on the default branch: deletion and force pushes blocked, pull request required with no approval. Left for this story: add the CI checks as required status checks once they have run once, with branches required to be up to date.
