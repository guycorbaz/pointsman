# ---- First run ----

firstrun-title = Set up Pointsman
firstrun-help = Add these in order, or import a configuration file. An input needs a queue. An entry needs a queue, and either a destination or another queue to open.
firstrun-destination = Add a destination
firstrun-queue = Add a queue
firstrun-input = Add an input
firstrun-entry = Add an entry and its route
firstrun-done = done
firstrun-next = Next
firstrun-or-import = Or import a configuration file
firstrun-ready = Pointsman is ready. A document dropped into { $input } appears in its queue once it has stopped changing for the time set for that folder.
firstrun-open-queue = Open { $queue }

# ---- The sections ----

configurator-sections = Configuration sections
configurator-exchange = Import and export
configurator-path = The path of a document
configurator-path-input = A file arrives in this folder. Pointsman takes it once it no longer changes.
configurator-path-queue = The document waits here for a person.
configurator-path-entry = The person chooses one of the entries that the queue offers. An entry may also open another queue, where the next choice waits.
configurator-path-destination = Each destination in the route of this entry receives a copy.
configurator-destination-intro = A destination is a folder that receives copies of the documents. The route of an entry says which destinations get a copy.
configurator-queue-intro = A queue holds the documents that wait for a choice. The inputs and the entries of other queues fill it, and its own entries are the choices that it offers.
configurator-input-intro = An input is a folder that Pointsman takes files from. Each input puts its documents into one queue.
configurator-entry-intro = An entry is a choice that a queue offers. Its route names the destinations that receive a copy of the document, or it opens another queue and copies nothing.
configurator-destination-list = Destinations
configurator-destination-add = Add a destination
configurator-destination-none = No destination yet.
configurator-queue-list = Queues
configurator-queue-add = Add a queue
configurator-queue-none = No queue yet.
configurator-input-list = Inputs
configurator-input-add = Add an input
configurator-input-none = No input yet.
configurator-entry-list = Entries
configurator-entry-add = Add an entry
configurator-entry-none = No entry yet.
configurator-entry-up = Move { $entry } up
configurator-entry-down = Move { $entry } down
configurator-destination-tag-takes = takes files
configurator-destination-tag-keeps = keeps files
configurator-destination-tag-unknown = not known
configurator-destination-tag-removes = removes without asking
configurator-destination-tag-choose-folder = folder chosen each time
configurator-entry-tag-opens = opens a queue

# ---- Saving a form ----

configurator-save = Save
configurator-remove = Remove
configurator-saved = Saved. Active revision is now { $number }.
configurator-warnings-title =
    { $count ->
        [one] 1 warning. It does not prevent anything from being saved.
       *[other] { $count } warnings. They do not prevent anything from being saved.
    }
configurator-errors-summary =
    { $count ->
        [one] The configuration was not saved. Fix 1 error:
        [1000] The configuration was not saved. Fix 1,000 errors or more. The first 1,000 found:
       *[other] The configuration was not saved. Fix { $count } errors:
    }
# $place is a field, or another object.
configurator-finding = { $place }: { $message }
configurator-object = { $object } { $name }
configurator-object-step = { $place }, step { $number }
configurator-not-found = The active configuration has no such object. It may have been removed or renamed. Go back to the configuration page and choose from its lists.
configurator-form-unreadable = This form could not be read. Nothing was saved. Open the form again.

# ---- The forms ----

configurator-form-title = { $object } · { $name }
configurator-destination-title = Destination
configurator-destination-new = New destination
configurator-queue-title = Queue
configurator-queue-new = New queue
configurator-input-title = Input
configurator-input-new = New input
configurator-entry-title = Entry
configurator-entry-new = New entry
# The long help of a setting: its texts are in help.ftl.
configurator-help-button = Help: { $label }
configurator-help-close = Close
configurator-help-when = When to change it:
configurator-help-safe = When in doubt:
configurator-help-example = Example:
configurator-situations = Which settings suit the receiving application?
configurator-situations-help = Find the situation that looks like yours, then choose the settings below yourself. Nothing here changes the form.
configurator-choose = Choose…
configurator-label = Label
configurator-label-help = The name shown, on one line of at most 80 characters.
configurator-label-optional = Label (optional)
configurator-label-optional-help = The name shown, on one line of at most 80 characters. The id shows when it is empty.
configurator-id = Id
configurator-id-help = Lowercase letters, digits and single hyphens. It cannot change after the first save.
configurator-id-fixed = Id
configurator-id-fixed-help = An id cannot change after the first save.

configurator-destination-path = Folder
configurator-destination-path-help = The folder that receives the copies. Pointsman never creates it.
configurator-destination-consumer = What happens to files here
configurator-destination-consumer-takes = The receiving application takes each file away
configurator-destination-consumer-keeps = Files stay in the folder
configurator-destination-consumer-unknown = Not known
configurator-destination-consumer-help = Pointsman uses this to word its reports and to choose the order of the copies. When unsure, keep "Not known": Pointsman then treats every copy here as possibly taken.
configurator-destination-taken-within = Expect each file to be taken within (minutes, optional)
configurator-destination-taken-within-help = When a copy is still here after this delay, Pointsman shows it on the incidents page. It never deletes the copy. Leave empty for no delay.
configurator-destination-allow-delete = Pointsman may remove its own unchanged copies here without asking
configurator-destination-allow-delete-help = Only after a failed routing, or when a routing is undone or a document discarded. Leave it off if anything besides the receiving application relies on files here. When off, Pointsman leaves the copy and asks a person.
configurator-destination-marker = Marker file (optional)
configurator-destination-marker-help = While the marker file is missing, Pointsman refuses to route here: it shows the share is not mounted. If the receiving application picks up or removes unknown files, put the marker in the folder above.
configurator-destination-marker-place = Where the marker file is
configurator-destination-marker-inside = In this folder
configurator-destination-marker-parent = In the folder above it
configurator-destination-marker-resolved = Pointsman looks for { $path }
configurator-destination-staging = Staging folder (optional)
configurator-destination-staging-help = Pointsman writes each copy here first and moves it into the destination only when it is complete and verified. Use a folder next to the destination, not inside it, if the receiving application also looks into subfolders.
configurator-destination-advanced = Advanced
configurator-destination-choose-folder = A person chooses a folder here for each document
configurator-destination-choose-folder-help = The queue view then shows the folders inside the destination, as they are at that moment. Pointsman never creates, renames or deletes them.
configurator-destination-subfolder = Subfolder of the chosen folder (optional)
configurator-destination-subfolder-help = The copy goes into this subfolder. Pointsman creates it when it is missing. Leave empty to deliver into the chosen folder itself.
configurator-destination-exclude = Folders that nobody can choose (optional)
configurator-destination-exclude-help = One pattern per line, such as archive*. Names that start with a dot are never shown.
configurator-destination-watches-subfolders = The application also looks into subfolders
configurator-destination-watches-subfolders-help = Tick this if the receiving application also picks up files in subfolders. Pointsman then refuses a staging folder inside the destination.
configurator-destination-collision = When a file with the same name is already there
configurator-destination-collision-suffix = Add a number: invoice (2).pdf
configurator-destination-collision-refuse = Do not deliver: the routing fails
configurator-destination-collision-help = Pointsman never overwrites a file. Choose "Do not deliver" if the receiving application cannot cope with a changed name.
configurator-destination-file-mode = File mode (optional)
configurator-destination-file-mode-help = Permissions given to each copy, so the receiving application can read or change it. Removing it depends on the rights of the folder. Leave empty to keep Pointsman's default.
configurator-destination-file-group = File group (optional)
configurator-destination-file-group-help = Numeric group given to each copy. Pointsman's container must belong to it.
configurator-destination-copy-timeout = Time limit per copy (seconds)
configurator-destination-copy-timeout-help = A copy that takes longer fails, so a share that stopped answering does not block every routing.

configurator-input-path = Folder
configurator-input-path-help = The folder that Pointsman takes files from. Its subfolders are not watched.
configurator-input-queue = Queue
configurator-input-queue-help = The queue that the documents enter.
configurator-input-scan-interval = Time between two looks at the folder (seconds)
configurator-input-scan-interval-help = From 2 to 3600.
configurator-input-quiet-period = Time without change before a file is taken (seconds)
configurator-input-quiet-period-help = From 5 to 86400. Choose a longer time for a folder that a synchronisation tool fills.
configurator-input-check-complete = Check that PDF and JPEG files are complete
configurator-input-check-complete-help = A file that does not end like a complete file stays in the input and is checked again at each scan. A scan or upload still in progress is therefore not taken.
configurator-input-reappear = Delete again a file that comes back within (days)
configurator-input-reappear-help = Some sync tools put a deleted file back. Pointsman deletes such a file again, without a new document, if it is identical to one it took. 0 turns this off.
configurator-input-ignore = File names to leave alone (optional)
configurator-input-ignore-help = One pattern per line, such as *.tmp.

configurator-entry-description = One-line description
configurator-entry-description-help = Shown under the label in the queue view, at most 200 characters.
configurator-entry-queue = Queue
configurator-entry-queue-help = The queue that offers this entry.
configurator-entry-does = What this entry does
configurator-entry-does-route = Copy the document
configurator-entry-does-open = Open another queue
configurator-entry-does-help = Either it copies the document to the destinations of its route, or it moves the document to another queue for a second choice. It never does both: leave the other part at "Choose…".
configurator-entry-opens = Queue to open
configurator-entry-opens-help = The queue where the document waits for the next choice. Nothing is copied.
configurator-entry-route = Route
configurator-entry-route-help = What happens to a document for which this entry is chosen, in this order. Each destination appears at most once.
configurator-route-step = Step { $number }: copy to
configurator-route-up = Move step { $number } up
configurator-route-down = Move step { $number } down
configurator-route-remove = Remove step { $number }
configurator-route-add-copy = Add a copy step
configurator-route-release = Release the original

configurator-settings = Settings
configurator-settings-help = The free space to keep, the nightly snapshot, how long things are kept, and the emails. They apply to all inputs, queues, entries and destinations together.
configurator-settings-open = Change the settings
configurator-settings-min-free = Minimum free space for Pointsman's data (MiB)
configurator-settings-min-free-help = Below this, Pointsman takes no new file and skips the nightly snapshot. A warning shows below twice this value.
configurator-settings-snapshot = Write a snapshot each night
configurator-settings-snapshot-help = A consistent copy of Pointsman's database and documents, for your backup to save. The restore procedure uses it.
configurator-settings-snapshot-at = Snapshot time
configurator-settings-snapshot-at-help = Local time of the container, written HH:MM.
configurator-settings-snapshot-off = Without a snapshot, a lost data folder loses every document still waiting. Turn it on again, unless you accept this loss.
configurator-settings-purge = Delete each night what was kept long enough
configurator-settings-purge-help = Without this, Pointsman keeps everything, and the three periods below change nothing.
configurator-settings-originals = Keep originals for (days)
configurator-settings-originals-help = Counted from the routing or the discard of the document. A waiting document always keeps its original.
configurator-settings-fingerprints = Recognise the same content for (days)
configurator-settings-fingerprints-help = For this long after its last routing or discard, the same content is held when it comes again. This must be longer than the period of the originals.
configurator-settings-journal = Keep the journal for (days)
configurator-settings-journal-help = At least as long as the originals. A document leaves the history with its last journal event.
configurator-settings-mail = Mail server
configurator-settings-mail-host = Name of the mail server
configurator-settings-mail-host-help = The server that sends the emails of Pointsman. Leave every field of the mail server empty to send no email.
configurator-settings-mail-port = Port
configurator-settings-mail-port-help = Usually 587 with STARTTLS, and 465 with TLS from the start.
configurator-settings-mail-security = Encryption
configurator-settings-mail-security-help = Pointsman never sends an email without encryption, and always checks the certificate of the server.
configurator-settings-mail-security-starttls = STARTTLS: encrypted before anything is sent
configurator-settings-mail-security-tls = TLS from the start
configurator-settings-mail-user = User name
configurator-settings-mail-user-help = The name that signs in to the mail server. Leave empty when the server asks for none. The password is set below this form.
configurator-settings-mail-sender = Sender address
configurator-settings-mail-sender-help = The address that the emails come from. The mail server must accept it.
configurator-settings-mail-recipient = Recipient address
configurator-settings-mail-recipient-help = The one address that receives every email.
configurator-settings-alerts = Emails
configurator-settings-alert-kinds = Incidents that send an email
configurator-settings-alert-kinds-help = One email for each incident of a ticked kind, when it opens. An email names no document.
configurator-settings-alert-language = Language of the emails
configurator-settings-alert-language-help = An email has one language, whatever the browser of the person who reads it.
configurator-settings-alert-language-en = English
configurator-settings-alert-language-fr = French
configurator-settings-alert-arrival = Send an email when new documents arrive
configurator-settings-alert-arrival-help = One email that tells how many documents wait. It names no document.
configurator-settings-alert-arrival-pause = Pause between two emails about new documents (minutes)
configurator-settings-alert-arrival-pause-help = At most one such email in this time. Leave empty for 60 minutes.
configurator-settings-digest-days = Days of the digest
configurator-settings-digest-days-help = On each ticked day, one email tells how many documents, files and incidents wait. It names no document. With no day ticked, no digest is sent.
configurator-settings-digest-day-mon = Monday
configurator-settings-digest-day-tue = Tuesday
configurator-settings-digest-day-wed = Wednesday
configurator-settings-digest-day-thu = Thursday
configurator-settings-digest-day-fri = Friday
configurator-settings-digest-day-sat = Saturday
configurator-settings-digest-day-sun = Sunday
configurator-settings-digest-at = Time of the digest
configurator-settings-digest-at-help = Local time of the container, written HH:MM. Leave empty for 07:00.
configurator-settings-address = Address of Pointsman
configurator-settings-address-help = The address that people type to open Pointsman. With it, each email holds a link to Pointsman. Leave empty for emails without a link.
configurator-mail-password = Password of the mail server
configurator-mail-password-help = The password is kept in the database of Pointsman, apart from the configuration: no export holds it, and no page shows it. It is not encrypted there, and the nightly snapshot holds it as well.
configurator-mail-password-stored = A password is stored.
configurator-mail-password-none = No password is stored.
configurator-mail-password-new = New password
configurator-mail-password-set = Set or replace the password
configurator-mail-password-remove = Remove the password
configurator-mail-test = Test email
configurator-mail-test-help = Pointsman sends one email to the recipient, with the settings as they are saved and the stored password. Save the form above first.
configurator-mail-test-send = Send a test email
mail-password-set = The password of the mail server is stored.
mail-password-removed = The password of the mail server is removed.
mail-password-empty = Nothing was changed: the password field was empty. Type the password, then choose “Set or replace the password”.
mail-password-too-long = Nothing was changed: the password is longer than 1024 bytes. Check what you typed.
mail-test-sent = The mail server accepted the test email. Look for it in the mailbox of the recipient.
mail-test-no-server = No email was sent: the settings name no mail server. Fill in the mail server, save, then send the test email again.
mail-test-failed = The test email was not sent: { $reason }. Check the mail server, its settings and the password, then try again.
