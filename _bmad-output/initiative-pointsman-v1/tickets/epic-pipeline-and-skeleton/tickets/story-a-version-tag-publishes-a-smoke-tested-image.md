---
id: 2
type: story
title: "A version tag publishes a smoke-tested image"
parent: epic-pipeline-and-skeleton
covers: [E01-REQ-06, E01-REQ-07, E01-REQ-08, E01-REQ-09, E01-REQ-10, E01-REQ-11, E01-REQ-12, E01-REQ-14, E01-REQ-15, E01-REQ-21]
okrs: []
invariants: [INV-12]
context:
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
after: [1]
refined: false
hitl: true
risk: medium
---

# A version tag publishes a smoke-tested image

## Description

Reusing story 1's image and version page, pushing a `v0.x` tag builds, smoke-tests, scans and publishes the image to Docker Hub with a pre-release GitHub Release, once the administrator has stored the Docker Hub credentials as repository secrets. The administrator then starts it on the NAS from the Docker Compose file.

## Requirements

- **E01-REQ-06 — Image on tag:** WHEN a version tag `v0.Y.Z` or `v0.Y.Z-suffix` is pushed, the release pipeline shall build a `linux/amd64` image.
- **E01-REQ-15 — Pre-release tags only:** IF a version tag is outside `0.x`, THEN the release pipeline shall build and push nothing.
- **E01-REQ-14 — Image secret scan:** WHEN the release pipeline has built an image, it shall scan the image for passwords, tokens and keys.
- **E01-REQ-14 — Secret in image:** IF the image scan finds a password, token or key, THEN the release pipeline shall push nothing.
- **E01-REQ-07 — Smoke start:** WHEN the release pipeline has built an image, it shall start a container from that image.
- **E01-REQ-07 — Smoke version:** WHEN the smoke container runs, the release pipeline shall check the page reports the tag's version without its suffix.
- **E01-REQ-07 — Smoke health:** WHEN the smoke container runs, the release pipeline shall check `/health` answers with the same version.
- **E01-REQ-08 — No push on failure:** IF the smoke test fails, THEN the release pipeline shall push no image to Docker Hub.
- **E01-REQ-09 — Version tag push:** WHEN the smoke test and the image scan pass, the release pipeline shall push the image under its version tag.
- **E01-REQ-09 — Latest untouched:** The release pipeline shall never push the `latest` tag.
- **E01-REQ-10 — Release record:** WHEN the release pipeline pushes an image, it shall create a GitHub Release marked as pre-release.
- **E01-REQ-11 — Credentials as secrets:** The release pipeline shall read Docker Hub credentials from repository secrets only.
- **E01-REQ-12 — Compose file:** The repository shall hold a Docker Compose file that runs the published image.
- **E01-REQ-12 — Compose mounts:** The Docker Compose file shall mount `/data` and the NAS folders under `/nas/`, and set the container's user.
- **E01-REQ-21 — Missing NAS folder:** IF a folder the Docker Compose file mounts is missing on the NAS, THEN Docker shall refuse to start the container.
- **E01-REQ-12 — Compose start:** WHEN the administrator runs the Docker Compose file on the NAS, the container shall serve the minimal web page.

## Invariants & Boundaries

- Binding invariants: `INV-12` (no secrets shipped)
- Must not change: the CI checks of story 1.
- Must not change: no user documentation on GitHub or Docker Hub; E07 owns it.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-06, 09, 10 | Push tag `v0.1.0` | `gcorbaz/pointsman:0.1.0` on Docker Hub; pre-release `v0.1.0` on GitHub | Docker Hub, GitHub Releases |
| E01-REQ-07 | Push tag `v0.1.0-rc1` | Smoke test passes on page version `0.1.0` | Release run log |
| E01-REQ-08 | Tag whose image fails the smoke test | Run fails; no new tag on Docker Hub | Throwaway tag, Docker Hub |
| E01-REQ-09 | After any release | `latest` absent or unchanged | Docker Hub tags page |
| E01-REQ-15 | Push tag `v1.0.0` | Run builds and pushes nothing | Release run log, Docker Hub |
| E01-REQ-14 | Image scan finding | Run fails; nothing pushed | Release run log |
| E01-REQ-11 | Read the release workflow | Credentials come only from repository secrets | Review, secret scan |
| E01-REQ-21 | Compose file naming a folder absent on the NAS | Start refused; no empty folder created | Manual check on the NAS |
| E01-REQ-12 | `docker compose up` on the NAS | Browser on the LAN shows the page with version `0.1.0` | Manual check on the NAS |

Verify: Push tag v0.1.0: the image gcorbaz/pointsman:0.1.0 appears on Docker Hub, `latest` does not move, a pre-release exists on GitHub; `docker compose up` on the NAS serves the page with version 0.1.0; a tag whose image fails the smoke test pushes nothing.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-pipeline-and-skeleton/epic-pipeline-and-skeleton.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-17, Structural seed and operations (deployment, pre-ship gates)
- pattern — Kesh repository, `.github/workflows/release.yml`: build on tag, smoke-test, then push

## Notes

- Person step: the administrator creates the Docker Hub repository and an access token, then stores them as the repository secrets `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN`.
- Person step: the administrator runs the Docker Compose file on the NAS and opens the page from a browser on the LAN.
- Decision (2026-12-11): the image is `gcorbaz/pointsman`; the Compose file follows AD-17 (architecture spine).
- Risk medium: a wrong image published to Docker Hub is public; the smoke test and image scan gate every push.
