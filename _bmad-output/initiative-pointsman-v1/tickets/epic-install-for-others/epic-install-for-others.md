---
type: epic
title: "E07: Install for others"
parent: initiative-pointsman-v1
covers: [E07, CAP-13]
okrs: [OKR-5]
invariants: [INV-12, INV-13]
sources:
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
refined: false
risk: low
---

# E07: Install for others

## Description

Delivers the user documentation once Pointsman is usable: the LaTeX manual, a README with screenshots, a website, the Docker Hub description, a documented Docker Compose file and an install guide for a Synology NAS. Derived from the [initiative](../../initiative-pointsman-v1.md) and the [PRD Epic map](../../prd-pointsman/prd-pointsman.md#epic-map).

## Outcome

A person outside the household, an SME included, installs and configures Pointsman from the documentation.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | — |

## Invariants

- **INV-12 — No secrets shipped:** Pointsman's repository, images and example configuration shall contain no password, token, key or personal information.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.

## Done when

- An outside person runs Pointsman from the published image and configures three routes, following the documentation alone (OKR-5).
- The install guide puts `/data` and its nightly snapshot folder in the NAS backups and carries E02's restore procedure.
- The manual says Pointsman is not an archive, where it sits in the records chain, and carries the destination contract.
- The install guide documents SMTP for E10's alerts.
- The guide states Pointsman is not meant for the Internet; remote access goes through the installer's VPN or proxy.
- The `latest` tag moves to the first release.

## Boundaries

- Non-goal: a hosted or multi-tenant service.

## References

- parent — _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md, sections Capabilities, Invariants, Notes
- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, section Epic map, E07 (saved notes)

## Notes

- Decision (2026-12-11): the user documentation is written in LaTeX, for quality PDF output; its skeleton (`docs/manual/`) is set up ahead of E07, its content is written in E07.
- Open question: OQ-10 — how the website, README and Docker Hub description reuse the LaTeX manual, since LaTeX produces PDF; owner: administrator, at E07 refinement.
- Open question: OQ-11 — is the manual published in English only, or also in French like the UI? Owner: administrator, at E07 refinement.
- Open question: OQ-2 — who is the outside person who installs and configures Pointsman for OKR-5; owner: administrator; before E07 starts.
- Decision (2026-12-11): OQ-6 settled — Pointsman is not an archive; legal retention belongs to the archive downstream.
