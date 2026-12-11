---
title: "Pointsman v1 — Initiative PRD"
template: prd
version: 1.6.0
status: final
created: "2026-12-11"
updated: "2026-12-11"
sources:
  - README.md
  - _bmad-output/party-mode/memories/product-team/memory.md
  - _bmad-output/initiative-pointsman-v1/party-pointsman-objectives/party-pointsman-objectives.html
  - _bmad-output/initiative-pointsman-v1/initiative-pointsman-v1.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
  - _bmad-output/initiative-pointsman-v1/tickets/tickets.toml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-*/epic-*.md
---

# Pointsman v1 — Initiative PRD

## Table of Contents

- [Problem and users](#problem-and-users) — the gap, who has it, household and SME
- [OKRs](#okrs) — how v1 is graded, from real use after E06
- [Scope and non-goals](#scope-and-non-goals) — v1, v2 (parked), later, never
- [Invariants](#invariants) — rules every epic inherits, INV-1 to INV-14
- [Shared nouns and seams](#shared-nouns-and-seams) — vocabulary, outside systems
- [Journeys](#journeys) — end-to-end flows
- [Capabilities Matrix](#capabilities-matrix) — capabilities to epics and OKRs
- [Epic map](#epic-map) — the slices, one linear chain E01 to E07
- [Deferred decisions and risks](#deferred-decisions-and-risks) — open and settled questions

## Problem and users

Readers: the administrator, the architect (Winston), the product owner (Sofia) and coding agents. Built on the [README](../../../README.md) and the Product Team roundtable of 2026-12-11; brought in line with the administrator's decisions of 2026-12-11 recorded in the [initiative](../initiative-pointsman-v1.md) Notes and with the [architecture spine](../arch-spine-pointsman/arch-spine-pointsman.md).

**The problem.** A household receives 10 to 30 documents per week: paper scanned by two scanners that write to a Synology NAS, PDFs, and sometimes photos or Office files. About ten per week arrive by email; a user saves their attachments by hand into the inbox folder `A_traiter`. The user then copies each document by hand to every place it must go: the Kesh accounting import folder, the Paperless archive, a project's `input` folder. During archive campaigns the volume rises. The copying is the error source: a copy is regularly forgotten, or a file lands in the wrong place. No tool in place fills this gap: Paperless only classifies, and Kesh waits for documents to be brought to it.

**What Pointsman is.** Pointsman fills the gap between receiving a document and every tool waiting for it. It carries out a person's decision without ever forgetting a copy, and decides nothing on its own — not yet.

**Who it must work for.** The administrator's household is the first user, but Pointsman must also work in an SME environment: the stakes are a launch, not personal use, and every epic is judged against both. Every install has at least an administrator, who configures, and users, who triage. Documents, file names and journal contents never leave the organization running Pointsman (INV-13).

**Users.**
- **Users** — the people who triage, several times a week or less often, on a PC or tablet on the local network. Their job: send each incoming document to all its destinations in one choice.
- **Administrator** — the person who installs Pointsman and configures inputs, entries, routes and destinations in the web configurator. Also triages.
- **Other installations** — another household, or a small business (SME), that installs its own Pointsman with its own routes. Not a multi-tenant service.
- **Agents** (v2, parked) — AI agents that propose or execute routes through MCP, running locally inside the organization.

Non-users: phone users (screen too small to read a PDF), anyone outside the local network.

**When real use starts.** Pointsman enters real use only once users are configurable, at the end of E06. Routings before that are trials, and the journal records them under one implicit actor (AD-14).

## OKRs

Judged by the administrator alone. Bands proposed by John and accepted by the administrator as realistic. Readings start after E06, when real use starts; routings before that are trials and do not count. The "Epics" columns follow the [Epic map](#epic-map), which is authoritative.

**Objective 1 — Nothing forgotten.** Every incoming document reaches all its destinations, and the administrator no longer feels something was forgotten.

| OKR | Measure | Today | Passable | Good | Excellent | How and when measured | Epics |
|---|---|---|---|---|---|---|---|
| **OKR-1 — Routed through Pointsman** | Share of incoming documents routed by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included (parked with E09) | Journal against the administrator's estimate of documents received; monthly, first 3 months after E06 | E02, E04, E06 (E09 parked) |
| **OKR-2 — Found missing** | Documents found missing downstream (Kesh reconciliation, project review) per month | "regularly" | ≤ 1 | 0 over 3 months | 0 over 6 months | The administrator's note at each Kesh reconciliation and project review | E03 |
| **OKR-3 — Correct routing** | Routings undone or corrected, per 100 documents | unknown (OQ-8) | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | E03, E04, E05 (E08 parked) |
| **OKR-4 — Failures surface** | Time from a failed route to the administrator's email | n/a | < 24 h | < 1 h | < 15 min | Journal timestamp against email timestamp; at each incident | E06 |

**Objective 2 — Usable by others.** A person outside the household, an SME included, can set Pointsman up. Users triage but do not configure; the administrator configures.

| OKR | Measure | Today | Passable | Good | Excellent | How and when measured | Epics |
|---|---|---|---|---|---|---|---|
| **OKR-5 — Set up by someone else** | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | E05, E06, E07 |

The OKR-1 Excellent band (emailed documents included) needs the mailbox input, parked with E09 and CAP-12 until a v2 initiative exists; v1 is graded on Passable and Good. How the journal-based measures and the triage time are read is open (OQ-9).

**Counter-metrics:**
- **Triage time** keeps OKR-1 honest: median time to triage one document stays ≤ 30 s, so adoption is not bought with a slower routine.
- **Routes refused** keeps OKR-2 honest: refused routes stay visible on the error page and do not count as success.

## Scope and non-goals

**In v1** — triage by hand, without forgetting:
- One or more inputs, each naming its queue; on intake a document leaves the input for Pointsman's internal store.
- Named entries with a one-line description; trash is an entry like any other.
- Routes as ordered action lists (copy to destinations, release the source), all or nothing.
- Nested queues; options read live from the file system (the projects in `Projets actuels`), with search, recents and refresh.
- Retention of originals (30 days by default, configurable), undo, history.
- Fingerprint index (1 year by default, configurable) separate from the rotating journal.
- Error page, content-free error emails and a digest of pending work (INV-14).
- Configurable users: login with two roles (administrator configures, users triage); UI in English and French.
- Configuration held in Pointsman's database as whole revisions, set from a web configurator from E02 on, with TOML import and export on the same page; no configuration volume and no hand-edited file (AD-5, AD-20).
- Delivery: source on GitHub, CI from the first epic, images published to Docker Hub; user documentation once Pointsman is usable: a manual written in LaTeX for quality PDF output (skeleton `docs/manual/` from PR #3, content written in E07), plus README with screenshots, website, Docker Hub description and install guide.

**v2, parked out of this initiative until a v2 initiative is created** (E08, E09, CAP-11, CAP-12, the OKR-1 Excellent band):
- AI agent over MCP, OCR as a route action, proposed routes and file names — once v1 has proven the routes. The agent and the OCR run locally, inside the organization (INV-13).
- Dedicated forward-to mailbox as a second input — a third of the flow arrives by email.

**Later, and what brings it in:**
- Undo inside Paperless through its API — v2; v1 accepts the risk.
- Splitting scanned stacks on Patch T sheets — after v2, for archive campaigns.
- An automatic decider that acts only when sure — after the agent, measured against the journal of human choices.
- Per-input entry lists — when an SME needs them.
- Previews of Office files — if their absence hurts.

**Never:**
- Pointsman does not classify; it carries out a decision taken by a person or an agent.
- Conditions are never evaluated inside routes; they belong to whoever decides.
- Not reachable from the Internet; remote access is the installer's VPN or proxy.
- No document content, file name or journal content sent outside the organization's network (INV-13).
- No hard-coded names (Kesh, Paperless, Projects, trash) and no default value that assumes one installation.
- Not a multi-tenant SaaS.
- No phone app.

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall keep the document in its queue.
- **INV-2 — Verified release:** Pointsman shall release the original of a document only after it verifies every copy against the fingerprint.
- **INV-3 — No silent double routing:** IF the fingerprint of a document is in the fingerprint index, THEN Pointsman shall hold the document until a person confirms the routing.
- **INV-4 — When in doubt, nothing:** IF no actor has chosen an entry for a document, THEN Pointsman shall keep the document in its queue.
- **INV-5 — Destination check:** IF a destination folder is missing at routing time, THEN Pointsman shall refuse the route before the first copy.
- **INV-6 — Only the configured subfolder:** Pointsman shall create no folder except the configured subfolder inside an existing option folder.
- **INV-7 — Stable files only:** IF a file in an input is still being written, THEN Pointsman shall not take the file.
- **INV-8 — Actor recorded:** Pointsman shall record the actor of each routing in the journal.
- **INV-9 — No hidden half route:** IF Pointsman restarts during a route, THEN Pointsman shall report the route as incomplete.
- **INV-10 — Retained originals:** Pointsman shall keep each released original for the configured retention period.
- **INV-11 — Configuration only:** Pointsman shall take every entry, route, destination and name from the configuration.
- **INV-12 — No secrets shipped:** Pointsman's repository, images and example configuration shall contain no password, token, key or personal information.
- **INV-13 — Data stays inside:** Pointsman shall send no document content, file name or journal content outside the organization's network.
- **INV-14 — Content-free alerts:** Pointsman's alert emails and digests shall state only the kind and count of pending work, never a document name or content.

## Shared nouns and seams

Use the English terms below verbatim in the code, the documentation and every epic, also when the conversation is in French.

| Noun | What it is | Major states | Record held by |
|---|---|---|---|
| **Configuration** | The whole set of inputs, queues, entries, routes, destinations and settings, kept as revisions; set from the web configurator, imported and exported as TOML | revision active, inactive | Pointsman database (`/data`) |
| **Input** | A folder Pointsman watches for new files; names the queue its documents enter | — | Configuration |
| **Document** | One incoming file, from intake until its original expires | see diagram | Internal store |
| **Internal store** | Pointsman's own folder in the `/data` volume, outside any synchronized folder | — | Pointsman |
| **Fingerprint** | A hash of the original file's content, taken at intake | — | Fingerprint index |
| **Fingerprint index** | Fingerprints of routed documents, kept for the configured period (1 year by default) | — | Pointsman |
| **Queue** | A list of documents waiting for a choice; internal, never a folder | — | Internal store |
| **Entry** | A named choice with a one-line description, shown in a queue | — | Configuration |
| **Route** | The ordered actions an entry runs, all or nothing | pending, running, done, failed, incomplete | Journal |
| **Destination** | A folder a route copies to: a plain folder or a folder another tool consumes | present, missing | Configuration |
| **Option list** | Choices read from the file system at display time (the projects in `Projets actuels`) | — | File system |
| **Retained original** | The original kept after release, for undo | kept, expired | Internal store |
| **Actor** | Who chose the entry: a user (login, from E06; one implicit actor before), the system, or an agent (MCP key, v2) | — | Pointsman database |
| **Journal** | Who routed what, where and when; rotates | — | Pointsman |
| **Incident** | A failed, refused or interrupted route waiting for attention | open, resolved | Journal |

```mermaid
stateDiagram-v2
    [*] --> Queued: intake (file stable, moved to internal store)
    Queued --> Held: fingerprint already in index
    Held --> Queued: person confirms
    Queued --> Queued: entry opens a sub-queue
    Queued --> Routing: actor chooses an entry
    Routing --> Routed: every copy verified
    Routing --> Queued: copy failed or destination missing
    Routing --> Queued: restart, route reported incomplete
    Routed --> Queued: undo
    Routed --> Expired: retention period over
    Expired --> [*]
```

Seams:

| System | What crosses | Other side owned by |
|---|---|---|
| Scanners and Synology Drive | New files into the input folder `A_traiter` | Administrator (NAS) |
| Kesh import folder | Copies; Kesh consumes them on a manual import | Kesh |
| Paperless consume folder | Copies; Paperless consumes them within seconds | Paperless |
| Project folders (`Projets actuels`) | Folder names read; copies into each project's `input` folder, emptied at project review | Administrator |
| Mail server (SMTP) | Content-free alerts only: error emails and digests stating the kind and count of pending work (INV-14); the only outbound connection (AD-3) | Email provider |
| Browsers on the local network | The web UI, the web configurator included | Users, administrator |
| GitHub (`guycorbaz/pointsman`) | Source, pull requests, image builds | Administrator |
| Docker Hub | Published Pointsman images | Administrator |
| Container runtime on the NAS (Docker Compose) | The image; the `/data` volume (database, configuration revisions, internal store); the NAS shared folders mounted under `/nas/`, inside which inputs and destinations are set from the web UI (AD-17) | Administrator (NAS) |
| MCP clients, OCR tool, mailbox (v2, parked) | Proposals and routes; OCR text; forwarded attachments; agent and OCR run inside the organization (INV-13) | Agent owners; administrator |

```mermaid
flowchart LR
    S[Scanners / Synology Drive] -->|files| I[A_traiter]
    I -->|intake| P((Pointsman))
    B[Browsers on LAN] <-->|web UI, configurator| P
    P -->|copies| K[Kesh import]
    P -->|copies| Q[Paperless consume]
    P -->|copies| J[Projets actuels / project / input]
    J -.->|folder names| P
    P -->|content-free alerts, digest| M[SMTP]
    A[Agents via MCP - v2, parked] -.-> P
```

## Journeys

- **UJ-1 — A user routes a scanned invoice.** A scanner drops a file into `A_traiter`. Pointsman takes it once stable, fingerprints it and moves it to the internal store (E02). The user opens the queue, reads the preview and picks "Comptabilité famille" (E02). Pointsman checks the destinations, copies to the Kesh import and Paperless consume folders, verifies the copies and releases the original to retention (E02, E03).
- **UJ-2 — A user files a document into a project.** The user picks "Projets"; the document moves to the projects queue. The user searches the project among 62 and picks it. Pointsman creates the `input` subfolder when missing and copies the document (E04).
- **UJ-3 — A user corrects a wrong routing.** In the history the user undoes a routing. The document goes back to its queue. Pointsman removes the copies it can and states which destination already consumed the file (E03).
- **UJ-4 — A route fails while nobody watches.** The Kesh share is not mounted. Pointsman refuses the route before the first copy and keeps the document queued. The error page shows the incident and the administrator gets an email that names no document (E03, E06).
- **UJ-5 — The administrator adds a route.** In the web configurator the administrator creates an entry with its description and actions and saves it as a new configuration revision (E02); from E05 the administrator first tries it on a queued document without effect (E05).
- **UJ-6 — The administrator removes a route.** The administrator removes an entry and its route. Pointsman refuses the removal while a queue behind the entry holds documents. The history keeps past routings readable, and an earlier revision can be made active again (E05).
- **UJ-7 — A user discards a document dropped by mistake.** The user picks the trash entry. The original goes to retention like any routed document and stays recoverable from the history (E03).

```mermaid
flowchart TD
    A[File in A_traiter] -->|stable| B[Intake: fingerprint, move to store]
    B --> C{Fingerprint known?}
    C -->|yes| H[Held: person confirms] --> D
    C -->|no| D[Queue]
    D -->|choose entry| E{Sub-queue?}
    E -->|yes| D
    E -->|no| F{Destinations present?}
    F -->|no| X[Refused: incident, content-free email] --> D
    F -->|yes| G[Copy and verify]
    G -->|a copy fails| X
    G -->|all verified| R[Routed: original retained]
    R -->|undo| D
```

## Capabilities Matrix

| ID | Capability | Owning Epics | OKRs Moved |
|---|---|---|---|
| **CAP-1 — Intake** | Take stable files from inputs into the internal store, with their fingerprint | E02 (E09 parked) | OKR-1 |
| **CAP-2 — Route execution** | Run a route all or nothing, verify copies, release the original | E02, E03 | OKR-2 |
| **CAP-3 — Retention and undo** | Keep originals for the retention period; undo a routing; trash | E03 | OKR-3 |
| **CAP-4 — Duplicate guard** | Hold documents whose fingerprint is in the fingerprint index | E03 | OKR-2 |
| **CAP-5 — Queues and option lists** | Nested queues; options read from the file system | E02, E04 | OKR-1, OKR-3 |
| **CAP-6 — Triage UI** | Queue view with preview, entries with descriptions, history, error page | E02, E04, E06 | OKR-1, OKR-3 |
| **CAP-7 — Configuration** | Configuration revisions in the database; web configurator with validation and TOML import and export (E02), extended by each epic's settings; dry run on a document, revision history with rollback, removal rules (E05) | E02, E05 | OKR-3, OKR-5 |
| **CAP-8 — Access** | Configurable users, login, two roles, two triagers at once | E06 | OKR-1 |
| **CAP-9 — Alerts** | Content-free error emails and digest of pending work | E06 | OKR-4 |
| **CAP-10 — Languages** | UI in English and French | E06 | OKR-5 |
| **CAP-11 — Agent access** (v2, parked) | MCP, one key per agent, local OCR, proposed routes and file names | parked (E08) | OKR-3 |
| **CAP-12 — Mailbox input** (v2, parked) | Forward-to mailbox as an input | parked (E09) | OKR-1 |
| **CAP-13 — Delivery** | CI on GitHub, image builds, Docker Hub publication, Docker Compose file, user documentation (LaTeX manual) | E01, E07 | OKR-5 |

## Epic map

E01 to E07 make v1 and build in one linear chain, E01 → E02 → … → E07: E03 to E06 share the queue model, the configuration schema and the UI. Each epic that adds settings extends the web configurator and its validation in the same change, from E02 on. E08 and E09 (v2) are parked out of this initiative, with CAP-11, CAP-12 and the OKR-1 Excellent band, until a v2 initiative is created. **First epic: E01**: it needs nothing else, and every later epic ships through its pipeline. E02 then proves the promise on the real NAS. The epic the administrator is least sure of: **E05**.

### E01: Pipeline and skeleton
- Owns CAP-13 (first cut).
- Delivers the whole CI chain on GitHub and an image published to Docker Hub, with a minimal web page that shows the container runs.
- Done when a version tag produces a published image that starts on the NAS from a Docker Compose file and shows its minimal web page.
- Moves no OKR directly; every later epic ships through it. Needs nothing from another epic.

Saved for this epic:
- The administrator wants the project automated as much as possible, early: build, tests, lint, image build, and publication to Docker Hub on a version tag, all in CI.
- The minimal web page exists to test the published image; the CI smoke test uses it.
- Build for `linux/amd64` only: the reference NAS has an Intel CPU.
- Follow Kesh's release pipeline: build on a version tag, smoke-test the image, then push it to Docker Hub.
- No user documentation on GitHub or Docker Hub yet; that comes with E07.
- Publish pre-release versions (`0.x`) only; do not move the `latest` tag before E07.

### E02: First switch
- Owns CAP-1, CAP-2, CAP-5, CAP-6, CAP-7.
- Delivers intake from one or more inputs, a queue per input, and a web configurator for the inputs, destinations, queues, entries and routes it introduces, with TOML import and export on the same page; documents are triaged in the web UI with a preview. It sets the queue model, the configuration format and the journal that later epics extend.
- Done when a scanned invoice reaches Kesh and Paperless from one choice, copies verified, with inputs, destinations, queues, entries and routes set in the web configurator.
- Moves OKR-1. Needs E01.

Saved for this epic:
- On an empty database, the web UI opens the configurator; the first configuration is set there, without a TOML file.
- An invalid configuration (loop, missing destination, duplicate name) is refused, from the configurator or an import, with each error and its field or line.

### E03: Safe routing
- Owns CAP-2, CAP-3, CAP-4.
- Delivers retention, undo, trash, the fingerprint index, and routes interrupted by a restart reported as incomplete, not resumed (INV-9); adds the retention and fingerprint settings to the configurator. Failed, refused and interrupted routes become incidents in the journal.
- Done when a routing undone from the history puts the document back in its queue, and a dropped duplicate is held.
- Moves OKR-2, OKR-3. Needs E02.

Saved for this epic:
- When a person confirms a held duplicate, the warning is recorded in the journal.
- Undo puts the document back in its queue and removes copies it can; for a destination that already consumed the file, it says so.

### E04: Dynamic queues
- Owns CAP-5, CAP-6.
- Delivers nested queues and option lists read from disk, with the `input` subfolder created when missing; adds option lists and exclusions to the configurator.
- Done when a project created this morning can receive a document this afternoon without a configuration change.
- Moves OKR-1, OKR-3. Needs E02, E03.

Saved for this epic:
- 62 projects today: a selectable list with a search field, recents on top, a refresh button.
- Exclusions: configurable wildcard patterns, no defaults; folders whose name starts with `.` never appear.
- Pointsman may create the configured `input` subfolder, never the project folder itself.

### E05: Configuration
- Owns CAP-7.
- Delivers the completion of the web configurator started in E02: a dry run of a route on a queued document, the history of configuration revisions with rollback, and the removal rules for entries.
- Done when a route is tried on a queued document without effect, an earlier configuration revision is made active again, and an entry holding documents cannot be removed.
- Moves OKR-3, OKR-5. Needs E02, E03, E04.

Saved for this epic:
- An entry can be removed only when its queue or queues are empty; the history keeps past routings readable.

### E06: Users and alerts
- Owns CAP-6 (error page), CAP-8, CAP-9, CAP-10.
- Delivers configurable users with login and two roles, two triagers at once, content-free error emails and digest (INV-14), English and French UI. Real use of Pointsman starts when this epic ships.
- Done when a failed route while nobody watches reaches the administrator by email within the OKR-4 band.
- Moves OKR-1, OKR-4, OKR-5. Needs E03, E05.

Saved for this epic:
- Two triagers working at the same time see different documents.
- One email per incident, not one per scan cycle; the digest frequency is configurable.

### E07: Install for others
- Owns CAP-13.
- Delivers the user documentation once Pointsman is usable: the manual written in LaTeX for quality PDF output (skeleton `docs/manual/` from PR #3, content written here), a README with screenshots, a website, the Docker Hub description, a documented Docker Compose file and an install guide for a Synology NAS.
- Done when an outside person runs Pointsman from the published image and configures three routes, following the documentation alone.
- Moves OKR-5. Needs E01, E05, E06.

Saved for this epic:
- The install guide says to include the `/data` volume — internal store, fingerprint index and configuration revisions — in the NAS backups.
- The guide says Pointsman is not meant for the Internet; remote access goes through the installer's VPN or proxy.

### E08: Agent (v2, parked)
- Parked out of the v1 initiative with CAP-11 until a v2 initiative is created.
- Owns CAP-11.
- Delivers MCP access with one revocable key per agent, OCR as a route action, proposed routes and file names; the agent and the OCR run locally, inside the organization (INV-13).
- Done when an agent proposal is accepted with one keystroke and journaled under the agent's key.
- Moves OKR-3. Needs E03, E06.

### E09: Mailbox (v2, parked)
- Parked out of the v1 initiative with CAP-12 and the OKR-1 Excellent band until a v2 initiative is created.
- Owns CAP-1, CAP-12.
- Delivers a dedicated forward-to mailbox whose attachments enter as documents.
- Done when a forwarded invoice appears in the queue with no manual save.
- Moves OKR-1 (Excellent band). Needs E02, E03.

## Deferred decisions and risks

| OQ | Decision or question | Owner | Needed by |
|---|---|---|---|
| **OQ-1 — Baseline of missing documents** | How many documents are found missing per month today; without it OKR-2's floor cannot be shown to be progress | Administrator | Before the first monthly reading |
| **OQ-2 — Outside tester** | Who is the outside person who installs and configures Pointsman for OKR-5 | Administrator | Before E07 starts |
| **OQ-3 — Configuration format** | Settled 2026-12-11 by the architecture spine, AD-5 and AD-20: the configuration lives in SQLite as whole revisions, set from the web configurator from E02; TOML is the import and export format. Exact keys are settled at E02 refinement | Settled (Winston) | — |
| **OQ-4 — Stable-file detection** | Settled 2026-12-11 by the architecture spine, AD-7: inputs are polled; a file is taken after a quiet period, 60 s by default, set per input; several inputs, each naming its queue | Settled (Winston) | — |
| **OQ-5 — Agents and held duplicates** | Whether an agent may ever confirm a held duplicate, or only a person | Administrator, at v2 inception (E08 parked) | E08 |
| **OQ-6 — Retention for an SME** | Whether legal retention duties change the defaults for a business install | Administrator | E07 |
| **OQ-7 — Access rights on paths** | Whether per-user or per-group access rights on paths (inputs, queues, destinations) are in v1, and which epic owns them | Administrator, with John | Before E06 starts |
| **OQ-8 — Baseline of corrected routings** | OKR-3 has no baseline ("unknown"): who records the current rate of corrected routings, and when | Administrator | Before the first monthly reading |
| **OQ-9 — Reading the measures** | How the OKR measures and the median triage time are read from the journal (a page or an export), and which epic builds it | Administrator, with Sofia | Before the first monthly reading after E06 |
| **OQ-10 — Reuse of the manual** | How the website, README and Docker Hub description reuse the LaTeX manual, since LaTeX produces PDF | Administrator | E07 |
| **OQ-11 — Manual languages** | Whether the manual is published in English only, or also in French like the UI | Administrator | E07 |

Risks to the whole:

| Risk | What is being done |
|---|---|
| Synology Drive reports deletions badly, so a routed file can reappear in an input | Fingerprint index (INV-3); Pointsman polls inputs and compares with its records (AD-7) |
| A mounted destination is missing at routing time | Route refused before the first copy (INV-5); incident and content-free email (E06); the Compose file refuses to start when a shared folder is missing (AD-17) |
| The same paper scanned twice gives two fingerprints | Accepted limit; Paperless, Kesh and the project review catch it downstream |
| Documents and configuration now live in the `/data` volume, so losing it loses pending work and the configuration | Install guide puts the `/data` volume in the NAS backups (E07); a TOML export serves as a readable backup of the configuration (AD-20) |
| v1 is large for one developer | E01 first, then E02 on the real NAS; one linear chain; v2 parked out of the initiative; later items stay out of v1 |
