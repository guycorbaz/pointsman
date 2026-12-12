---
id: 2
type: story
title: "A scanned file waits in its queue with a preview"
parent: epic-first-switch
covers: [E02-REQ-17, E02-REQ-19, E02-REQ-22, E02-REQ-23, E02-REQ-24, E02-REQ-25, E02-REQ-26, E02-REQ-27, E02-REQ-28, E02-REQ-29, E02-REQ-30, E02-REQ-31, E02-REQ-32, E02-REQ-33, E02-REQ-34, E02-REQ-35, E02-REQ-36, E02-REQ-37, E02-REQ-39, E02-REQ-40, E02-REQ-64, E02-REQ-65, E02-REQ-69, E02-REQ-70, E02-REQ-71, E02-REQ-76, E02-REQ-99, E02-REQ-104, E02-REQ-105, E02-REQ-106, E02-REQ-107, E02-REQ-108, E02-REQ-112, E02-REQ-113, E02-REQ-115, E02-REQ-121, E02-REQ-127, E02-REQ-131]
okrs: [OKR-1]
invariants: [INV-4, INV-7, INV-13]
context:
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
  - _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html
after: [4]
refined: true
hitl: true
risk: medium
---

# A scanned file waits in its queue with a preview

## Description

A stable, complete file dropped in an input becomes a document in its queue; Pointsman reads its store copy back before it deletes the source. The triage page shows the oldest document first, with its preview and the queue's entries, and the overview shows each queue's count and oldest age, files not taken by reason, and free space. Choosing an entry arrives with S3. The administrator checks the story on the NAS with a real scan.

## Requirements

**Intake**

- **E02-REQ-22 — Polled inputs:** WHILE an input is configured, Pointsman shall list the input once per scan interval of that input.
- **E02-REQ-23 — Stable files:** Pointsman shall take a file only after its size and modification time stay unchanged for the input's quiet period across two or more scans.
- **E02-REQ-115 — Empty files:** Pointsman shall not take a file of zero bytes.
- **E02-REQ-24 — Ignored names:** Pointsman shall skip each file whose name starts with `.` or `~$`, or matches an ignore pattern of its input.
- **E02-REQ-25 — Top level only:** Pointsman shall take only files at the top level of an input folder.
- **E02-REQ-76 — Unreadable names:** IF a file name in an input is not valid UTF-8, THEN Pointsman shall skip the file.
- **E02-REQ-76 — Input in error:** IF a file name in an input is not valid UTF-8, THEN Pointsman shall show the input in error.
- **E02-REQ-99 — Possibly incomplete:** IF a stable PDF or JPEG file fails the end-of-file check of its type, THEN Pointsman shall leave it in the input as possibly incomplete.
- **E02-REQ-26 — Into its queue:** WHEN Pointsman takes a file, Pointsman shall place the new document in the queue that the file's input names.
- **E02-REQ-27 — Changed while taken:** IF the source file changes during intake, THEN Pointsman shall discard the internal store copy.
- **E02-REQ-27 — New quiet period:** IF the source file changes during intake, THEN Pointsman shall wait for a new quiet period before taking it.
- **E02-REQ-104 — Store copy read back:** Pointsman shall compare the internal store copy with the fingerprint before it deletes the source.
- **E02-REQ-28 — Source deleted last:** Pointsman shall delete a source file only after the document and its fingerprint are committed in the internal store.
- **E02-REQ-29 — No double intake:** IF a source file matches a document by path, size, modification time and fingerprint, THEN Pointsman shall delete the source without creating a document.
- **E02-REQ-30 — Undeletable source:** IF Pointsman cannot delete a taken source file, THEN Pointsman shall show the input error to the administrator.
- **E02-REQ-31 — Unavailable input:** IF an input folder is missing or unreadable, THEN Pointsman shall show the input as unavailable.
- **E02-REQ-31 — Other inputs go on:** IF an input folder is missing or unreadable, THEN Pointsman shall keep scanning the other inputs.
- **E02-REQ-107 — Free-space floor:** IF free space on the data volume falls below the configured floor, THEN Pointsman shall take no file.
- **E02-REQ-107 — Intake paused shown:** IF free space on the data volume falls below the configured floor, THEN Pointsman shall show intake as paused.
- **E02-REQ-127 — Floor default:** Pointsman shall use a free-space floor of 1 GiB on the data volume unless the administrator sets another.
- **E02-REQ-19 — No intake on an invalid revision:** IF the active revision is invalid, THEN Pointsman shall take no file until a valid revision is active.
- **E02-REQ-65 (OKR-1) — Documents taken:** WHEN Pointsman takes a file, Pointsman shall record a document-taken event with the input, original file name and time.

**Queue view**

- **E02-REQ-32 — Queue counts:** The web UI shall show each queue with the number of documents it holds.
- **E02-REQ-33 — Oldest first:** WHEN a person opens a queue, the web UI shall show the oldest unclaimed document first.
- **E02-REQ-35 — Empty queue:** WHILE a queue holds no document, the web UI shall state that the queue is empty.
- **E02-REQ-34 — Claim:** WHEN a person opens a document, Pointsman shall claim the document for that actor for five minutes.
- **E02-REQ-34 — Claim renewed:** WHILE the document's page stays open, Pointsman shall renew the claim.
- **E02-REQ-70 — Skip:** WHEN a person skips a document, Pointsman shall release the claim.
- **E02-REQ-70 — Next document:** WHEN a person skips a document, the web UI shall show the next unclaimed document of the queue.
- **E02-REQ-71 — Any document:** The web UI shall let a person open any document of a queue from a list of the queue's documents.
- **E02-REQ-37 — Preview:** WHEN a person opens a PDF, JPEG, PNG, GIF or WebP document, the web UI shall show its preview beside the queue's entries.
- **E02-REQ-36 — No preview:** IF a document's type has no preview, THEN the web UI shall state that no preview exists for that type.
- **E02-REQ-121 — Unreadable stored file:** IF the stored file of a queued document cannot be read, THEN the web UI shall state it in place of the preview.
- **E02-REQ-69 — Open or download:** The web UI shall offer each document's file in a new tab, or as a download for types outside the preview allow-list.
- **E02-REQ-40 — Entries as written:** The web UI shall show each entry of a queue with its label and description exactly as the configuration writes them.
- **E02-REQ-39 — No default choice:** Pointsman shall apply no default entry and no time limit to a queued document.
- **E02-REQ-64 — Local resources only:** The web UI shall load no resource from outside the organization's network, previews included.

**Overview**

- **E02-REQ-105 — Files not taken:** The web UI shall show, per input, the number of files present but not taken, by reason.
- **E02-REQ-106 — Oldest waiting:** The web UI shall show, per queue, the age of the oldest waiting document.

**Configuration, logs and documentation**

- **E02-REQ-17 — Queue with documents kept:** IF a revision removes a queue holding documents, THEN Pointsman shall refuse the revision.
- **E02-REQ-112 — Logs without names:** Pointsman's logs shall identify documents by id only, never by file name, path or content.
- **E02-REQ-113 — Log size capped:** The published Compose file shall cap the size of the container's logs.
- **E02-REQ-131 — Journal kept:** Pointsman shall delete no journal event younger than 365 days.
- **E02-REQ-108 — Campaign advice:** The documentation shall advise a separate input and queue for each archive campaign.

## Invariants & Boundaries

- Binding invariants: `INV-4` (when in doubt, nothing), `INV-7` (stable files only), `INV-13` (data stays inside)
- Must not change: no routing; choosing an entry, copies and the journal of routings belong to S3. Entries are shown, not yet actionable.
- Must not change: no duplicate hold (S5), no snapshot (S6), no browser forms (S1).
- Must not change: the configuration core S4 built; S2 adds migration 0002 only.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-23, 26, 104, 28, 65 | On the NAS, scan a PDF into the input | After the quiet period the document appears in its queue; the source is gone; the journal has a document-taken event | NAS, browser, SQLite |
| E02-REQ-23 | File grown every 20 s for two minutes | Not taken until it stops growing for the quiet period | Automated test |
| E02-REQ-27 | Source changed between store copy and commit | Store copy discarded; taken after a new quiet period | Automated fault test |
| E02-REQ-28, 104 | Kill between copy and commit; store copy corrupted before delete | Source still present in both cases; no document created from a bad copy | Automated fault tests |
| E02-REQ-29 | Restart after commit but before the source delete | Source deleted; no second document | Automated fault test |
| E02-REQ-115, 24, 25, 76, 99 | Empty file, `.hidden`, `~$lock`, file in a subfolder, non-UTF-8 name, PDF without `%%EOF` | None taken; overview counts each by reason; input in error for the bad name | Automated tests, browser |
| E02-REQ-30, 31 | Read-only source folder; input folder removed | Input error shown; unavailable input shown and other inputs still scanned | Automated tests, browser |
| E02-REQ-107, 127 | Free space set below the floor in a test | No file taken; overview shows intake paused | Automated test, browser |
| E02-REQ-19 | Invalid active revision | No file taken | Automated test |
| E02-REQ-33, 35, 71 | Queue with three documents; empty queue | Oldest shown first; list opens any; empty queue says so | Browser |
| E02-REQ-34, 70 | Open a document, wait six minutes with the page open; then skip | Claim still held (renewed every 60 s); skip releases it and shows the next unclaimed document | Browser, SQLite |
| E02-REQ-37, 36, 121, 69 | PDF, PNG, DOCX, document whose stored file is removed | Preview; "no preview" with download; "cannot be read" message | Browser |
| E02-REQ-40, 39 | Queue with two entries | Labels and descriptions as configured; nothing preselected; no timeout | Browser |
| E02-REQ-105, 106, 32 | Overview with waiting documents and skipped files | Counts, oldest age per queue, not-taken counts by reason | Browser |
| E02-REQ-64 | Queue view with the network panel open | Every request goes to the container | Browser developer tools |
| E02-REQ-17 | Import a revision without a queue that holds a document | Refused; the queue and its document count listed | Browser |
| E02-REQ-112 | Logs after a day of intake | Document ids only, no file name or path | `docker logs` and grep |
| E02-REQ-113 | Read the Compose file | Log driver options cap size and file count | Review |
| E02-REQ-131 | Journal pruning job (if any) | Keeps events younger than 365 days | Automated test |
| E02-REQ-108 | Read `docs/configuration.md` | Advice on a separate input and queue per archive campaign | Review |

Verify: On the NAS, scan a PDF into the input: after the quiet period it waits in its queue with a preview and the source is gone; drop an empty file, a hidden file and a truncated PDF: none is taken and the overview counts each by reason; the logs show document ids only.

## References

- parent — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/epic-first-switch.md, sections Requirements, Notes
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/arch-epic-first-switch.md, sections Story seam contracts (S2), Data schema and migrations (0002), AD-26, AD-30, AD-32, AD-33
- architecture — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/arch-epic-first-switch/contract.yaml, sections `web.routes` (story S2), input status, intake settings
- architecture — _bmad-output/initiative-pointsman-v1/arch-spine-pointsman/arch-spine-pointsman.md, sections AD-7, AD-8, AD-15, AD-17
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#queue-view
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/EXPERIENCE.md#queue-overview
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/DESIGN.md
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/queue-view.html
- design — _bmad-output/initiative-pointsman-v1/tickets/epic-first-switch/ux-epic-first-switch/mockups/review-states.html, overview states

## Notes

- Person step: the administrator deploys the build on the NAS, scans one real or test document into the input, and checks it waits in its queue with a preview.
- Real documents start entering Pointsman here; until S3 they wait in their queue and are not routed. The nightly snapshot arrives with S6, before the first routing.
- Risk medium: a fault in intake could delete a source before its store copy is safe; the read-back and fault tests guard it.
- Decision (2026-12-12): the administrator approves this story, with risk medium.
