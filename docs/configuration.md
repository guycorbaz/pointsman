# Configuration

Pointsman keeps its whole configuration in its database, as numbered revisions. A
revision never changes: each change adds a new one, and the highest number is active.
TOML is the exchange format, to import a configuration and to keep a readable copy.

[`examples/pointsman.toml`](../examples/pointsman.toml) is a complete example with
placeholder paths.

## Import and export

The page `/config` does both. While there is no configuration, every page leads there.

- **Import** takes a UTF-8 TOML file of at most 1 MiB, in two steps. *Check file* lists
  every error with its line, or shows what the file holds with its warnings. Nothing is
  stored before *Replace the active configuration*, which replaces the **whole**
  configuration. If another revision became active in between, the import is refused.
- **Export** downloads the active revision, in a canonical form: fixed order, every
  default written out, no comment. Comments of an imported file are not kept. Importing an
  unchanged export changes nothing.

A list of errors stops at 1,000, and says so. An export writes out every
default, so that of a configuration with thousands of objects can exceed 1 MiB, and is then
refused by the import.

### Repair from the command line

As a last resort, when the page cannot be used, the same import runs in the container. It
asks for no confirmation; the running server uses the new revision at once.

```sh
docker exec -i <container> pointsman config import - < pointsman.toml
```

It prints every error with its line, and exits with a non-zero status when the file is
refused.

### Behind a reverse proxy

Pointsman refuses a change sent by a page of another site: it compares the `Origin` of
the request with its `Host`, port included. A reverse proxy must therefore pass the
original `Host` header on, with its port.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `POINTSMAN_DATA` | `/data` | Folder of the database. It must exist and be writable by the user Pointsman runs as; Pointsman never creates it, and does not start without it |
| `POINTSMAN_PORT` | `8080` | Port of the web page |
| `TZ` | UTC | Time zone of the times shown and of the nightly snapshot, for example `Europe/Zurich` |

## File format

The file starts with `schema = 1`. An unknown key is an error, so a typing mistake never
goes unnoticed. Only `schema` is required in the file as a whole.

Rules used below:

- **id**: lowercase letters, digits and single hyphens between them, 1 to 48 characters,
  unique within its kind.
- **label**: one line of 1 to 80 characters. **Description**: one line of 1 to 200. White
  space around them is removed.
- **path**: absolute, without `.`, `..`, repeated or trailing `/`, and outside the data
  folder.

### `[store]`

| Key | Default | Meaning |
| --- | --- | --- |
| `min_free_mb` | `1024` | Free space to keep on the data volume, in MiB, 100 to 1048576. Below it, Pointsman takes no new file |

### `[snapshot]`

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `true` | Write a consistent copy of the data each night |
| `at` | `"02:30"` | Time of the snapshot, `HH:MM`, local time of the container |

### `[[destination]]`

A folder that receives copies. Pointsman never creates it.

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | the id | Name shown |
| `path` | required | The folder. Two destinations cannot share one |
| `consumer` | `"unknown"` | What the receiving application does with files here: `"takes"` them away, `"keeps"` them, or `"unknown"` |
| `allow_delete` | `false` | Pointsman may remove its own unchanged copies here without asking, after a failed routing |
| `on_name_taken` | `"suffix"` | When another file has the same name: `"suffix"` adds a number, `"refuse"` fails the routing. Pointsman never overwrites a file |
| `marker` | none | Relative path of a file that must exist before a copy: it shows that the share is mounted |
| `marker_in_parent` | `false` | Look for the marker in the folder above `path` |
| `staging` | none | Folder where copies are written before they move to `path`. It must exist under the same mount as `path`; best beside it, not inside |

Advanced settings:

| Key | Default | Meaning |
| --- | --- | --- |
| `watches_subfolders` | `false` | The receiving application also looks into subfolders; a `staging` folder inside `path` is then refused |
| `file_mode` | unset | Mode of each copy, 3 or 4 octal digits such as `"0664"`, with read and write for the owner |
| `file_group` | unset | Numeric group of each copy, 0 to 4294967294; the container must be a member |
| `copy_timeout` | `300` | Longest duration of one file operation, in seconds, 10 to 3600 |

A file that Pointsman deletes is gone: the recycle bin of a NAS usually catches only the
deletions made over the network.

### `[[queue]]`

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | required | Name shown |

### `[[input]]`

A folder Pointsman takes files from.

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | the id | Name shown |
| `path` | required | The folder. It cannot be, hold or lie inside another input, a destination or a staging folder |
| `queue` | required | Queue the documents enter |
| `scan_interval` | `10` | Seconds between two looks at the folder, 2 to 3600 |
| `quiet_period` | `60` | Seconds a file must stay unchanged before it is taken, 5 to 86400 |
| `check_complete` | `true` | Take a PDF or JPEG file only when it ends as a complete one |
| `reappear_days` | `7` | Days during which an identical file that comes back is deleted again, 0 to 90; 0 turns this off |
| `ignore` | `[]` | Patterns of file names to leave alone, such as `"*.tmp"`, each of 1 to 200 characters |

### `[[entry]]`

A choice offered in a queue, in the order of the file.

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `queue` | required | Queue that offers it |
| `label` | required | Name shown, unique within the queue |
| `description` | required | One line shown under the label |
| `route` | required | What happens to the document, see below |

A route is a list of steps: one or more `{ copy = "<destination id>" }`, each destination
at most once, then `{ release = true }`, which ends it.

```toml
route = [
  { copy = "accounting-import" },
  { copy = "archive-consume" },
  { release = true },
]
```

## Warnings

A warning never prevents an import.

| Code | Meaning |
| --- | --- |
| `path.missing_now` | An input, destination or staging folder does not exist now |
| `staging.other_mount` | The staging folder is under another mount than its destination, where a finished copy cannot be moved: mount one parent folder that holds both |
| `staging.inside_destination` | The staging folder lies inside its destination, where the receiving application might see unfinished copies |
| `allow_delete.not_takes` | `allow_delete` is on where files are not known to be taken away |
