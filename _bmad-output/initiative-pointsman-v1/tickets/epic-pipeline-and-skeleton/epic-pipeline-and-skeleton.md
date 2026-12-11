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
refined: false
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
