# Pointsman

*A pointsman is the railway worker who throws the points, sending each train onto its track.*

Pointsman watches an inbox folder and lets you route each incoming file with a single
choice. A route is a configurable list of actions — copy to one or more destination
folders, then remove the source — so one decision can feed several tools at once
(for instance an accounting import folder **and** a document archive).

![A queue of Pointsman: the preview of a document on the left, the entries to choose from on the right](docs/manual/images/queue.png)

**[Website](https://guycorbaz.github.io/pointsman/)** ·
**[User manual (PDF)](https://github.com/guycorbaz/pointsman/releases/download/v0.10.0/pointsman-manual-0.10.0.pdf)** ·
**[Docker Hub](https://hub.docker.com/r/gcorbaz/pointsman)** ·
**[Releases](https://github.com/guycorbaz/pointsman/releases)**

## Why

Scanned letters, invoices and downloads land in one folder. Each of them belongs somewhere
else: the import folder of an accounting tool, an archive, the folder of a project. Sorting
them by hand is slow, and a file dragged to the wrong place, or dragged twice, is found late.

Pointsman shows each document, asks one question, and does the copies itself. It checks every
copy, never overwrites a file, holds a document that it has seen before, and keeps the
original until you decide otherwise. It runs on your own machine or NAS, and your documents
never leave it.

## What it does

- **Queues and entries.** Pointsman takes the files of its input folders into queues and shows
  each document with a preview. Choosing an entry copies the document to every destination of
  its route. An entry may open another queue instead, for a second choice.
- **Folders chosen from the disk.** A destination may hold one folder per project or client.
  The person then picks the folder for each document, among those that exist at that moment.
- **Verified copies.** Each copy is verified before it gets its name, and no file is ever
  overwritten. A routing that fails can be finished later without a second delivery.
- **No silent duplicates.** A document whose content was taken before is held until a person
  confirms.
- **Nothing is final.** A wrong routing can be undone from the history, and a discarded
  document can come back.
- **Problems are reported.** Failed routings, copies that stay with a receiving application and
  copies that nobody took in time wait on one page until somebody settles them.
- **Alerts by email.** Pointsman can send an email when a route fails or when new documents
  wait, and a digest on the days that you choose. An email tells a kind and a count, and never
  names a document.
- **Backup and retention.** Each night Pointsman writes a consistent snapshot of its data, for
  your own backup to copy. It can then delete originals past the period that you set; this is
  off at first.
- **Two languages.** The pages are in English and in French, with help for each setting.

## A look at it

**Choosing the folder of a project.** When a destination holds one folder per project, the
person searches or picks it for each document.

![The entry "Into a project", with a search field and the list of the folders of the destination](docs/manual/images/folders.png)

**Undoing a routing.** Pointsman tells what happens to each copy before it changes anything.

![The page that undoes a routing: one copy was already taken, the other can be left or removed](docs/manual/images/undo.png)

**What went wrong, on one page.** Each line says what to do, and closes by itself when
Pointsman sees that the matter is over.

![The incidents page, with a copy that needs a correction and a copy that nobody took in time](docs/manual/images/incidents.png)

## Install

Pointsman runs as a Docker container, `gcorbaz/pointsman` on Docker Hub.

1. Copy [`compose.yaml`](compose.yaml) and [`.env.example`](.env.example) into a folder.
2. Rename `.env.example` to `.env` and fill it in: the version, the account that owns the
   folders, the data folder and the shared folder with your documents.
3. Start the container with `docker compose up -d`.
4. Open `http://<server>:8080` in a browser, and configure the inputs, the destinations and
   the entries there, or import a TOML file such as [`examples/pointsman.toml`](examples/pointsman.toml).

The user manual explains each step.

## Status

Early development, in use. There is **no login yet**: whoever reaches the page can do
everything. Keep it on a network that you trust.

Planned: login and rights per person, a trial run of a route. Later, an MCP server through
which an AI agent may propose routes.

## Documentation

- The [user manual (PDF)](https://github.com/guycorbaz/pointsman/releases/download/v0.10.0/pointsman-manual-0.10.0.pdf),
  in English: installation, configuration, daily use, administration and troubleshooting.
  Each [release](https://github.com/guycorbaz/pointsman/releases) has its own PDF from 0.6.0 on;
  the [sources](docs/manual/README.md) are in LaTeX.
- Reference: [configuration](docs/configuration.md),
  [destination contract](docs/destination-contract.md),
  [backup and restore](docs/backup-and-restore.md), [journal](docs/journal.md).
- To build and run Pointsman from the sources, see [`AGENTS.md`](AGENTS.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
