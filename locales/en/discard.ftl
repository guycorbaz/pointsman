# ---- The confirmation of a discard ----

discard-ask = Discard…
discard-title = Discard a document
discard-prompt = The document leaves its queue. Nothing is sent.
discard-kept = The document can come back from the history: Pointsman keeps its original.
discard-kept-days = The document can come back from the history: Pointsman keeps its original for at least { $days } days.
discard-copies = This is what happens to each copy already delivered:
discard-confirm = Discard this document
discard-copy-uncertain = { $destination }: Pointsman does not know whether the copy arrived. It checks first, and discards nothing while it does not know.
discard-copy-unconfirmed = { $destination }: Pointsman does not know whether the copy arrived. It checks first. If it finds no trace of the copy, it discards the document all the same: a copy may then stay in that folder, wherever it is now.
discard-copy-already-there = { $destination }: the same file was there before Pointsman. Pointsman will leave it.

# ---- Why nothing was discarded ----

discard-refused-destinations = Not discarded. Pointsman must reach every destination that received a copy. The document stays in its queue. Not ready:
discard-refused-config-invalid = Not discarded. The active configuration has errors, so Pointsman cannot check the copies of this document. The document stays in its queue.
discard-removal-failed = Not discarded. Pointsman could not remove the copy in { $destination }. The document stays in its queue. Copies already removed stay removed.
discard-busy = Nothing was discarded: this document is being routed, or another action on it is running. Look at the document again.
discard-outdated = Nothing was changed: the document was discarded or returned meanwhile. This page shows its current state.

# ---- A discard, and the return of its document ----

discard-done = { $file } discarded.
discard-done-link = See the discard, or take it back
discard-told = { $file } discarded on { $time } by { $actor }.
discard-outcome-already-present = { $destination }: the same file was there before Pointsman; left in place
discard-return = Return to its queue
discard-return-short = Return to its queue…
discard-returned = Returned to its queue on { $time } by { $actor }.
discard-open-document = Open the document
discard-back = The document is back in its queue.
discard-return-busy = Nothing was changed: another action on the document is running. Try again in a moment.
discard-return-expired = Nothing was changed: the original has expired, so the document cannot return to its queue.
discard-not-found = There is no such discard.
return-refused-no-queue = Not returned. The queue that the document left and the queue of its input are both gone from the configuration, so the document has nowhere to return. It stays discarded.
return-refused-config-invalid = Not returned. The active configuration has errors, so Pointsman returns nothing until they are fixed. The document stays discarded.

# ---- The history ----

history-discarded = Discarded
history-outcome-discarded = out of its queue
history-outcome-returned = returned on { $time } by { $actor }

# ---- A document with the content of a discarded one ----

document-held-duplicate-discarded-title = Held: same content discarded before
document-held-duplicate-discarded = The same content was discarded on { $time } by { $actor } (file { $file }). Check that you want this one.
document-held-discard-link = See the discard
document-held-discarded-confirm-prompt = Route to { $entry } although the same content was discarded?
