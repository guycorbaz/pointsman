# Configuration

Pointsman keeps its whole configuration in its database, as numbered revisions. A
revision never changes: each change adds a new one, and the highest number is active.

There are two ways to change it, with the same rules, errors and warnings:

- **the forms of the page `/config`**, one object at a time;
- **the import of a TOML file**, which replaces everything at once.

[`examples/pointsman.toml`](../examples/pointsman.toml) is a complete example with
placeholder paths.

## In the browser

While there is no configuration, every page leads to `/config`, which lists what to add, in
this order: a destination, a queue, an input, and an entry with its route. It marks the one to
add next. Afterwards the same page lists every object, with a form for each and one for the
settings. It also shows the path of a document: input, queue, entry, destinations.

**Help.** The button *?* beside each setting says what the setting does, when to change it, and
which value is safe when in doubt. Close the help with its button *Close*, with the *?* again,
with the Escape key, or with a click elsewhere. It changes nothing in the form. The form of a
destination also describes three typical situations, with the settings that suit each one: the
application takes the files away, the folder keeps the files, or the behaviour is not known.

- Each save adds a revision that changes that object only. A save with an error changes
  nothing, and the form keeps what was typed.
- If another revision became active since the form was opened, the save is refused.
  *Reload* shows the current values.
- An **id** is chosen once. The form proposes one from the label; it cannot change after
  the first save.
- An object that another one uses cannot be removed, nor can a queue that still holds
  documents.
- The arrows of an entry change the order in which its queue offers it.

The forms work without JavaScript. When the active configuration has errors, for example
after an update of Pointsman, the forms are not available: the page lists the errors, and an
import repairs them.

## Import and export

TOML is the exchange format, to import a configuration and to keep a readable copy. The page
`/config` does both.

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

As a last resort, when the page cannot be used, the same import runs in the container. The
running server uses the new revision at once.

```sh
docker exec -i <container> pointsman config import - < pointsman.toml
```

It prints every error with its line, and exits with a non-zero status when the file is
refused.

It asks no question, with one exception. A file that turns the
[nightly deletions](#how-long-things-are-kept) on, or shortens a period while they are on, is
refused: the command tells how many originals the next night would delete. To confirm, run it
again with an option:

```sh
docker exec -i <container> pointsman config import --confirm-purge - < pointsman.toml
```

### Behind a reverse proxy

Pointsman refuses a change sent by a page of another site: it compares the `Origin` of
the request with its `Host`, port included. A reverse proxy must therefore pass the
original `Host` header on, with its port.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `POINTSMAN_DATA` | `/data` | Folder of the database and of the documents in the queues. It must exist and be writable by the user Pointsman runs as; Pointsman never creates it, and does not start without it |
| `POINTSMAN_PORT` | `8080` | Port of the web page |
| `TZ` | UTC | Time zone of the times shown, of the nightly snapshot and of the nightly deletions, for example `Europe/Zurich` |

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
| `min_free_mb` | `1024` | Free space to keep on the data volume, in MiB, 100 to 1048576. Below it, Pointsman takes no new file and writes no snapshot |
| `purge` | `false` | Delete each night what was kept long enough. Without it, Pointsman keeps everything, whatever the three periods |
| `retention_days` | `90` | For how many days the original of a routed or discarded document is kept, 7 to 36500 |
| `fingerprint_days` | `365` | For how many days after its last routing or discard the same content is held when it comes again, 7 to 36500. It must be longer than `retention_days` |

[How long things are kept](#how-long-things-are-kept) explains the last three.

### `[snapshot]`

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `true` | Write a consistent copy of the data each night |
| `at` | `"02:30"` | Time of the snapshot, `HH:MM`, local time of the container |

A change applies at once. When the clocks skip this time, the snapshot is written as much
later; when they repeat it, only once. [Backup and restore](backup-and-restore.md) says what
your own backup must copy, and how to come back from a snapshot.

The nightly deletions start right after the snapshot. They also run when `enabled` is `false`,
at the time that `at` gives, and when the snapshot was skipped or failed.

### `[journal]`

| Key | Default | Meaning |
| --- | --- | --- |
| `retention_days` | `365` | For how many days the [journal](journal.md) and the history are kept, 7 to 36500, and at least as long as the `retention_days` of `[store]`. It counts only with `purge` |

### `address`

A key at the top of the file, before the first table. Without it, the emails hold no link.

| Key | Default | Meaning |
| --- | --- | --- |
| `address` | none | The address under which people open Pointsman in a browser, for example `"https://pointsman.example.org"`. It starts with `http://` or `https://` and names a host, in at most 200 characters, without a space, a question mark or a hash |

With it, the email about an incident links to the incidents page, and a test email to the
overview. A link names no document and no incident. The address must hold no user name and no
password, because every email shows it. Leave it out if the address itself should stay inside
your network.

### `[smtp]`

The mail server that takes the emails of Pointsman. It is the only server that Pointsman
ever connects to. Without this table, Pointsman sends no email.

| Key | Default | Meaning |
| --- | --- | --- |
| `host` | required | Name or IP address of the mail server, alone: no port and no slash |
| `port` | `587` | Port on which the server takes emails from programs, 1 to 65535 |
| `security` | `"starttls"` | `starttls`: the connection starts in clear and is encrypted before Pointsman sends a name, a password or an email. `tls`: it is encrypted from the first byte, usually on port 465 |
| `user` | none | Name of the account that signs in. Leave it out when the server asks for no sign-in |
| `sender` | required | The address that shows as the sender of every email. Many servers accept only the address of the account that signs in |
| `recipient` | required | The one address that receives every email |

- **Always encrypted.** There is no value of `security` without encryption. When the server
  offers none, Pointsman sends nothing.
- **The certificate is always checked**, against the authorities that the system knows. No
  setting trusts another certificate: a server with a certificate that it signed itself is
  refused.
- **The password is not in the configuration.** You set, replace or remove it under the
  settings form of the page, and no page shows it afterwards. No export, no revision and no
  journal event holds it. It lies in the database, unencrypted, and therefore also in the
  nightly [snapshot](backup-and-restore.md#what-your-backup-must-do). After an import on another
  Pointsman, set it again there.
- **A test email** can be sent from the same page, with the saved settings. The page then
  tells whether the mail server accepted it, or why not. A test email that fails opens no
  incident.
- When you remove this table, the emails that still wait are dropped. They are not sent when
  you add it again.

### `[alerts]`

| Key | Default | Meaning |
| --- | --- | --- |
| `kinds` | `["route_not_completed", "undo_incomplete", "snapshot_failed", "copy_not_taken"]` | The kinds of incident that send an email. The other kinds are `correction_needed`, `routing_overdue` and `purge_failed`. An empty list sends none |
| `language` | `"en"` | Language of the emails, `en` or `fr`. The pages follow each browser; an email has none to follow |
| `arrival` | `true` | Whether Pointsman sends an email when new documents arrive. The documents that arrive while it is `false` are never announced, also after it is `true` again |
| `arrival_pause` | `60` | The least time between two emails about new documents, in minutes, from 1 to 10080, which is one week. The documents that arrive during the pause are announced together at its end |
| `digest_days` | `["mon", "thu"]` | The days of the week on which Pointsman sends the digest, among `mon`, `tue`, `wed`, `thu`, `fri`, `sat` and `sun`. Their order means nothing. An empty list sends no digest |
| `digest_at` | `"07:00"` | Time of the digest on each of these days, written `HH:MM`, in the local time of the container, as `at` in `[snapshot]` |

The table is written in an export only when it differs from these defaults, and each of
`arrival`, `arrival_pause`, `digest_days` and `digest_at` only when it differs from its own
default.

[Emails about incidents](#emails-about-incidents),
[Emails about new documents](#emails-about-new-documents) and [The digest](#the-digest) tell
when an email leaves.

### `[[destination]]`

A folder that receives copies. Pointsman never creates it. It may also hold folders from
which a person chooses one for each document, see
[A folder chosen for each document](#a-folder-chosen-for-each-document).

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | the id | Name shown |
| `path` | required | The folder. Two destinations cannot share one |
| `consumer` | `"unknown"` | What the receiving application does with files here: `"takes"` them away, `"keeps"` them, or `"unknown"`. It decides the order of the copies, `"takes"` first, and the words of the reports |
| `allow_delete` | `false` | Pointsman may remove its own unchanged copies here without asking, after a failed routing, or when a routing is undone or a document discarded |
| `on_name_taken` | `"suffix"` | When another file has the same name: `"suffix"` adds a number, `"refuse"` fails the routing. Pointsman never overwrites a file |
| `marker` | none | Relative path of a file that must exist before a copy: it shows that the share is mounted. Use one for each folder on a network share |
| `marker_in_parent` | `false` | Look for the marker in the folder above `path`. Best when the application picks up or removes files that it does not know; that folder must be on the same share. When the share is mounted exactly at `path`, mount the folder above it instead, or use a subfolder of the share as `path` |
| `staging` | none | Folder where copies are written before they move to `path`. It must exist under the same mount as `path`; best beside it, not inside. Needed when the application reads files whose name starts with a dot, or cannot ignore unfinished files |

Advanced settings:

| Key | Default | Meaning |
| --- | --- | --- |
| `choose_folder` | `false` | A person chooses one of the folders directly inside `path` for each document, and the copy goes there. A route can have only one such destination (`route.choose_folder_repeated`) |
| `subfolder` | none | Only with `choose_folder`: the copy goes into this folder of the chosen one. One plain name, without `/` and without a dot at the start. Pointsman creates it when it is missing |
| `exclude` | `[]` | Only with `choose_folder`: patterns of folder names that nobody can choose, such as `"@eaDir"` or `"archive*"`, each of 1 to 200 characters |
| `watches_subfolders` | `false` | The receiving application also looks into subfolders; a `staging` folder inside `path` is then refused. It changes nothing else |
| `file_mode` | unset | Mode of each copy, 3 or 4 octal digits such as `"0664"`, with read and write for the owner. Unset, a copy gets the usual permissions of new files. Whether the application can remove a copy depends on the rights of the folder |
| `file_group` | unset | Numeric group of each copy, 0 to 4294967294; the container must be a member |
| `copy_timeout` | `300` | Longest duration of one file operation, in seconds, 10 to 3600 |
| `expect_taken_within` | unset | Minutes after which a copy that is still here opens an incident, 1 to 43200; 1440 is one day. Only where `consumer = "takes"`, and only with a `marker`. Unset, Pointsman expects nothing. See [What waits for a person](#what-waits-for-a-person) |

`copy_timeout` counts once for the writing and the check of a copy, and once more for giving
it its name. A copy that takes longer is abandoned, and the routing fails.

A file that Pointsman deletes is gone: the recycle bin of a NAS usually catches only the
deletions made over the network.

#### A folder chosen for each document

With `choose_folder`, one destination and one entry serve every project, client or year that has
a folder of its own:

```toml
[[destination]]
id = "projects"
label = "Projects"
path = "/nas/projects"
marker = ".mounted"
choose_folder = true
subfolder = "incoming"
exclude = ["@eaDir", "archive*"]
```

- **The list is read from the disk each time that a person opens it.** A folder that somebody
  creates there can be chosen at once, without a change of the configuration. The list has the
  folders directly inside `path`. It never shows links, names that start with a dot, and names
  that are not valid UTF-8. `exclude` hides others, such as the folder `@eaDir` that some file
  servers create, or a recycle bin. A `staging` folder inside `path` is never shown, nor the
  folder that holds it.
- **Nothing else may lie there.** The folder of another destination, and the `staging` folder of
  another destination, can be neither inside `path` nor around it
  (`path.choose_folder_overlap`): one file would count as two copies.
- **Pointsman never creates, renames or deletes a folder of that list.** It looks at the disk again
  before it writes: when the chosen folder was removed or renamed meanwhile, the routing is
  refused and nothing is copied.
- **It creates the `subfolder`, and nothing else**, when it is missing in the chosen folder and the
  copy is about to be written. The new folder gets the `file_group`, and the `file_mode` with the
  right to enter wherever there is the right to read: `"0664"` gives a folder of mode `0775`.
  Without these settings, it gets the usual rights of a new folder. One that exists stays as it is.
  Pointsman never deletes it, also when the copy fails or is undone.
- `marker` is looked for in `path`, not in the chosen folder. Use one: without it, a chosen folder
  that was deleted cannot be told from a share that is not mounted. An undo is then refused
  (`folder_missing`) until the folder is back, and an empty list says that the share may not be
  mounted. When somebody renamed or deleted the folder for good, create an empty one with the same
  name, do the undo, then delete it: Pointsman finds no copy there and records it as gone.
- `staging`, `file_mode`, `file_group` and the other settings apply to every chosen folder.

**When Pointsman stopped just as it placed a copy**, and the chosen folder was then renamed or
deleted, nothing tells whether the copy arrived. Pointsman does not count it as delivered, and does
not deliver it again by itself. The page says "Copy not confirmed", and the next choice of an entry
asks first. If the share is not mounted, mount it: Pointsman then checks by itself. Otherwise look
for the copy, also in the renamed folder, and go on: Pointsman then makes the copy. A discard asks
in the same way. The answer counts for that one action: when a routing is refused, fails or is
undone, or a discarded document comes back, Pointsman checks and asks again.

A change of `path` or `subfolder` applies to the next choice. A page that was open before asks for
the folder again. The copies that were delivered before stay where they are, and an undo finds
them there.

[Destination contract](destination-contract.md) says what the receiving application can rely
on, and what to check before you add its folder here.

### `[[queue]]`

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | required | Name shown |

### `[[input]]`

A folder Pointsman takes files from. See [How files are taken](#how-files-are-taken).

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `label` | the id | Name shown |
| `path` | required | The folder. It cannot be, hold or lie inside another input, a destination or a staging folder |
| `queue` | required | Queue the documents enter |
| `scan_interval` | `10` | Seconds between two looks at the folder, 2 to 3600 |
| `quiet_period` | `60` | Seconds a file must stay unchanged before it is taken, 5 to 86400 |
| `check_complete` | `true` | Take a PDF or JPEG file only when it ends as a complete one |
| `reappear_days` | `7` | Days during which an identical file that comes back is deleted again, 0 to 90; 0 turns this off. See [Files that come back](#files-that-come-back) |
| `ignore` | `[]` | Patterns of file names to leave alone, such as `"*.tmp"` or `"@eaDir"`, each of 1 to 200 characters |

### `[[entry]]`

A choice offered in a queue, in the order of the file.

| Key | Default | Meaning |
| --- | --- | --- |
| `id` | required | id |
| `queue` | required | Queue that offers it |
| `label` | required | Name shown, unique within the queue |
| `description` | required | One line shown under the label |
| `route` | required, unless `opens` is set | What happens to the document, see below |
| `opens` | unset | Queue where the document goes instead, for a second choice. It must exist, and cannot be the queue of the entry itself |

An entry has either a route or `opens`, never both (`entry.both`, `entry.neither`,
`entry.opens_own_queue`).

A route is a list of steps: one or more `{ copy = "<destination id>" }`, each destination
at most once, then `{ release = true }`, which ends it.

```toml
route = [
  { copy = "accounting-import" },
  { copy = "archive-consume" },
  { release = true },
]
```

An entry that opens a queue keeps a long list of choices short: the first queue asks for the
kind of document, and the second one for the details.

```toml
[[entry]]
id = "letter"
queue = "inbox"
label = "A letter"
description = "Opens the letters, where the kind of letter is chosen"
opens = "letters"
```

## How documents are routed

A document leaves its queue only when a person chooses an entry. When that entry has a route,
Pointsman then:

1. checks every destination of the route: the folder, its marker, the right to write, the
   staging folder. If one is not ready, nothing is copied and the page names each of them;
2. writes every copy under a temporary name, reads it back and compares it with the original;
3. gives each copy its final name, without ever replacing a file;
4. marks the document as routed. The original stays in Pointsman's data folder.

**An entry whose destination has `choose_folder`** shows the folders there instead of starting at
once. Type some words of the name to search: capitals, accents, hyphens and underscores do not
matter. The five folders chosen most recently come first. "Refresh" reads the disk again. A press
on a folder starts the routing. When the destination does not answer, or its marker is missing,
the page says so in place of the list, and the entries for other places still work.

Documents are routed one after the other. "History" lists them with their outcome, and opens
or downloads the originals that are still kept.

When a copy fails after another one has its name, that copy stays, unless `allow_delete` is
on. The document waits in its queue as **partly delivered**. Choose the same entry again, and
Pointsman delivers only the missing copies. Choose an entry that leaves out a delivered copy,
and the page first asks whether to leave that copy or to remove it. Another chosen folder of the
same destination is another place: the page asks in the same way, and names both.

**An entry that opens another queue** moves the document there and copies nothing. The document
keeps its age, its hold and its delivered copies, and the page shows it at once with the
entries of that queue. While the queue it came from exists, "Send back to …" returns it there,
one move at a time; no confirmation is asked, since nothing is copied. The journal records
each move (`document.moved`, `document.sent_back`). Once the document is routed or discarded,
the page goes on with the next one of the same queue, or of the queue it came from when there
is none. "Skip to next document" stays in the same queue.

**Pointsman never delivers twice by itself.** A delivered copy that is gone or has changed
still counts as delivered, until a person says on the page "Incidents" that the document was
removed there. Where no incident asks, download the document from its page and place it in
the folder yourself.

**A routing can be undone** from the history, or from its own page. Pointsman checks every
destination that received a copy, shows what will happen to each copy, and asks for a
confirmation. It removes its unchanged copies where `allow_delete` is on, or where you choose
so, and puts the document back in its queue, or in the queue of its input when that one no
longer exists. Every copy that stays, or that was already taken, opens an incident: the owner
of the receiving application corrects its records there, then somebody answers here whether
the document was removed there or kept there. If Pointsman stops during an undo, the document
stays routed, and the undo can be started again. Once its original
[has expired](#how-long-things-are-kept), a routing cannot be undone any more.

**A waiting document can be discarded**, for example when it was dropped by mistake:
"Discard…" on its page, then a confirmation. It leaves its queue and nothing is sent. The
original stays in the data folder, for as long as that of a routed document.
Copies that were already delivered are treated as in an undo, so their destinations must be
reachable. If Pointsman cannot remove one, or stops meanwhile, the document stays in its
queue. The history lists the document as "Discarded", and returns it to its queue, or to the
queue of its input when that one no longer exists. It comes back held when it was held
before, when another document with the same content was routed meanwhile, or when Pointsman
was restored from a snapshot meanwhile. Once its original has expired, it cannot return.

After a stop in the middle of a routing, the document is back in its queue, and the page says
what was delivered. Nothing is resumed by itself. When Pointsman cannot tell whether a copy
arrived, because the folder is not available, it refuses to route the document until it can.

While a document waits or is being routed, the entry and the destinations it uses cannot be
removed or renamed (`state.in_use`); neither can a destination where a waiting document has a
copy, nor the queue and the destinations of an undo that did not end. A discarded document
keeps nothing in the configuration: its queue can be removed.

`GET /health` answers 200 with `"status": "degraded"` when a routing takes longer than its
deadlines allow, and 503 when nothing can be routed any more until a restart.

### What waits for a person

The page "Incidents" lists what went wrong until it is over, and every page shows how many
lines it has:

- **Not routed**: the last routing of the document was refused, failed, or was cut short by a
  stop. The line closes when the document is routed or discarded.
- **Routing takes too long**: a routing runs longer than its deadlines allow. The line closes
  when the routing ends.
- **Copy not taken**: a copy is still in its folder after the `expect_taken_within` of the
  destination. The line closes when the copy is gone or another file took its place, when the
  delay is removed or made longer, or when a person says that the copy stays there. It also
  closes when the copy is left behind by an undo, a discard or another entry: a correction is
  then needed instead.
- **Correction needed** and **Undo not finished**: see the undo above.
- **Snapshot failed**: the line closes with the next good snapshot, or when snapshots are
  turned off.
- **Nightly deletions failed**: the line closes with the next night without a failure, or when
  the deletions are turned off.

Pointsman looks at the late copies about once a minute, and never deletes or moves one
because it is late. It looks in every folder that was chosen. When a folder, its marker or its share does not answer, nothing changes.
A destination without `expect_taken_within` is not looked at.

The delay needs a marker file. An unmounted share shows an empty folder, and without a
marker Pointsman would believe that every copy was taken. A configuration with a delay and no
`marker` is refused (`expect_taken_within.needs_marker`).

## Emails about incidents

With a mail server in `[smtp]`, Pointsman sends one email when an incident of a kind listed
in `[alerts]` opens.

- **One email for each incident**, never a second one, however long the incident stays open.
- **The settings at the opening decide.** An incident that was open before you set the mail
  server, or before you added its kind, sends nothing. An email that already waits still
  leaves when you remove its kind.
- **An email names nothing.** It tells the kind of the incident, in the language of
  `[alerts]`, and links to the incidents page when `address` is set. It holds no name of a
  document, a queue, a folder or a destination, and no identifier. The incidents page tells the
  rest.
- **An email waits until the server takes it.** When the mail server does not answer or
  refuses, Pointsman tries again every minute, also after a restart. Meanwhile every page
  tells how many emails wait, and why: the server did not answer in time, the connection was
  refused, the encryption or the certificate was refused, the sign-in was refused, or the
  server refused the sender, the recipient or the email. Routing goes on as usual.
- **An incident that closes before its email left sends nothing.**
- The [journal](journal.md#alertsent) tells when each email left.

Pointsman does not know whether an email reached its mailbox: it knows that the mail server
accepted it. Send a test email after each change of the mail server.

## Emails about new documents

With a mail server in `[smtp]`, and unless `arrival` in `[alerts]` is `false`, Pointsman sends
an email when new documents arrived in a queue.

- **One email for the files that arrive together.** Pointsman notes the arrival when it has
  gone once through the inputs and has taken at least one file. A scanned batch is announced
  by one email, not by one email for each file.
- **The email tells one number:** how many documents wait at the moment it leaves, the older
  ones included. It names no document, no queue and no input, and links to the overview when
  `address` is set.
- **At most one email per pause.** The first new documents are announced at once. After an
  email, the next one waits for `arrival_pause` minutes, and then announces together what
  arrived meanwhile. The pause holds over a restart.
- **No email when nothing new is left.** When the documents that arrived since the last
  email were all sent or discarded before the email was due, none leaves, even while older
  documents wait.
- **A document held as a duplicate is a new document:** it asks for a decision. A document
  that returns to its queue, after an undo or after a discard is taken back, is not new.
- **What is never announced:** the documents that waited before the update that brought this
  email, and those that arrived while `arrival` was `false` or while there was no mail server.
- **An email waits until the server takes it,** as the emails about incidents do: Pointsman
  tries again every minute, also after a restart, and every page counts it among the emails
  that wait. When you remove the mail server, or set `arrival` to `false`, the email that was
  due is dropped.
- The [journal](journal.md#alertsent) tells when each email left, and the number that it told.

## The digest

With a mail server in `[smtp]`, Pointsman sends one email, the digest, on each day of
`digest_days` at the time `digest_at`. Without another choice, that is Monday and Thursday at
07:00.

- **The digest tells numbers only:** how many documents wait and how many of them are held,
  how many files are in the input folders and were not taken, for each reason, and how many
  incidents are open, for each kind. These are the numbers that the overview shows at the
  moment the digest leaves. It names no document, no queue, no input and no folder, tells no
  age, and links to the overview when `address` is set.
- **A digest also leaves when nothing waits,** and says so.
- **The time is the one of the container,** as for the nightly snapshot: set the time zone of
  the container to yours. A time that the clocks skip in spring counts one hour later; of a
  time that they show twice in autumn, the first counts.
- **One digest for the times that were missed.** When Pointsman was stopped at the time of one
  or more digests, one digest leaves after the start, with the numbers of that moment.
- **A digest waits until the server takes it,** as the other emails do: Pointsman tries again
  every minute, also after a restart, and every page counts it among the emails that wait.
  However long the mail server is down, one digest leaves when it is back.
- **No digest for the past.** No digest leaves for a time before the update that brought the
  digest, before the mail server was set, or before you last changed `digest_days` or
  `digest_at`. A change of these settings, or the removal of the mail server, also drops a
  digest that waits.
- **No digest** with `digest_days = []`, or without a mail server.
- The [journal](journal.md#alertsent) tells when each digest left, and the numbers that it
  told.

## How long things are kept

Pointsman keeps everything until you decide otherwise. With `purge = true` in `[store]`, it
deletes three things each night, right after the snapshot:

| What | Period | Counted from |
| --- | --- | --- |
| The **original** of a document, the file as it was taken | `retention_days` of `[store]` | the end of its last routing, or its discard |
| A **fingerprint**, the number that tells that a content was seen before | `fingerprint_days` of `[store]` | the last routing or discard of this content |
| The **journal**, and with it the history | `retention_days` of `[journal]` | the latest event about the document |

**Nothing in Pointsman brings back what was deleted.** So a configuration that turns the
deletions on, or that shortens a period while they are on, first tells how many originals the
next night would delete, and waits for a confirmation.

What somebody may still need stays, whatever its age:

- everything about a document that waits in a queue or is held;
- the original while an undo has not ended, or while Pointsman does not know whether a copy
  arrived;
- the fingerprint of a document that waits or whose original is kept;
- the events and the history of a document whose original is kept, or that has an open
  incident.

The history tells until when each original is kept. Afterwards it says "Original expired": the
document cannot be opened, undone or returned any more. The same content is still held when it
comes again, as long as its fingerprint is kept: `fingerprint_days` must be longer than the
`retention_days` of the originals. When its last event goes too, the document leaves the
history. A copy that Pointsman delivered is never touched.

Pointsman must trust its clock before it deletes. It starts once the clock has run evenly for
24 hours, and starts this day again when somebody sets the clock. After a restart, it counts on
from the last time that it trusted. A document that ends while the clock is behind counts from
the last time that Pointsman knows to be past. One that ended while the clock was ahead counts
from the first night after the clock is right again; its events stay until the date that they
show. A night that passes while Pointsman is stopped is not made up for: the next one does its
work.

An original that was deleted stays in the folders `snapshot/` and `snapshot.previous/` for up
to two more nights, and in your own backups for as long as you keep them. While snapshots are
off, or fail, these two folders do not change, and the original stays there.

## How files are taken

A file stays in its input folder until it has not changed for `quiet_period` seconds. Then
Pointsman copies it into its data folder, reads the copy back, records the document in its
queue, and only then deletes the source. Any doubt or error leaves the file where it is.

The user Pointsman runs as must be able to **write** in every input folder: without that, it
takes the documents but cannot delete their files. The pages then say so, and Pointsman
tries again at each scan.

These files are never taken; the overview counts them by reason:

- an empty file;
- a hidden file, a file whose name starts with `~$`, or one that `ignore` names;
- a file in a subfolder: only the folder itself is watched;
- a file whose name is not valid UTF-8;
- a link, a special file, or a file that Pointsman may not read;
- with `check_complete`, a PDF or JPEG file without its end.

`ignore` also applies to the names of subfolders. A Synology NAS creates a folder `@eaDir`
beside the files it indexes: with `ignore = ["@eaDir"]`, its content is not counted.

### Documents with the same content

Pointsman holds a document when it already took one with the same content, under any name and
from any input. The document keeps its place in its queue; its page says why it is held and
leads to the earlier document or routing, and the queue is marked in the navigation. It waits
until a person chooses an entry and confirms it. No setting turns this off. When the earlier
document has left the history, the page only tells when the same content was last routed or
discarded; `fingerprint_days` says for [how long](#how-long-things-are-kept) Pointsman knows
it.

### Files that come back

Some synchronisation clients put a deleted file back. When a file comes back to the same path
with the same size, modification time and content within `reappear_days` of its last deletion,
Pointsman deletes it again, writes it to the [journal](journal.md), and makes no new document.
It does so only after it has read back its own copy of the document; when that copy is missing
or damaged, the file stays and the pages say so.

After that time, with `reappear_days = 0`, or once the original of the document has expired,
the file is taken as a new one. The document is held as long as Pointsman knows the content:
while its fingerprint is kept.

### Scanning campaigns

A campaign, such as the old paper archive of one year, goes best through an input and a queue
of its own. The daily mail then does not wait behind hundreds of documents:

```toml
[[queue]]
id = "archive-2019"
label = "Archive 2019"

[[input]]
id = "scans-archive-2019"
path = "/nas/documents/scans-archive-2019"
queue = "archive-2019"
```

Remove both once the campaign is over. A queue that still holds documents cannot be removed
or renamed (`state.in_use`).

### Folders filled by a synchronisation client

Such a client can pause in the middle of a file for longer than a scanner does. Give its
input a longer `quiet_period`, for example `600`. `check_complete` helps only with PDF and
JPEG files.

The client must also see that Pointsman removed the file. Synology Drive does not when
Pointsman runs in a container on the NAS: the file stays on every computer, and comes back as
a new document if someone changes it there. For such a folder, use a network share, or a
client that scans the whole folder again from time to time.

Windows may add `desktop.ini` and `Thumbs.db` to a shared folder. Name them in `ignore`.

### What the read-back proves

Before it deletes a source, Pointsman syncs its copy, asks the system to drop the copy from
its cache (`fadvise`), and compares what it then reads with the source. This is a request,
which the system may ignore; and a disk has a cache of its own. The comparison finds a copy
that was written wrongly, not every failure of a disk. It does not replace a
[backup](backup-and-restore.md).

### Free space

Below `min_free_mb` on the data volume, or when the next file would lead below it, no input
takes a file any more. The pages say so, and warn from twice that limit on. Documents already
in the queues are not affected.

## Warnings

A warning never prevents a save or an import. After a save, the form stays open and shows
each warning at its field. Every error and warning says what is wrong, then what to do.

| Code | Meaning |
| --- | --- |
| `path.missing_now` | An input, destination or staging folder does not exist now. Until it exists, Pointsman takes no file from it and refuses routes that use it |
| `staging.other_mount` | The staging folder is under another mount than its destination, where a finished copy cannot be moved: mount one parent folder that holds both |
| `path.choose_folder_overlap_now` | Through a link or a mount, this folder and a destination with `choose_folder` are now the same, or one lies inside the other. One file could count as two copies: use separate folders |
| `staging.inside_destination` | The staging folder lies inside its destination, where the receiving application might see unfinished copies |
| `allow_delete.not_takes` | `allow_delete` is on where files are not known to be taken away. Turn it off if anybody relies on the files there |
| `expect_taken_within.not_takes` | `expect_taken_within` is set where files are not known to be taken away, and has no effect. Remove it, or set `consumer = "takes"` |
