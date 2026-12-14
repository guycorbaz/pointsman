# Destination contract

What Pointsman promises to the application that receives its files, whatever it is, and
what you must check before you name its folder as a destination.

## What Pointsman guarantees

- **A file appears in one step.** It gets its final name by a rename, once it is complete,
  synced to the disk, read back and compared with the original. An application that watches
  for files moved in, or that looks from time to time, never sees half a file under a final
  name.
- **All copies are ready before the first one appears.** Pointsman first checks every
  destination of the route, then writes and verifies every copy, then gives the names:
  first where the application takes files away (`consumer = "takes"`), then elsewhere.
- **Nothing is overwritten.** When another file has the name, Pointsman adds ` (2)`, then
  ` (3)` and so on up to ` (99)`, before the extension; or it refuses, with
  `on_name_taken = "refuse"`. When the same file is there already, it counts as delivered,
  and Pointsman never deletes it.
- **Temporary files are all named `.pointsman-*.part`.** They are only in the `staging`
  folder, or in the folder that receives the copy when there is none. A copy that Pointsman deletes
  goes through the same place under such a name; only when the destination has another
  folder since it received the copy, it stays in the folder where it is.
- **Pointsman deletes only its own copies, and only unchanged ones**: after a failed
  routing or when a routing is undone where `allow_delete` is on, or when a person confirms
  it on the page.
- **Pointsman never delivers twice by itself.** A copy that was delivered and is no longer
  there, or has changed, still counts as delivered: the application may have taken it.
  Pointsman says so and does not copy it again. Only a person can change that: after an
  undo, or a routing that left a copy, the page "Incidents" asks what became of the document
  there. With the answer "Removed there", the next routing delivers it again. Pointsman
  cannot check that answer. Where no incident asks, download the document from its page and
  place it yourself.
- **A late copy is only reported.** With `expect_taken_within`, a copy that is still there
  after this delay opens an incident. Pointsman looks at it about once a minute; it never
  deletes, moves or replaces it for that.
- **Pointsman writes no test file** in a destination, **and creates no folder**, with one
  exception: where a person chooses a folder for each document (`choose_folder`), it creates the
  configured `subfolder` in the chosen folder when it is missing. It never deletes it, and never
  creates, renames or deletes a chosen folder.
- **No link leads a copy elsewhere.** Where a person chooses a folder, Pointsman follows no link
  below the destination, neither to write a copy nor to delete one.

## What it does not tell

- **"Routed" means delivered and verified, not accepted.** Whether the receiving application
  could use the file is checked in that application.
- The check before a routing is made on Pointsman's side only: the folder exists, its marker
  is there, Pointsman may write in it. It says nothing about the application.
- A file that is gone from a folder may have been taken by the application, or by somebody
  else. Pointsman says "taken" only for `consumer = "takes"`, "may already have been taken"
  for `"unknown"`, and for `"keeps"` that a missing copy was perhaps moved, renamed or deleted.

## What an undo does to your folder

When a person undoes a routing, Pointsman first checks every destination that holds a copy.
If one is not ready, nothing is undone. Then, for each copy:

- unchanged and in its place: removed where `allow_delete` is on, otherwise as the person
  chooses;
- taken, moved or changed: left as it is;
- there before the routing: left, and nothing is asked of anybody;
- the same file as another copy, of this document, of one that was sent, or one that Pointsman
  delivered for a document that waits or was discarded: left, since that
  copy counts on it. Where a person chooses a folder for one of the two copies, Pointsman
  compares the folders on the disk. When one of them is not there or does not answer, it leaves
  the file and says that it could not check;
- at a destination that is no longer in the configuration: left.

**Pointsman never changes what your application recorded.** The owner of the application
corrects its records there. Until a person says that this is settled, an incident stays open
for each copy that was left, taken or changed.

## A deletion is final

A file that Pointsman deletes, at a destination or in an input folder, does not go to the
recycle bin of a Synology NAS: that bin catches only what is deleted over the network or in
File Station.

While Pointsman deletes a file, no other document counts on it: a document that had found this
same file waits for its own copy.

## What to check for each destination

1. **The application ignores files whose name starts with a dot.** Otherwise, set a `staging`
   folder that it does not watch.
2. **The staging folder is under the same mount as the destination**, inside the container
   too: mount one parent folder that holds both. Otherwise every routing there is refused.
   If the application also looks into subfolders, the staging folder must not be inside the
   destination.
3. **The application can read the copies, and remove them if it takes files away.** The copies
   belong to the user that Pointsman runs as. When the application cannot read or change them,
   set `file_mode` and `file_group`; the container must be a member of that group (`group_add`
   in Docker Compose). Whether it can remove them depends on the rights of the folder, which
   Pointsman does not change. A `subfolder` that Pointsman creates gets the same group and a
   mode that follows `file_mode`.
4. **A marker shows that the share is mounted.** Without one, Pointsman takes the empty
   folder below an unmounted share for the real one. Put the marker where the application
   does not touch it: for a folder that it empties, in the parent folder, with
   `marker_in_parent = true`. Where a person chooses a folder, put it beside these folders. That folder must be on the same share: when the share is mounted
   exactly at the destination, mount the folder above it instead, or use a subfolder of the
   share as the destination. With a marker, a copy that is absent from an unmounted share
   is not taken for a copy that is gone.
5. **`consumer` says what the application does**: it decides the order of the copies and what
   the pages say of a copy that is gone.
6. **`copy_timeout` is long enough** for the largest file. A share that hangs holds back the
   other routings for that time, and no longer.

7. **`expect_taken_within` is longer than the application ever needs**, with its nights and
   weekends if it does not run then. It needs a marker (point 4). Leave it out where nobody takes the files away.

[Configuration](configuration.md#destination) describes each setting.
