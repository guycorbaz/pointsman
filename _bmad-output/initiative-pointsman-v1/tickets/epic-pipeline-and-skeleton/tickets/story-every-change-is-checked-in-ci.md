---
id: 1
type: story
title: "Every change is checked in CI"
parent: epic-pipeline-and-skeleton
covers: [E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-13]
okrs: []
invariants: [INV-11, INV-12, INV-13]
context: []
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
| Commands recorded | Read AGENTS.md | Build, test and lint commands listed | Review |

Verify: Open a pull request: every CI check is green; push a commit with a fake token: the secret scan fails and merging is refused; run the image locally: the page shows Pointsman and its version and loads nothing from outside the container.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md, sections Requirements, Notes
- rules — AGENTS.md, sections Policy, Running and verifying

## Notes

- Person step: the administrator turns on branch protection for `main`, requiring the CI checks to pass before merging.
- Unknown: which Rust stack serves the page; settled by Winston's architecture spine before this story starts (epic Notes).
