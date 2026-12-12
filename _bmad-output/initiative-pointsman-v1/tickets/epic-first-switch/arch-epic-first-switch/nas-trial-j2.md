---
title: "NAS trial J2 — publish method, Paperless and Synology Drive"
status: ready
updated: 2026-12-12
answers: E02-OQ-2
blocks: S3
---

# NAS trial J2 — publish method, Paperless and Synology Drive

Procedure for the administrator's trial on the reference NAS. It answers E02-OQ-2 and confirms or changes AD-27 before story S3 ("Open questions" in the [E02 architecture](arch-epic-first-switch.md)). It runs over SSH, takes about 30 to 45 minutes, and uses no real document.

## What the trial establishes

Pointsman publishes each copy in two steps: it writes the copy under a temporary name, out of the way, verifies it, then makes it appear in one step under its final name without ever overwriting a file. For that last step the design uses a **rename without replace** (`renameat2` with `RENAME_NOREPLACE`), with a **hard link** as fallback.

| Test | Question |
|---|---|
| A | Do the NAS shares, seen from a Docker container by a non-root user, accept both calls? |
| B | Does Paperless take a file published by rename? |
| C | Does Paperless take a file published by hard link? |
| D | Does Paperless ignore a `.pointsman-*.part` temporary file in its consume folder? |
| E | Does Paperless ignore subfolders of its consume folder? |
| F | Does Synology Drive bring back an input file that Pointsman deleted? |

If test A fails for both calls, S3 cannot publish atomically and the design changes before S3.

## What the Paperless configuration already answers

Read from the installation's `docker-compose.yml` on 2026-12-12 (Paperless-ngx 3.5.1):

| Setting | Value | Consequence |
|---|---|---|
| `PAPERLESS_CONSUMER_POLLING` | `30` | Paperless polls the consume folder every 30 s instead of using inotify, so it sees any file present, published by rename or by hard link. Test B confirms end to end; test C is optional. Rename stays the primary method in case Paperless moves to inotify later. |
| `PAPERLESS_CONSUMER_RECURSIVE` | `false` | Subfolders are ignored: test E is answered and can be skipped. |
| `PAPERLESS_CONSUMER_DELETE_DUPLICATES` | `true` | Paperless takes a duplicate and deletes it without importing it: Pointsman sees the copy as taken. Paperless is a destination whose consumer takes files. |
| Ignore patterns | not set | Paperless defaults. Paperless is expected to skip unknown extensions such as `.part` (from memory): test D confirms. |
| Consume folder | on the same volume and share as the other destinations | A single bind mount of that share's parent folder lets Pointsman rename from a sibling staging folder into each destination. |

Two notes for the architecture:

- **One bind mount per volume.** A rename fails with `EXDEV` between two separate Docker bind mounts, even on the same disk. The staging folder and its destination must sit under the same mount.
- **Synology recycle bin.** The destinations' share has the recycle bin enabled. It catches deletions made over SMB or File Station only, not deletions made by a container on the volume: a copy Pointsman removes does not go there.

## Placeholders

Replace every placeholder, angle brackets included (the shell reads `<` as a redirection):

| Placeholder | Meaning |
|---|---|
| `<PAPERLESS>` | The Paperless container's name: `sudo docker ps --format '{{.Names}}'` |
| `<PARENT>` | The NAS path of the folder that holds the Paperless consume folder and the other destinations |
| `<CONSUME_NAME>` | The name of the consume folder inside `<PARENT>` |
| `<INPUT>` | The NAS path of the input folder fed by scanners or Synology Drive |
| `<UID>`, `<GID>` | The output of `id -u` and `id -g` for the account Pointsman will run as |

## 0. Preparation (5 min)

You need SSH access to the NAS with `sudo docker`, and **a PDF with no real data** (a page reading "Pointsman test" printed to PDF), saved as `~/test.pdf`.

Paperless refuses, or here deletes, a document whose content it already has. Each test therefore needs a slightly different file; a comment line after the end of the PDF changes its fingerprint without breaking it:

```sh
cd ~ && for n in 1 2 3 4; do cp test.pdf v$n.pdf; echo "% pointsman test $n" >> v$n.pdf; done; ls -l v*.pdf
```

## 1. Start a trial container (5 min)

This throwaway container sees the folders as Pointsman will: `/t/dest` is the destinations' parent folder, `/t/input` the input, `/t/files` your test files.

```sh
sudo docker run --rm -it \
  -v <PARENT>:/t/dest -v <INPUT>:/t/input -v ~/:/t/files:ro \
  debian:trixie-slim bash
```

Inside the container, install Python and a small tool that makes exactly the two calls Pointsman will make:

```sh
apt-get update -qq && apt-get install -y -qq python3 >/dev/null
cat > /usr/local/bin/publish <<'EOF'
#!/usr/bin/env python3
import ctypes, os, sys
libc = ctypes.CDLL(None, use_errno=True)
mode, src, dst = sys.argv[1:4]
if mode == "rename":
    r = libc.renameat2(-100, src.encode(), -100, dst.encode(), 1)  # 1 = RENAME_NOREPLACE
    e = ctypes.get_errno()
    print("rename: OK" if r == 0 else f"rename: ERROR {e} ({os.strerror(e)})")
else:
    try: os.link(src, dst); print("link: OK")
    except OSError as x: print(f"link: ERROR {x.errno} ({x.strerror})")
EOF
chmod +x /usr/local/bin/publish
as_user() { setpriv --reuid=<UID> --regid=<GID> --clear-groups "$@"; }
```

`as_user` runs a command under your account instead of root, as Pointsman will run.

## 2. Test A — rename and hard link on the shares (5 min)

In a scratch folder beside the consume folder, so that Paperless sees nothing:

```sh
as_user mkdir -p /t/dest/pointsman-trial
as_user cp /t/files/test.pdf /t/dest/pointsman-trial/a.part
as_user publish rename /t/dest/pointsman-trial/a.part /t/dest/pointsman-trial/a.pdf
as_user cp /t/files/test.pdf /t/dest/pointsman-trial/b.part
as_user publish rename /t/dest/pointsman-trial/b.part /t/dest/pointsman-trial/a.pdf
as_user publish link /t/dest/pointsman-trial/b.part /t/dest/pointsman-trial/c.pdf
ls -li /t/dest/pointsman-trial
```

Expected:

1. The first `rename` prints `OK`: rename without replace works.
2. The second `rename` prints `ERROR 17 (File exists)`: the intended refusal to overwrite.
3. `link` prints `OK`, and `ls -li` shows `b.part` and `c.pdf` with the **same number** in the first column.

Otherwise, note the exact message: `ERROR 38` (not implemented) or `ERROR 1` (operation not permitted) on the rename means the kernel or Docker blocks it; an error on the link means the share refuses hard links.

## 3. Test B — Paperless takes a file published by rename (5 min)

Exactly as Pointsman will do it: prepare in a staging folder beside the consume folder, then rename into it.

```sh
as_user mkdir -p /t/dest/pointsman-staging
as_user cp /t/files/v1.pdf /t/dest/pointsman-staging/.pointsman-1.part
as_user publish rename /t/dest/pointsman-staging/.pointsman-1.part /t/dest/<CONSUME_NAME>/trial-rename.pdf
```

Wait two minutes (Paperless polls every 30 s), then check that the file has left the consume folder and that "trial-rename" appears in Paperless. In a second SSH session:

```sh
sudo docker logs <PAPERLESS> --since 5m 2>&1 | grep -i trial
```

## 4. Test C — Paperless takes a file published by hard link (optional, 5 min)

```sh
as_user cp /t/files/v2.pdf /t/dest/pointsman-staging/.pointsman-2.part
as_user publish link /t/dest/pointsman-staging/.pointsman-2.part /t/dest/<CONSUME_NAME>/trial-link.pdf
```

Wait two minutes and check as in test B. With polling, Paperless is expected to take it.

## 5. Test D — Paperless ignores a temporary file (4 min)

Write the temporary file **directly into** the consume folder, as Pointsman would without a staging folder:

```sh
as_user cp /t/files/v3.pdf /t/dest/<CONSUME_NAME>/.pointsman-3.part
```

Wait three minutes, then:

```sh
ls -la /t/dest/<CONSUME_NAME>/
```

Expected: `.pointsman-3.part` is still there and nothing appeared in Paperless. If Paperless took it or logged an error, the staging folder is required for Paperless as it is for Kesh. Then remove it:

```sh
rm /t/dest/<CONSUME_NAME>/.pointsman-3.part
```

## 6. Test E — Paperless ignores subfolders (skip)

Answered by `PAPERLESS_CONSUMER_RECURSIVE=false`. To check anyway:

```sh
as_user mkdir /t/dest/<CONSUME_NAME>/pointsman-subfolder
as_user cp /t/files/v4.pdf /t/dest/<CONSUME_NAME>/pointsman-subfolder/trial-subfolder.pdf
```

Wait three minutes, note whether "trial-subfolder" appears in Paperless, then `rm -r /t/dest/<CONSUME_NAME>/pointsman-subfolder`.

## 7. Test F — Synology Drive brings a deleted file back (15 min)

Only if the input folder is fed by Synology Drive from a computer.

1. On the computer, drop a copy of `test.pdf` named `trial-drive.pdf` into the synchronized input folder.
2. In the container, wait until it arrives: `ls -l /t/input/`.
3. Delete it **from the container**, as Pointsman will: `as_user rm /t/input/trial-drive.pdf`.
4. For ten minutes, check every minute whether it comes back:

   ```sh
   for i in $(seq 10); do sleep 60; date +%T; ls /t/input/ | grep trial-drive; done
   ```

5. On the computer, check whether the file was deleted there too (expected) or is still present.

Note whether it came back on the NAS, after how many minutes, and whether it disappeared from the computer. Pointsman recognises a file that comes back within 7 days (E02-REQ-97, E02-REQ-129); this test shows whether that guard is needed in practice.

## 8. Clean up (3 min)

In the container:

```sh
rm -r /t/dest/pointsman-trial /t/dest/pointsman-staging
exit
```

The container removes itself. In Paperless, delete the trial documents ("trial-rename", and "trial-link" or "trial-subfolder" if run). On the NAS: `rm ~/v1.pdf ~/v2.pdf ~/v3.pdf ~/v4.pdf`.

## 9. Results

Fill in and hand over; Winston reads the results and confirms or changes AD-27 before S3.

| Test | Result |
|---|---|
| A — rename without replace | OK / error … |
| A — refusal to overwrite (error 17 expected) | … |
| A — hard link | OK / error … |
| B — copy published by rename taken by Paperless | yes / no, after … s |
| C — copy published by hard link taken by Paperless (optional) | yes / no / not run |
| D — `.part` ignored by Paperless | yes / no |
| E — subfolder ignored by Paperless | answered by configuration / yes / no |
| F — file brought back by Synology Drive | yes, after … min / no / not applicable |
| Remarks (unexpected messages, encrypted share, other) | … |

## Results so far (2026-12-12)

Tests B and D were run from a workstation through the SMB mount of the consume folder, not from a container: the result holds for Paperless, not for the container's system calls. Test A, and test F, remain for the administrator on the NAS.

| Test | Result |
|---|---|
| D — `.part` ignored by Paperless | Yes: two `.pointsman-*.part` files stayed untouched for 180 s (six polling cycles). |
| B — copy renamed into the consume folder taken by Paperless | Yes: a no-replace rename (`mv -n`) published it; Paperless took it within 15 to 30 s. |
| E — subfolders ignored | Answered by configuration (`PAPERLESS_CONSUMER_RECURSIVE=false`). |
| C — hard link | Not run; with polling, Paperless sees any file present. |
| A — rename without replace, through the SMB mount | Yes: `renameat2(RENAME_NOREPLACE)` to a free name succeeded; onto an existing name it failed with error 17 (File exists), as intended. |
| A — the same call from a container on the NAS | Not run. The container reaches the volume through a bind mount, not SMB; ext4 and Btrfs both support the call and Docker's default seccomp profile allows it, so the risk is low. |
| A — hard link | Not needed: the administrator states hard links are not used, and they are impossible through SMB mounts. |
| F — Synology Drive brings a deleted file back | Not applicable: the administrator states the input folder is not, in principle, fed by Synology Drive. The reappearance guard (S5) stays as a safeguard. |


Read by Winston on 2026-12-12: results applied in the E02 architecture 1.4.0 (AD-24, AD-27, AD-29, AD-33) and the spine 1.3.0 (AD-11, AD-17, AD-34).
