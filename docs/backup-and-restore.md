# Backup and restore

A document that waits in Pointsman exists nowhere else: its file was deleted from the input
folder. Each night Pointsman writes a consistent copy of all its data, the snapshot, for your
own backup to copy to another place.

## The snapshot

It lies in the data folder, the one that `POINTSMAN_DATA_DIR` names in `.env`:

| Folder | Content |
| --- | --- |
| `snapshot/` | The last complete snapshot: `pointsman.db`, with the documents' records, the journal and the configuration, and `documents/`, with the file of every document whose original is kept |
| `snapshot.previous/` | The one before |
| `snapshot.new/` | One being written. Never use it |

- It is written at 02:30, or at the time that `[snapshot]` of the
  [configuration](configuration.md#snapshot) gives. A start writes one too when there is none,
  or when the last one is older than 36 hours. Without any configuration there is no
  snapshot. When Pointsman is stopped at that time and started again before the 36 hours are
  over, that night has none.
- Documents can be taken and seen while it is written.
- The two snapshots take the space of two more databases, of three while one is written. The
  document files are hard links, which take no space of their own; the data folder must
  therefore be on a file system that has them, as Btrfs and ext4 do. Never change a file in a snapshot: it would change in Pointsman too.
- Below the limit `min_free_mb`, it is skipped.

- With the [nightly deletions](configuration.md#how-long-things-are-kept) on, they follow the
  snapshot. So an original that is deleted tonight is still in tonight's snapshot, and leaves
  the data folder for good when two more are written.

Every page warns when the last snapshot failed, until the next one succeeds. The address
`/health` gives the time of the last success as `snapshot_last_ok_at`, and its `status`
becomes `degraded` when that is more than 36 hours ago.

## What your backup must do

**A snapshot on the same disk is not a backup.** Pointsman copies nothing to another place.
These are up to you:

- **What to copy**: the folder `snapshot/`, whole. Leave out `pointsman.db`,
  `pointsman.db-wal` and `pointsman.db-shm` at the top of the data folder: a copy of a
  database in use can be damaged.
- **When**: after the snapshot, with a margin, for example at 04:00. A backup that runs while
  the snapshot is replaced can mix two of them.
- **Destination**: another device, and better still another building.
- **Encryption**: the snapshot holds all your waiting documents, unencrypted. It also holds
  the password of the mail server, in clear text, when you set one: a restore then needs
  nothing more to send emails. Whoever can read a snapshot can read this password.
- **History**: keep several days. The snapshot of last night may already hold the mistake you
  want to undo.

## What a restore loses

Pointsman comes back as it was at the time of the snapshot. Whatever happened after it is
lost:

- **Documents taken since then.** Their files are no longer in the input folders. When the old
  data folder is still readable, they are in its `documents/`, without their names.
- Changes of the configuration, and the journal, since then.

A document routed after the snapshot waits again. Pointsman cannot know that it was routed:
it therefore **holds every document that was waiting**, and shows "Verify before routing".
Check in the destinations whether the document is there already.

An email that was waiting at the time of the snapshot is not sent after the restore: it may
have left since. The incidents are still open, and the incidents page shows them.

A document that was discarded at the time of the snapshot is discarded after the restore,
with its original. It may have been returned and routed since: when you return it, it is held
like the others, so check its destinations too. One discarded after the snapshot waits again,
and is held as well.

A document whose original had expired at the time of the snapshot is still expired after the
restore. One whose original was deleted since then has it again, until the next nightly
deletion. Your own backups keep deleted originals for as long as you keep the backups.

## Restore

The commands need an account that may write in these folders, such as `root`, and run where
`compose.yaml` is. Replace the two paths first.

1. Name the data folder, as in `.env`, and the snapshot to restore: the folder that holds
   `pointsman.db` and `documents/`.

   ```sh
   DATA=/path/to/pointsman-data
   SNAPSHOT=/path/to/backup/snapshot
   ```

   To use the snapshot that is still in the data folder, write instead, since step 3 renames
   that folder:

   ```sh
   SNAPSHOT="$DATA.old/snapshot"
   ```

2. Stop Pointsman.

   ```sh
   docker compose stop pointsman
   ```

3. Move the old data folder aside. The command refuses when `$DATA.old` is there from an
   earlier restore; give that one another name first.

   ```sh
   test ! -e "$DATA.old" && mv "$DATA" "$DATA.old"
   ```

   **Never copy a snapshot over the old data folder.** A file `pointsman.db-wal` of the old
   database, beside the restored one, can damage it.

4. Copy the snapshot into a new folder, and give it to the account that Pointsman runs as.

   ```sh
   mkdir "$DATA" && cp -a "$SNAPSHOT/." "$DATA/"
   chown -R --reference="$DATA.old" "$DATA"
   chmod --reference="$DATA.old" "$DATA"
   ```

5. Start Pointsman.

   ```sh
   docker compose start pointsman
   ```

6. Open the web page. It says how many documents are held after the restore. Open one, and
   check that its preview shows.

Pointsman writes a new snapshot at once. Keep `$DATA.old` until you have checked every held
document, then delete it.

When the data folder cannot be renamed, because it is itself a shared folder or a mounted
volume, leave it as it is: set `DATA` to a new folder, take the old path wherever the
commands say `$DATA.old`, skip step 3, write the new folder as `POINTSMAN_DATA_DIR` in
`.env`, and use `docker compose up -d pointsman` in step 5.

## When a snapshot fails

The page gives the reason; the log of the container has a little more, without any file name.

| Reason | What to do |
| --- | --- |
| Not enough space | Free space on the data volume, or lower `min_free_mb` |
| The data folder cannot be read or written | Check the owner and the permissions of the data folder, and that its file system has hard links. Look also into `snapshot.previous/` and `snapshot.new/`: something another program put there, such as `@eaDir`, can keep Pointsman from replacing them. Once `snapshot/` is there, you can delete these two folders; never delete `snapshot/` itself |
| The stored file of a document is missing or damaged | Put the file back, see below |
| Internal error | Look at the log: the database may be damaged. Keep your older backups |

The next attempt is the next night. A restart of Pointsman makes one at once only when there
is no good snapshot yet, or when the last one is older than 36 hours.

### Put a document file back

A snapshot without one of its documents would look complete, and betray you on the day of the
restore. So a missing file, or one of another size, makes it fail. The log names the document
by its id, which is also the name of its file:

```sh
docker compose logs pointsman | grep "the snapshot failed"
```

Take the file from an older snapshot, best from your backup: a file that was damaged in the
data folder is damaged in the snapshots beside it too.

```sh
DATA=/path/to/pointsman-data
SNAPSHOT=/path/to/backup/snapshot
ID=id-from-the-log
cp -a --remove-destination "$SNAPSHOT/documents/$ID" "$DATA/documents/$ID"
chown --reference="$DATA" "$DATA/documents/$ID"
```
