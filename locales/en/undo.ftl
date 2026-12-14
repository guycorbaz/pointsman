# ---- The confirmation of an undo ----

undo-title = Undo a routing
undo-ask = Undo this routing…
undo-short = Undo
undo-again = Start the undo again
undo-prompt = The document goes back to its queue. This is what happens to each copy:
undo-explanation = Pointsman removes only copies that are unchanged. A removed copy does not go to a recycle bin. The owner of each receiving application corrects its records: the page "Incidents" keeps a reminder for each copy that stays or that is gone.
undo-confirm = Undo this routing
undo-cancel = Change nothing
undo-try-again = Try again
undo-asked-again = Nothing was changed. A copy or a setting is no longer what this page showed. Look at each copy again, then confirm.

# $consumer is takes, keeps or unknown.
undo-copy-removable = { $destination }: the copy { $file } will be removed.
undo-copy-asks =
    { $consumer ->
        [takes] { $destination }: the copy { $file } has not been taken yet. Leave it or remove it?
        [keeps] { $destination }: the copy { $file } is in the folder, where files stay. Somebody may already rely on it. Leave it or remove it?
       *[other] { $destination }: the copy { $file } is in the folder. It may already have been used. Leave it or remove it?
    }
undo-copy-leave = Leave it
undo-copy-remove = Remove it
undo-copy-gone =
    { $consumer ->
        [takes] { $destination }: the copy { $file } was taken. Pointsman cannot take it back.
        [keeps] { $destination }: the copy { $file } is no longer there, although files stay there: somebody may have moved, renamed or deleted it. Pointsman cannot take it back.
       *[other] { $destination }: the copy { $file } is no longer there; it may already have been taken. Pointsman cannot take it back.
    }
undo-copy-changed = { $destination }: the copy { $file } has other content now. Pointsman will leave it.
undo-copy-already-there = { $destination }: the same file was there before the routing. Pointsman will leave it.
undo-copy-shared = { $destination }: the file { $file } is also another copy, of this document or of another one. Pointsman will leave it.
undo-copy-unchecked = { $destination }: Pointsman could not check whether the file { $file } is also another copy. It will leave it.
undo-copy-unconfigured = { $destination }: this destination is no longer in the configuration, or its folder has moved. Pointsman will leave the copy { $file }.
undo-copy-cut-short = { $destination }: an earlier removal of the copy { $file } did not end. Pointsman ends it first.

# ---- Why nothing was undone ----

undo-refused-destinations = Not undone. Pointsman must reach every destination that received a copy. Nothing was changed. Not ready:
undo-refused-no-answer = its folder does not answer, or does not tell what became of the copy
undo-refused-folder-missing = this folder is not there. If the share is mounted, create an empty folder with the same name, then try again
undo-refused-no-queue = Not undone. The queue of this routing and the queue of the document's input are both gone from the configuration, so the document has nowhere to return. Nothing was changed.
undo-refused-config-invalid = Not undone. The active configuration has errors, so Pointsman undoes nothing until they are fixed. Nothing was changed.
undo-outdated = Nothing was changed: this routing cannot be undone, or not any more. This page shows its current state.
undo-expired = Nothing was changed: the original has expired, so this routing cannot be undone any more.
undo-busy = Nothing was changed: the document is being routed, or another action on it is running. Look again in a moment.

# ---- How an undo ended ----

undo-running = This routing is being undone. Reload this page in a moment.
undo-incomplete-restarted = Pointsman restarted during the undo of { $time }. The document is still routed, and its original is kept. Copies already removed stay removed. Start the undo again to end it.
undo-incomplete-removal-failed = The undo of { $time } did not end: Pointsman could not remove the copy in { $destination }. The document is still routed, and its original is kept. Copies already removed stay removed. Start the undo again to end it.
undo-incomplete-internal-error = The undo of { $time } did not end because of an internal error. The document is still routed, and its original is kept. Copies already removed stay removed. Start the undo again to end it; the log of the container tells more.
undo-done = Routing of { $file } to { $entry } undone on { $time } by { $actor }. The document went back to its queue.
undo-done-meaning = For each copy that stays or is gone, the owner of the receiving application corrects its records. The page "Incidents" lists those that nobody has settled yet.
undo-open-document = Open the document in its queue
undo-outcome-removed = { $destination }: copy { $file } removed
undo-outcome-left = { $destination }: copy { $file } left in place
undo-outcome-gone =
    { $consumer ->
        [takes] { $destination }: the copy { $file } had been taken
        [keeps] { $destination }: the copy { $file } was no longer there; somebody may have moved, renamed or deleted it
       *[other] { $destination }: the copy { $file } was no longer there; it may already have been taken
    }
undo-outcome-changed = { $destination }: the copy { $file } had other content; left in place
undo-outcome-already-present = { $destination }: the same file was there before the routing; left in place

# ---- A document that is back after an undo ----

document-undone-title = Routing undone
document-undone = The routing with { $entry } on { $time } was undone. The copies below still count as delivered: Pointsman does not deliver them again.
document-undone-incidents-link = See the open incidents
document-last-undone = The routing of { $time } was undone.
document-badge-undone = Routing undone

# ---- Incidents ----

incidents-title = Incidents
incidents-empty = No open incident.
incidents-help = Each line needs somebody. When Pointsman can see that the matter is over, it closes the line by itself.
incidents-opened = Opened
incidents-kind = Kind
incidents-document = Document
incidents-destination = Destination
incidents-action = Action
incident-correction-needed = Correction needed
incident-correction-needed-next = The owner of the receiving application corrects its records there, then says here how the matter was settled.
incident-undo-incomplete = Undo not finished
incident-undo-incomplete-next = Start the undo again. Until it ends, the document counts as routed.
incident-route-not-completed = Not routed
incident-route-not-completed-next = Put right what prevents the routing, then open the document and choose the entry again.
incident-routing-overdue = Routing takes too long
incident-routing-overdue-next = Check that the destinations of this routing answer. The line closes when the routing ends.
incident-copy-not-taken = Copy not taken
incident-copy-not-taken-next = Check that the receiving application works. The line closes soon after it takes the copy.
incident-snapshot-failed = Snapshot failed
incident-snapshot-failed-next = See the notice about the snapshot on this page. The line closes with the next good snapshot.
incident-purge-failed = Nightly deletions failed
incident-purge-failed-next = Check the disk and the rights of the data folder. The log of the container tells more. Pointsman tries again each night. The line closes when the deletions succeed.
incident-copy-still-there = Delivered on { $time }, the copy { $file } is still in the folder.
# $state is the one Pointsman last saw, $consumer is takes, keeps or unknown.
incident-copy =
    { $state ->
        [gone] { $consumer ->
            [takes] The copy { $file } was taken.
            [keeps] The copy { $file } is no longer there, although files stay there: somebody may have moved, renamed or deleted it.
           *[other] The copy { $file } is no longer there; it may already have been taken.
        }
        [changed] The copy { $file } has other content now.
       *[other] { $consumer ->
            [takes] The copy { $file } was left in the folder; it may have been taken since.
            [keeps] The copy { $file } was left in the folder, where files stay; somebody may already rely on it.
           *[other] The copy { $file } was left in the folder; it may already have been used.
        }
    }
incident-settle = Settle…
incident-settle-prompt = What became of the document there? Pointsman cannot check your answer.
incident-removed-there = Removed there
incident-removed-there-help = Pointsman may deliver the document there again.
incident-kept-there = Kept there
incident-kept-there-help = Pointsman goes on counting the copy as delivered.
incident-stays-there = It stays there…
incident-stays-there-prompt = Pointsman then no longer expects this copy to be taken. It goes on counting it as delivered.
incident-stays-there-confirm = The copy stays there
incident-settled = The incident is settled.
incident-already-closed = Nothing was changed: this incident was already closed.
incident-busy = Nothing was changed: the document is being routed, or another action on it is running. Try again in a moment.
incident-not-found = There is no such incident.
