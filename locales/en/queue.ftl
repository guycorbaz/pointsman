# ---- The overview ----

overview-queues = Queues
overview-no-queue = No queue yet.
overview-count =
    { $count ->
        [one] 1 document
       *[other] { $count } documents
    }
overview-oldest = Oldest waiting: { $age }
overview-held = { $count } held
overview-partial = { $count } partly delivered
overview-routing-running = Routing in progress for { $age }

# ---- The state of the inputs ----

input-status-title = Inputs
input-status-available = Available
input-status-unavailable = Unavailable
input-status-source-kept = Source files stay
input-status-error = Error
input-status-paused = Intake paused
input-status-pending = Not checked yet

input-unavailable = The input { $input } is unavailable: { $reason }. Other inputs keep working.
input-unavailable-not-found = the folder is missing
input-unavailable-permission-denied = Pointsman may not read the folder
input-unavailable-not-a-directory = it is not a folder
input-unavailable-other = the folder cannot be read
input-source-kept = Pointsman cannot delete files from the input { $input }: { $reason }. Documents are taken, but their source files stay.
input-source-kept-permission-denied = it may not change the folder
input-source-kept-read-only-filesystem = the folder is read-only
input-source-kept-copy-unverified = a stored copy cannot be read back
input-source-kept-other = the deletion failed
input-failed = Pointsman could not take files from the input { $input } because of an internal error. The files stay there. The log of the container tells more.
input-error-unreadable-name = The input { $input } holds a file whose name is not valid text (UTF-8). Pointsman skips that file; rename it to have it taken.

input-not-taken =
    { $count ->
        [one] 1 file present but not taken
       *[other] { $count } files present but not taken
    }
input-not-taken-waiting = { $count } waiting until unchanged for long enough
input-not-taken-low-space = { $count } waiting for free space
input-not-taken-possibly-incomplete = { $count } possibly incomplete
input-not-taken-zero-byte = { $count } empty (0 bytes)
input-not-taken-subfolder =
    { $count ->
        [one] 1 in a subfolder
       *[other] { $count } in subfolders
    }
input-not-taken-ignored = { $count } with an ignored name
input-not-taken-unreadable-name = { $count } with an unreadable name
input-not-taken-unreadable = { $count } that cannot be read: no access, a link or a special file
input-not-taken-help = Pointsman leaves these files where they are. Move, rename or remove them in the input folder.

# ---- The queue view ----

queue-count-oldest =
    { $count ->
        [one] 1 document · waiting { $age }
       *[other] { $count } documents · oldest waiting { $age }
    }
queue-document-taken = Taken { $time } · { $size } · input { $input }
queue-open-new-tab = Open in new tab
queue-download = Download
queue-all-documents = All documents ({ $count })
queue-close = Close
queue-preview = Preview
queue-no-preview = No preview for this file type.
queue-file-unreadable = The file cannot be read.
queue-entries = Entries
queue-no-entries = This queue has no entries yet. Add one in the configuration.
queue-skip = Skip to next document
queue-empty = Nothing waiting in { $queue }.
queue-empty-hint = A new file appears here once it has stopped changing for the time set for its input folder.
queue-empty-hint-opened = Documents come here when a person chooses an entry that opens this queue.
queue-empty-hint-closed = No input fills this queue and no entry opens it, so no new document arrives here.

# ---- The condition of a document ----

document-held-duplicate-queued-title = Held: same content already waiting
document-held-duplicate-queued = A file with the same content is already waiting in { $queue } (file { $file }). Routing both may deliver it twice.
document-held-duplicate-taken-title = Held: same content taken before
document-held-duplicate-taken = Pointsman took a file with the same content before. Routing this one may deliver it twice.
document-held-seen-before = A file with the same content was last routed or discarded on { $time }. The earlier document is no longer in the history. Routing this one may deliver it twice.
document-held-earlier-document-link = See the earlier document
document-held-restore-title = Verify before routing
document-held-restore = Pointsman was restored from a backup taken on { $time }. This document may have been routed after that backup. Check its destinations before you route it.

# ---- Refusals ----

queue-not-found = There is no such queue.
document-not-found = There is no such document.
