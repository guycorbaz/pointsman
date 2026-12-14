# ---- How a routing ended ----

routing-running = Routing { $file } to { $entry }…
routing-pending-long = Still routing. This page updates when the routing ends.
routing-already-routed = This document is no longer in this queue: it was routed, or is being routed, from another screen.
routing-details = Details
routing-waiting = { $file } waits for its turn to be routed to { $entry }: another document is being routed.
routing-done =
    { $file } sent to { $entry }: { $count ->
        [one] 1 copy delivered and verified.
       *[other] { $count } copies delivered and verified.
    }
routing-done-remaining =
    { $file } sent to { $entry }: { $count ->
        [one] 1 remaining copy delivered and verified. The others were delivered earlier.
       *[other] { $count } remaining copies delivered and verified. The others were delivered earlier.
    }
routing-done-earlier = { $file } sent to { $entry }: every copy had been delivered earlier. Nothing was copied now.
routing-done-meaning = Delivered and verified: each file is in its folder and matches the original. Whether the receiving application accepted it is checked in that application.
routing-done-meaning-earlier = Delivered and verified: each file was complete in its folder and matched the original when Pointsman delivered it. Whether the receiving application accepted it is checked in that application.
routing-incomplete = Pointsman restarted during this routing. The document is back in this queue, partly delivered. Finished copies stay in place: { $copies }. Routing it again with the same entry delivers only the missing copies.
routing-incomplete-no-copy = Pointsman restarted during this routing. The document is back in this queue.
routing-broken = Pointsman could not finish this routing because of an internal error. The document returns to its queue. The log of the container tells more.
routing-not-found = There is no such routing.
routing-running-long = A routing has been running for { $minutes } minutes. Other routings wait until it ends.
routing-over = Pointsman no longer routes documents because of an internal error. Restart its container. The log of the container tells more.

# ---- Why nothing was copied; .short stands after a time ----

routing-refused-missing = Not routed. The destination { $destination } is missing. Nothing was copied. The document stays in this queue.
    .short = folder missing
routing-refused-marker-missing = Not routed. The destination { $destination } is not mounted: its marker file is missing. Nothing was copied. The document stays in this queue.
    .short = share not mounted (marker file missing)
routing-refused-not-a-directory = Not routed. The destination { $destination } is not a folder. Nothing was copied. The document stays in this queue.
    .short = not a folder
routing-refused-not-writable = Not routed. Pointsman cannot write to the destination { $destination }. Nothing was copied. The document stays in this queue.
    .short = not writable
routing-refused-staging-unusable = Not routed. The staging folder of { $destination } cannot be used. Nothing was copied. The document stays in this queue.
    .short = staging folder unusable
routing-refused-folder-missing = Not routed. { $destination } is not a folder that can be chosen now: it was removed, renamed or excluded. Nothing was copied. The document stays in this queue.
    .short = no such folder to choose
routing-refused-subfolder-unusable = Not routed. In { $destination }, a file or a link has the name of the subfolder that receives the copies. Nothing was copied. The document stays in this queue.
    .short = a file or a link has the name of the subfolder
routing-refused-not-readable = Not routed. Pointsman cannot read the folder of { $destination }. Nothing was copied. The document stays in this queue.
    .short = folder cannot be read
routing-refused-config-invalid = Not routed. The active configuration has errors, so Pointsman routes nothing until they are fixed. The document stays in this queue.
    .short = configuration has errors
routing-refused-hold-unconfirmed = Not routed. This document is held and needs your confirmation first. Nothing was copied.
    .short = held, not confirmed
routing-refused-copy-undecided = Not routed. Choose what happens to each copy already delivered, then route again. Nothing was copied.
    .short = delivered copies need a decision
routing-refused-folder-undecided = Not routed. The place where this entry delivers changed, or no folder was chosen. Choose the folder again. Nothing was copied.
routing-refused-uncertain = Not routed. Pointsman cannot tell yet whether { $destination } received its copy, because its folder is not available. Nothing was copied. The document stays in this queue.
    .short = earlier copy not checked yet
routing-refused-uncertain-folder = Not routed. Pointsman cannot tell yet what became of the copy in { $destination }, because its destination does not answer, or an earlier removal there did not end. Nothing was copied. Check that the share is mounted. If somebody renamed or deleted the folder, create an empty one with the same name. Then choose again.
routing-refused-copy-unconfirmed = Not routed yet. Pointsman cannot tell whether an earlier copy arrived in { $destination }: the folder is not there now, or it has no trace of the copy. Nothing was copied. Look for the copy, then answer below.
routing-refused-copy-going = Not routed. Pointsman is removing the file in { $destination } for another document, and this document counts on the same file. Nothing was copied. Choose again in a moment. If this stays, check that the folders of the destinations are there.
routing-refused-entry-gone = Not routed. This entry is no longer in the configuration. Nothing was copied. The document stays in this queue.
    .short = entry no longer exists
routing-refused-claimed = Not routed. This document is open on another screen. Nothing was copied.
    .short = open on another screen

# ---- Why a routing failed ----

routing-failed-io-error = Not routed. The copy to { $destination } failed. The document stays in this queue.
    .short = copy failed
routing-failed-verify-mismatch = Not routed. The copy to { $destination } did not match the original. The document stays in this queue.
    .short = copy did not match the original
routing-failed-timeout = Not routed. The copy to { $destination } took too long and was stopped. The document stays in this queue.
    .short = copy took too long
routing-failed-name-taken = Not routed. A different file named { $file } is already in { $destination }, and this destination does not accept a changed name. The document stays in this queue.
    .short = name already taken
routing-failed-name-exhausted = Not routed. Pointsman found no free file name in { $destination }. The document stays in this queue.
    .short = no free file name
routing-failed-publish-unsupported = Not routed. The folder of { $destination } does not allow Pointsman to place a finished copy safely. Nothing was left there. The document stays in this queue.
    .short = folder does not allow a safe copy
routing-failed-source-unreadable = Not routed. Pointsman cannot read this document's stored file. Nothing was copied. The document stays in this queue.
    .short = stored file unreadable
routing-failed-removal = Not routed. Pointsman could not remove the earlier copy in { $destination }. No new copy was made. The document stays in this queue.

# ---- One line per destination; $consumer is takes, keeps or unknown ----

routing-copy-delivered =
    { $consumer ->
        [takes] { $destination }: delivered and verified
        [keeps] { $destination }: delivered and verified
       *[other] { $destination }: delivered and verified; it may already have been taken
    }
routing-copy-already-there = { $destination }: the same file was already there
# $state is the one Pointsman last saw.
routing-copy-earlier =
    { $state ->
        [gone] { $destination }: delivered earlier and no longer there; not copied again
        [changed] { $destination }: delivered earlier and changed since; not copied again
       *[other] { $destination }: delivered earlier; not copied again
    }
routing-copy-uncertain = { $destination }: Pointsman cannot tell yet whether the copy arrived
routing-copy-not-ready = { $destination }: { $reason }
routing-copy-left = { $destination }: earlier copy left in place
routing-copy-removed = { $destination }: copy removed
routing-copy-failed = { $destination }: copy failed
routing-copy-not-attempted = { $destination }: not attempted
routing-copy-left-kept =
    { $consumer ->
        [keeps] { $destination }: copy left in place. Files stay there, so somebody may already rely on it; Pointsman does not remove copies here without a person's confirmation.
       *[other] { $destination }: copy left in place. It may already have been taken; Pointsman does not remove copies here without a person's confirmation.
    }
routing-failed-copy-left-missing =
    { $consumer ->
        [takes] { $destination } already took its copy; Pointsman could not take it back.
        [keeps] The copy in { $destination } is no longer there, although files stay there: somebody may have moved, renamed or deleted it.
       *[other] The copy in { $destination } is gone; it may already have been taken.
    }
routing-failed-copy-left-changed = The copy { $file } in { $destination } now has other content; Pointsman left it in place.
routing-failed-copy-left-io-error = Pointsman could not remove the copy { $file } from { $destination }. Remove it by hand.
routing-failed-copy-left-unchecked = { $destination }: copy left in place. Pointsman could not check whether the file { $file } is also another copy.

# ---- The removal of a copy ----

routing-copy-remove = Remove this copy…
routing-copy-remove-prompt =
    { $consumer ->
        [keeps] Remove { $file } from { $destination }? Files stay there, so somebody may already rely on it. Remove it only if nobody needs it.
       *[other] Remove { $file } from { $destination }? It may already have been taken. Remove it only if nobody has used it.
    }
routing-copy-remove-confirm = Remove the copy
routing-copy-remove-keep = Keep it
routing-copy-removed-by-person = { $destination }: copy removed by { $actor }
routing-copy-not-removed = Pointsman could not check or remove the copy { $file } in { $destination }: its folder is not available, or the deletion failed. The copy stays recorded. Try again later.
routing-copy-not-ours = Pointsman did not create the file { $file } in { $destination }, so it left the file in place.
routing-copy-busy = Nothing was removed: this document is being routed, or another action on it is running. Look at the document again.
routing-copy-shared = Nothing was removed: the same file is also another copy, of this document or of another one. Pointsman leaves it in place.
routing-copy-unchecked = Nothing was removed: Pointsman could not check whether the same file is also another copy. The folder of another copy is not there, or does not answer. Try again later.

# ---- A document that is partly delivered, held, or chosen before ----

document-partial-title = Partly delivered
# $count is the number of missing copies.
document-partial =
    Routed with { $entry } on { $time }, but not finished. Delivered: { $delivered }. { $count ->
        [0] No copy is missing for this entry.
       *[other] Missing: { $missing }.
    }
document-partial-same-entry =
    { $count ->
        [0] Every copy was delivered earlier; copies nothing
       *[other] Delivers only the missing copies ({ $count })
    }
document-partial-other-entry-warning = The copies already delivered stay recorded against this document. Choose for each one, then route to { $entry }.
document-partial-copy-leave = Leave it
document-partial-copy-remove = Remove it if unchanged
document-unconfirmed-title = Copy not confirmed
document-unconfirmed = An earlier routing stopped just when it placed the copy in { $destination }. Pointsman does not know whether the copy arrived. It checks again when you choose an entry.
document-unconfirmed-prompt = A copy may already be in { $destination }, or wherever that folder is now. If the share is not mounted, mount it first: Pointsman then checks by itself. Otherwise look for the copy. If you go on, the document may be delivered twice. Your answer counts for this choice only.
document-route = Route
document-route-anyway = Route anyway
document-route-cancel = Cancel
document-held-duplicate = A file with the same content was routed on { $time } with { $entry } (file { $file }). Routing it again may deliver it twice.
document-held-duplicate-title = Held: same content already routed
document-held-earlier-link = See the earlier routing
document-held-confirm-prompt = Route to { $entry } although the same content was already routed?
document-held-taken-confirm-prompt = Route to { $entry } although Pointsman took the same content before?
document-held-restore-confirm = I checked the destinations: route to { $entry }.
document-last-refused = Last routing refused on { $time } ({ $destination }): { $reason }.
document-last-failed = Last routing failed on { $time } ({ $destination }): { $reason }.
document-last-incomplete = Last routing interrupted by a restart on { $time }. Finished copies stay in place.
document-last-failed-no-destination = Last routing failed on { $time }: { $reason }.
document-badge-refused = Last routing refused
document-badge-failed = Last routing failed
document-badge-incomplete = Last routing interrupted
document-badge-routing = Being routed

# ---- History ----

history-title = History
history-empty = No routing yet.
history-outcome-partial = partly delivered
history-outcome-remaining = remaining copies
history-confirmed-by = confirmed by { $actor }
history-time = Time
history-document = Document
history-entry = Entry
history-outcome = Outcome
history-actor = By
history-action = Action
history-original = Original
original-kept = Original kept
original-kept-until = Original kept until { $date }
original-expired = Original expired
original-open = Open
original-download = Download
original-expired-page = The original of this document has expired: Pointsman deleted it at the end of its period. The history still tells what became of the document.
history-outcome-running = running
history-outcome-done = done
history-outcome-refused = refused
history-outcome-failed = failed
history-outcome-incomplete = interrupted by a restart
history-outcome-undone = undone
history-outcome-undo-incomplete = undo not finished
history-outcome-undo-running = undo running
history-older = Older
history-routing-line = { $entry } · { $time } · by { $actor }
