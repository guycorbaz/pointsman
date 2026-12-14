# Pointsman

*A pointsman is the railway worker who throws the points, sending each train onto its track.*

Pointsman watches an inbox folder and lets you route each incoming file with a single
choice. A route is a configurable list of actions — copy to one or more destination
folders, then remove the source — so one decision can feed several tools at once
(for instance an accounting import folder **and** a document archive).

**[Read the user manual (PDF)](https://github.com/guycorbaz/pointsman/releases/download/v0.9.0/pointsman-manual-0.9.0.pdf)**,
in English: installation, configuration, daily use, administration and troubleshooting.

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
- **Backup and retention.** Each night Pointsman writes a consistent snapshot of its data, for
  your own backup to copy. It can then delete originals past the period that you set; this is
  off at first.
- **Two languages.** The pages are in English and in French, with help for each setting.

Pointsman is configured in the browser or with a TOML file, and runs as a Docker container:
`gcorbaz/pointsman` on Docker Hub.

Planned: login and rights per person, alerts by email, a trial run of a route. Later, an MCP
server through which an AI agent may propose routes.

Status: early development, in use. There is **no login yet**: whoever reaches the page can do
everything. Keep it on a network that you trust.

## Documentation

- The [user manual (PDF)](https://github.com/guycorbaz/pointsman/releases/download/v0.9.0/pointsman-manual-0.9.0.pdf).
  Each [release](https://github.com/guycorbaz/pointsman/releases) has its own PDF from 0.6.0 on;
  the [sources](docs/manual/README.md) are in LaTeX.
- Reference: [configuration](docs/configuration.md),
  [destination contract](docs/destination-contract.md),
  [backup and restore](docs/backup-and-restore.md), [journal](docs/journal.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
