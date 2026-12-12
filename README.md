# Pointsman

*A pointsman is the railway worker who throws the points, sending each train onto its track.*

Pointsman watches an inbox folder and lets you route each incoming file with a single
choice. A route is a configurable list of actions — copy to one or more destination
folders, then remove the source — so one decision can feed several tools at once
(for instance an accounting import folder **and** a document archive).

Planned features:

- **Configurable routes**, declared in one file: actions per route, defaults, and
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

Status: early development. The program imports and exports its configuration
([docs/configuration.md](docs/configuration.md)); it routes no file yet.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
