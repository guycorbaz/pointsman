---
type: initiative
title: "Pointsman v1"
okrs: [OKR-1, OKR-2, OKR-3, OKR-4, OKR-5]
sources:
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
companions:
  - _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md
  - _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md
risk: medium
---

# Pointsman v1

## Description

Pointsman fills the gap between receiving a document and every tool waiting for it: a person picks one entry and Pointsman copies the document to all its destinations, verified, without ever forgetting a copy. It carries out decisions and takes none. Derived from the [initiative PRD](prd-pointsman/prd-pointsman.md).

## Outcome

The administrator and the household's users route every incoming document through Pointsman in one choice, so no document goes missing downstream (OKR-1, OKR-2), and a person outside the household can install and configure it (OKR-5).

## OKRs

Judged by the administrator alone. Objective 1 — Nothing forgotten: OKR-1 to OKR-4. Objective 2 — Usable by others: OKR-5.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Children |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Share of incoming documents routed (delivered and verified) by Pointsman rather than by hand | 0 % | 80 % | 95 % | 100 %, emailed documents included | Journal against the administrator's estimate of documents received; monthly, first 3 months | E02, E04, E06 (E09 parked) |
| OKR-2 | Documents found missing downstream (Kesh reconciliation, project review) per month | "regularly" | ≤ 1 | 0 over 3 months | 0 over 6 months | The administrator's note at each Kesh reconciliation and project review | E02, E03 |
| OKR-3 | Routings undone or corrected, per 100 documents | unknown | ≤ 5 | ≤ 2 | ≤ 1 | Undo and re-route events in the journal; monthly | E03, E04, E05 (E08 parked) |
| OKR-4 | Time from a failed route to the administrator's email | n/a | < 24 h | < 1 h | < 15 min | Journal timestamp against email timestamp; at each incident | E10 |
| OKR-5 | Who installs Pointsman and configures three routes without reading the code | nobody | An outside person, with the administrator's help | An outside person, alone, from the documentation | An SME, alone | Observed once, at the end of v1 | E05, E06, E07 |

Readings start after E06; routings before E06 are real copies but do not count. "Routed" means delivered and verified, never accepted by a consumer.

Counter-metrics: median triage time per document stays ≤ 30 s, computed without the person's identity (guards OKR-1); refused routes stay visible on the error page and never count as success (guards OKR-2).

## Capabilities

| ID | Capability / Workstream | Owning Children | OKRs Moved |
| --- | --- | --- | --- |
| CAP-1 | Intake — take stable files from inputs into the internal store, with their fingerprint | E02 (E09 parked) | OKR-1 |
| CAP-2 | Route execution — run a route all or nothing for what Pointsman may remove, verify copies, release the original; consumer behaviour per destination, partly delivered documents, destination contract | E02, E03 | OKR-2 |
| CAP-3 | Retention and undo — keep originals for the retention period (90 days by default); undo a routing; trash, reserved to the administrator | E03 | OKR-3 |
| CAP-4 | Duplicate guard — hold documents whose fingerprint is in the fingerprint index; minimal guard (E02), index with its retention (E03) | E02, E03 | OKR-2 |
| CAP-5 | Queues and option lists — nested queues; options read from the file system | E02, E04 | OKR-1, OKR-3 |
| CAP-6 | Triage UI — queue view with preview, entries with descriptions, history, error page | E02, E04, E06 | OKR-1, OKR-3 |
| CAP-7 | Configuration — revisions in the database; web configurator with validation and TOML import and export (E02), extended by each epic's settings; dry run, revision history with rollback, removal rules (E05) | E02, E05 | OKR-3, OKR-5 |
| CAP-8 | Access — configurable users, login, two roles, two triagers at once, per-queue access rights, security events | E06 | OKR-1 |
| CAP-9 | Alerts — content-free emails about errors and about new documents to triage, and a digest of pending work; kind and count only, no age | E10 | OKR-4 |
| CAP-10 | Languages — UI in English and French | E06 | OKR-5 |
| CAP-11 | Agent access (v2) — MCP, one key per agent, OCR, proposed routes and file names | parked (E08) | OKR-3 |
| CAP-12 | Mailbox input (v2) — forward-to mailbox as an input | parked (E09) | OKR-1 |
| CAP-13 | Delivery — CI on GitHub, image builds, Docker Hub publication, Docker Compose file, user documentation (LaTeX manual) | E01, E07 | OKR-5 |
| CAP-14 | Snapshot and restore — consistent nightly snapshot of `/data`, written restore procedure, documents not yet routed held after a restore | E02, E07 (manual) | OKR-2 |
| CAP-15 | Records trail — journal export, journal retention no shorter than the retained originals, security events | E03, E06 | OKR-5 |

Epics of v1 (E01 to E07 and E10), in build order (detail and "saved for this epic" notes in the PRD's [Epic map](prd-pointsman/prd-pointsman.md#epic-map)):

| ID | Epic | Done when | Needs |
| --- | --- | --- | --- |
| E01 | Pipeline and skeleton | A version tag produces a published image that starts on the NAS from a Docker Compose file and shows its minimal web page | — |
| E02 | First switch | A scanned invoice reaches Kesh and Paperless from one choice, copies verified, with inputs, destinations, queues, entries and routes set in the web configurator; a file dropped twice is held until a person confirms; a restore from the nightly snapshot holds every document not yet routed | E01 |
| E03 | Safe routing | A routing undone from the history puts the document back in its queue, and a dropped duplicate is held through the fingerprint index | E02 |
| E04 | Dynamic queues | A project created this morning can receive a document this afternoon without a configuration change | E02, E03 |
| E10 | Alerts | A failed route while nobody watches reaches the administrator by email within the OKR-4 band | E03 |
| E05 | Configuration | A route is tried on a queued document without effect, an earlier configuration revision is made active again, and an entry holding documents cannot be removed | E02, E03, E04, E10 |
| E06 | Users and access | Two users log in, each sees and triages only the queues the administrator granted, their logins are recorded as security events, and the journal export carries their routings | E03, E05, E10 |
| E07 | Install for others | An outside person runs Pointsman from the published image and configures three routes, following the documentation alone | E01, E05, E06, E10 |

## Invariants

- **INV-1 — All or nothing:** IF any copy of a route fails, THEN Pointsman shall remove the copies it may remove, keep the document queued, and track copies left downstream.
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

## Done when

- E01 to E07 and E10 are done, each by its own `Done when` check above.
- OKR-1 reads at least Passable (80 %) in a monthly journal reading, with median triage time ≤ 30 s.
- OKR-2 reads at most 1 document found missing in a month, and OKR-3 at most 5 corrected routings per 100 documents.
- OKR-4: every incident in the reading period reached the administrator by email in under 24 h.
- OKR-5: an outside person installs Pointsman and configures three routes, with at most the administrator's help, observed once.
- INV-12: a secret scan of the repository, the published image and the example configuration finds nothing.
- INV-13 and INV-14: a captured error email and digest name no document, and no network traffic leaves the local network apart from the email itself.

## Boundaries

- Non-goal: Pointsman is not an archive; legal retention belongs to the archive downstream, and once a consumer takes a copy, its copy and trail are the record of reference.
- Non-goal: Pointsman does not classify; it carries out a decision taken by a person or an agent.
- Non-goal: routes never evaluate conditions; conditions belong to whoever decides.
- Non-goal: no access from the Internet; remote access is the installer's VPN or proxy.
- Non-goal: no hard-coded names (Kesh, Paperless, Projects, trash) and no default value that assumes one installation.
- Non-goal: no multi-tenant SaaS, no phone app; phone users and anyone outside the local network are not users.
- Non-goal (v2, E08–E09, parked): AI agent over MCP, OCR as a route action, proposed routes and file names, forward-to mailbox input, undo inside Paperless through its API.
- Non-goal (after v2): splitting scanned stacks on Patch T sheets, an automatic decider, per-input entry lists, previews of Office files.
- Touch point: scanners and Synology Drive — write new files into the input `A_traiter`; owner: administrator (NAS).
- Touch point: Kesh import folder, Paperless consume folder, project `input` folders in `Projets actuels`, and any other consumer — receive copies under the destination contract; owners: Kesh, Paperless, administrator, installer.
- Touch point: NAS backup — copies `/data` and its nightly snapshot folder; owner: administrator (NAS).
- Touch point: SMTP mail server — carries error emails and digests; owner: email provider.
- Touch point: GitHub (`guycorbaz/pointsman`) and Docker Hub — source, CI, published images; owner: administrator.
- Touch point: container runtime on the NAS (Docker Compose) — runs the image, holds `/data` (database, configuration revisions, internal store) and the NAS folders under `/nas/` (AD-17); owner: administrator (NAS).
- Touch point: browsers on the local network — the web UI; owner: users.

## References

- prd — _bmad-output/initiative-pointsman-v1/prd-pointsman/prd-pointsman.md, sections Shared nouns and seams (vocabulary to use verbatim), Journeys (UJ-1 to UJ-9), Epic map (saved notes per epic), Deferred decisions and risks

- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections Invariants and decisions (AD-1 to AD-39), Stack, Capability map, Contract index

## Notes

- Open question: OQ-1 — baseline of documents found missing per month today, needed to show OKR-2 progress; owner: administrator; before the first monthly reading.
- Open question: OQ-2 — who is the outside person who installs and configures Pointsman for OKR-5; owner: administrator; before E07 starts.
- Decision (2026-12-11): OQ-3 settled by the architecture spine (AD-5, AD-20): the configuration lives in SQLite as whole revisions, set from the web UI; TOML is the import and export format.
- Decision (2026-12-11): OQ-4 settled by the architecture spine (AD-7): inputs are polled; a file is taken after a quiet period (60 s by default, set per input).
- Open question: OQ-5 — whether an agent may ever confirm a held duplicate, or only a person; owner: administrator, at v2 inception.
- Open question: OQ-6 — whether legal retention duties change the defaults for an SME install; owner: administrator; before E07.
- Decision (2026-12-11): E08 and E09 (v2) leave this initiative; no v2 initiative is created until v2 work starts.
- Parked: E08, CAP-11 — agent access over MCP, local OCR, proposed routes and file names; waits for a v2 initiative.
- Parked: E09, CAP-12 — forward-to mailbox input, and with it the OKR-1 Excellent band (emailed documents included); waits for a v2 initiative.
- Decision (2026-12-11): Pointsman enters real use only once users are configurable (end of E06); routings before that are trials, and OKR readings start after E06.
- Decision (2026-12-11): until E06, the journal records one implicit actor for every routing; the architecture spine fixes it (AD-14).
- Decision (2026-12-11, after the workflow and records reviews): each destination declares its consumer's behaviour (takes the file, keeps it, or unknown); by default Pointsman never deletes a copy without a person's confirmation, and a configuration setting lets the administrator allow deletion where the consumer permits it; a written destination contract states what Pointsman guarantees to any consumer.
- Decision (2026-12-11): INV-1 is restated as all or nothing for what Pointsman may remove; anything left downstream is reported and tracked, and a partially delivered document records its delivered copies.
- Decision (2026-12-11): Pointsman is not an archive; legal retention belongs to the archive downstream, and once a copy is taken the consumer's copy and trail are the record of reference (settles OQ-6).
- Decision (2026-12-11): the default retention of originals becomes 90 days; "routed" means delivered and verified, not accepted; a content-free incident opens when a copy to a consumer that takes files is still present after a configured delay.
- Decision (2026-12-11): a consistent nightly snapshot of `/data` and a written restore procedure move into E02; after a restore, documents not yet routed are held for verification.
- Decision (2026-12-11): routings before E06 are real copies, not trials; a minimal duplicate guard (a fingerprint already seen holds the document until a person confirms) moves into E02.
- Decision (2026-12-11): trashing a document is reserved to the administrator role and asks for confirmation.
- Decision (2026-12-11): per-queue access rights are in v1 (settles OQ-7).
- Decision (2026-12-11): the median triage time is computed without the person's identity; each routing still records its actor.
- Decision (2026-12-11): v1 includes a journal export, a journal retention default at least as long as the retention of originals, and security events in E06 (user created, role changed, logins, opening a retained original).
- Decision (2026-12-11): the v2 agent boundary is fixed now: a proposal is its own noun, an agent never executes, and confirming a held document, undo, resolving an incident and configuring are person-only actions.
- Decision (2026-12-12): the email digest carries no age of waiting documents; INV-14 stays as written and the age shows in the interface only (OQ-18).
- Decision (2026-12-12): E06 is split: E06 keeps users, roles, per-queue rights, security events and the journal export; a new epic E10 takes the alert emails, the digest and OKR-4 (OQ-14, OQ-15). The epic map and `tickets.toml` follow at the next replan.
- Decision (2026-12-12): purge-now of one document (OQ-12), a retention owner per destination (OQ-13) and the `archive` flag (OQ-16) are deferred after v1 and stay open questions.
- Decision (2026-12-12, Sofia's replan): E10 Alerts builds after E06 and before E07, keeping one linear chain E01 → … → E06 → E10 → E07; E07 needs E10 because the install guide documents SMTP. E06 is renamed "Users and access" (folder `epic-users-and-access`) and takes John's proposed Done when.
- Decision (2026-12-11): epics build in one linear chain, E01 to E07; departs from the PRD Needs column because E03 to E06 share the queue model, the configuration schema and the UI. Each epic that adds settings extends the web configurator and its validation in the same change, from E02 on.
- Decision (2026-12-11): the PRD Epic map is authoritative on which epic moves which OKR; the OKR table's Owning Children follow it, and the PRD OKR table must catch up.
- Open question: OQ-8 — OKR-3 has no baseline ("unknown"); who records the current rate of corrected routings, and when? Owner: administrator; before the first monthly reading.
- Open question: OQ-9 — how the OKR measures and the median triage time are read from the journal (a page or an export), and which epic builds it; owner: administrator with Sofia; before the first monthly reading after E06 (architecture spine, deferred decisions).
- Decision (2026-12-11): an install has at least an administrator and users; the administrator configures, users triage.
- Decision (2026-12-11): documents, file names and journal contents never leave the organization running Pointsman.
- Decision (2026-12-11): alert emails and digests carry no detail, only that work is waiting or an error needs handling; resolves the SMTP conflict (CAP-9).
- Decision (2026-12-11): the v2 agent and OCR (CAP-11) run locally, inside the organization; resolves the hosting conflict.
- Assumption: "locally, in principle" admits no configured exception to an outside AI service, by INV-13.
- Decision (2026-12-11): the administrator wants the web configurator from E02 (relayed by Winston, AD-20 amended); E02 configures what it introduces, E03 and E04 add their settings, E05 completes it with dry run, revision history and rollback, and removal rules.
- Decision (2026-12-11): the administrator's household is the first user, but Pointsman must also work in an SME environment; stakes are launch, not personal use, and every epic is judged against both.
- Decision (2026-12-13): until E06 brings roles, any person may discard a waiting document, after a confirmation; it stays recoverable for the retention period (PRD OQ-17).
- Decision (2026-12-13): E03 is refined and split into four stories: undo, discard, problems reported, retention ([epic](tickets/epic-safe-routing/epic-safe-routing.md)).
- Decision (2026-12-24): E10 Alerts is built next, before E05 and E06, after ten days of use of version 0.9.0; until E06 the emails go to one recipient address set in the configuration. The build order becomes E01 → … → E04 → E10 → E05 → E06 → E07; the Epics table above, the Epic map of the PRD and the spine must catch up. Done on 2026-12-24 for the table and the PRD (1.9.0).
- Decision (2026-12-24): E10 also sends an email when new documents wait to be triaged, with a count only (INV-14); this adds to CAP-9, and the PRD must catch up.
