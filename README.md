# Pointsman

*A pointsman is the railway worker who throws the points, sending each train onto its track.*

Pointsman watches an inbox folder and lets you route each incoming file with a single
choice. A route is a configurable list of actions — copy to one or more destination
folders, then remove the source — so one decision can feed several tools at once
(for instance an accounting import folder **and** a document archive).

Planned features:

- **Configurable routes**, set in the browser or in one file: actions per route, defaults, and
  optional second-stage choices (e.g. *which project?*) whose options are read from the
  filesystem at display time.
- **Queues**: a first triage queue, and deferred queues for routes that need a second
  choice.
- **No duplicates**: every routed file is fingerprinted; the same file is never routed
  twice.
- **Journal**: who routed what, where, and when — human, rule or agent — with
  rotation.
- **Web UI**, packaged as a Docker container.
- **MCP server** (later): an AI agent may propose routes, and — only for routes the
  configuration allows — execute them.

Status: early development. The program is configured in the browser or with
a TOML file ([docs/configuration.md](docs/configuration.md)); each setting has its own help on the
page. Pointsman takes the files of its input folders into
queues, and shows each document with a preview. A document whose content was taken before is
held, with a link to the earlier one. Choosing an entry copies the document to every
destination of its route: each copy is verified before it gets its name, no file is ever
overwritten, and a routing that fails can be finished later without a second delivery.
An entry may open another queue instead, for a second choice; the document can be sent back.
A document dropped by mistake can be discarded, and taken back later.
A wrong routing can be undone from the history; a copy that stays with a receiving
application is followed as an incident until somebody settles it.
[docs/destination-contract.md](docs/destination-contract.md) says what the receiving
applications can rely on, and what to check first. The original stays in Pointsman's data
folder.

Each night Pointsman writes a consistent snapshot of its data, for your own backup to copy:
[docs/backup-and-restore.md](docs/backup-and-restore.md) says how, and how to restore it.

## Documentation

- The [user manual](docs/manual/README.md), in LaTeX: daily use, installation, configuration,
  administration and troubleshooting. Its PDF is attached to each release from 0.6.0 on.
- Reference: [configuration](docs/configuration.md),
  [destination contract](docs/destination-contract.md),
  [backup and restore](docs/backup-and-restore.md), [journal](docs/journal.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
