# An entry that opens another queue, and the way back.

# Under the description of the entry.
move-entry-opens = opens { $queue }
move-done = Now in { $queue }. Nothing was copied.
move-sent-back = Back in { $queue }. Nothing was copied.
move-came-from = This document came from { $queue }.
move-send-back = Send back to { $queue }
move-outdated = Nothing was changed: the document or the configuration changed meanwhile. This is the current state.
move-busy = Nothing was changed: this document is being routed, or another action on it is running. Look at the document again.
move-claimed = Nothing was changed: this document is open on another screen.
move-config-invalid = Nothing was changed. The active configuration has errors, so Pointsman moves nothing until they are fixed.
