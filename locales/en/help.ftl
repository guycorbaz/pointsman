# The long help of each setting, which its help button opens. The key is `help-` and the end
# of the key of the label in configurator.ftl. Every setting has `.what` (what it does),
# `.when` (when to change it) and `.safe` (the safe value when in doubt); a text, a number
# or a path also has `.example`. A sentence has at most 25 words.

# ---- Every object ----

help-label =
    .what = The name that people read on the pages of Pointsman. It has no effect on where the files go.
    .when = Change it at any time, for example when people do not recognise the name.
    .safe = Use a short name that says what this is for.
    .example = Accounting import, for a destination. Daily mail, for a queue.
help-id =
    .what = The name that Pointsman itself uses, for example in the configuration file and in the addresses of the pages.
    .when = Choose it when you add the object. It cannot change after the first save.
    .safe = Use the label in lowercase letters without accents, with hyphens instead of spaces.
    .example = accounting-import, for the label Accounting import.

# ---- A destination ----

help-destination-path =
    .what = The folder where Pointsman puts its copies. Write its path as the container of Pointsman sees it.
    .when = Change it when the receiving application looks for its files in another folder.
    .safe = Use the folder that the application already watches. It must exist, and it cannot be the folder of an input.
    .example = /nas/accounting/import, a whole path that starts with /.
help-destination-consumer =
    .what = Says what the receiving application does with the files it finds here. It changes the order of the copies and the words of the reports.
    .when = Change it once you know what happens to a file in this folder. The situations at the top of this form help you choose.
    .safe = Keep "{ configurator-destination-consumer-unknown }". Pointsman then says that a missing copy may already have been taken.
help-destination-taken-within =
    .what = How long the receiving application may leave a copy here. After that, Pointsman opens an incident. It never deletes or moves the copy.
    .when = Set it when a copy that stays here means that something is wrong. It only works where the application takes each file away, and it needs a marker file.
    .safe = Leave it empty. Pointsman then expects nothing. Otherwise, choose a delay longer than the application ever needs, from 1 to 43200 minutes.
    .example = 1440, which is one day.
help-destination-allow-delete =
    .what = Lets Pointsman delete copies here after a failed routing, or when a routing is undone or a document discarded. It deletes only its own copies that nobody changed. They are gone for good.
    .when = Tick it when the application takes the files away and nothing else uses this folder.
    .safe = Leave it off. Pointsman then leaves its copies in place until a person decides.
help-destination-marker =
    .what = A file that shows that the network share is mounted. Without it, Pointsman can take the empty folder below an unmounted share for the real one.
    .when = Use one for each folder on a network share. Create the empty file on the share yourself, then write its name here.
    .safe = Use a marker file. Leave this empty only when the folder is not on a network share.
    .example = .mounted, an empty file on the share.
help-destination-marker-place =
    .what = Says whether Pointsman looks for the marker file in the destination or in the folder above it. Without a marker file, this has no effect.
    .when = Choose "{ configurator-destination-marker-parent }" when the application picks up or removes files that it does not know.
    .safe = Choose "{ configurator-destination-marker-parent }" when that folder is on the same share. { help-marker-share }
# Above the place where a share is mounted, a marker is always there and shows nothing.
help-marker-share = A share mounted exactly at the destination needs another arrangement. Mount the folder above it instead, or use a subfolder of the share as the destination.
help-destination-staging =
    .what = A folder where Pointsman writes each copy before it moves it into the destination. Without it, unfinished copies lie in the destination, under names that start with a dot.
    .when = Use one when the application reads files whose name starts with a dot, or cannot ignore unfinished files.
    .safe = Create a folder beside the destination and write its path here. Both must be under the same mount, or Pointsman refuses to route here.
    .example = /nas/accounting/import-staging, beside /nas/accounting/import.
help-destination-choose-folder =
    .what = Lets a person choose one of the folders inside the destination for each document. A folder that somebody creates there can be chosen at once, without a change here.
    .when = Tick it when there is one folder per project or per client. A route can have only one such destination.
    .safe = Leave it off. Every copy then goes into the destination itself.
help-destination-subfolder =
    .what = The folder inside the chosen one that receives the copy. Pointsman creates it when it is missing, with the group and the file mode set below.
    .when = Set it when every project has its own folder for new documents.
    .safe = Leave it empty. The copy then goes into the chosen folder itself.
    .example = incoming, one name without any slash.
help-destination-exclude =
    .what = The names of the folders that the queue view does not show and that nobody can choose. In a pattern, a star stands for any characters.
    .when = Add a pattern for a folder that a server or another program creates, such as a recycle bin.
    .safe = Leave it empty. Pointsman then shows every folder, except links and names that start with a dot.
    .example = @eaDir, a folder that some file servers create. archive*, for every name that starts with archive.
help-destination-watches-subfolders =
    .what = Tells Pointsman that the application also picks up files in the folders inside this one. Pointsman then refuses a staging folder inside the destination.
    .when = Tick it when the application looks into subfolders.
    .safe = Tick it. It changes nothing else.
help-destination-collision =
    .what = Says what Pointsman does when another file has the same name here. When the very same file is already there, it counts as delivered.
    .when = Choose "{ configurator-destination-collision-refuse }" when the application needs the exact name.
    .safe = Keep "{ configurator-destination-collision-suffix }". The document arrives, and no file is lost.
help-destination-file-mode =
    .what = The permissions of each copy, in 3 or 4 octal digits. The last three stand for the owner, the group and everybody else.
    .when = Set it when the application cannot read or change the copies. Whether it can remove them depends on the rights of the folder.
    .safe = Leave it empty. The copies then get the usual permissions of new files.
    .example = 0664, so that the owner and the group may read and write, and everybody else may only read.
help-destination-file-group =
    .what = The number of the group that each copy belongs to. The file mode says whether this group may read or change them.
    .when = Set it when the application runs under another account and cannot use the copies.
    .safe = Leave it empty. The container of Pointsman must be a member of any group that you write here.
    .example = 100, if this is the number of the group on your system.
help-destination-copy-timeout =
    .what = The longest time for writing and checking one copy, and again for giving it its name. After that, Pointsman gives up the copy and the routing fails.
    .when = Raise it when large files or a slow share make good copies fail. It goes from 10 to 3600 seconds.
    .safe = Leave it empty to use 300 seconds, which is five minutes.
    .example = 900, which is fifteen minutes.

# ---- An input ----

help-input-path =
    .what = The folder where the files arrive. Pointsman copies each file into its own data folder, then deletes it here.
    .when = Change it when your scanner or your programs save their files in another folder.
    .safe = Use a folder that serves for nothing else, since Pointsman empties it. Pointsman must have the right to write there.
    .example = /nas/documents/scans, a whole path that starts with /.
help-input-queue =
    .what = The queue where the documents from this folder wait for a person.
    .when = Choose another queue to keep these documents apart, for example a large batch of old scans.
    .safe = Choose the queue of your daily documents. One queue is enough for most uses.
help-input-scan-interval =
    .what = The time that Pointsman waits before it looks at the folder again. With a shorter time, it sees new files sooner.
    .when = Raise it when the share is slow.
    .safe = Leave it empty to use 10 seconds.
    .example = 30, for two looks each minute.
help-input-quiet-period =
    .what = The time that a file must stay unchanged before Pointsman takes it. A scanner may still be writing a file that changes.
    .when = Raise it when a synchronisation tool fills the folder. Such a tool can pause in the middle of a file.
    .safe = Leave it empty to use 60 seconds. A longer time is also safe: the documents only appear later.
    .example = 600, which is ten minutes, for a folder that a synchronisation tool fills.
help-input-check-complete =
    .what = Pointsman checks that each PDF or JPEG file has its proper end. It does not check other types of files.
    .when = Turn it off only when files that you can open normally stay in the folder as "possibly incomplete".
    .safe = Leave it on.
help-input-reappear =
    .what = The number of days during which Pointsman deletes an identical file that a synchronisation tool puts back. It first checks that it still has its own copy.
    .when = Raise it when deleted files come back after a longer time. It goes up to 90 days.
    .safe = Leave it empty to use 7 days.
    .example = 30, for a computer that synchronises once a month.
help-input-ignore =
    .what = The names of the files that Pointsman must not take. In a pattern, a star stands for any characters.
    .when = Add a pattern when another program puts its own files into this folder.
    .safe = Leave it empty. Pointsman always leaves alone the files whose name starts with a dot or with ~$.
    .example = *.tmp, for every file whose name ends with .tmp.

# ---- An entry ----

help-entry-description =
    .what = One line that explains this choice to the person who sorts the documents.
    .when = Change it when people hesitate between two entries.
    .safe = Say which documents belong here, and where they go.
    .example = Invoice or receipt: accounting import and archive
help-entry-queue =
    .what = The queue where people see this choice. An entry belongs to one queue only.
    .when = Choose another queue when this choice is for other documents. To offer it in two queues, add one entry in each.
    .safe = For a first choice, choose the queue that your input fills. For a second one, choose the queue that another entry opens.
help-entry-does =
    .what = Says what happens when a person chooses this entry. It copies the document, or it moves the document to another queue, where the person goes on.
    .when = Open another queue when one queue would need too many entries. The second queue then offers the more precise choices.
    .safe = Keep "{ configurator-entry-does-route }". An entry that opens a queue copies nothing, and the document can be sent back.
help-entry-opens =
    .what = The queue where the document goes when a person chooses this entry. It keeps its place by age there, and any copies that were already delivered.
    .when = Change it when another queue offers the choices that follow. The queue must exist, and cannot be the one that offers this entry.
    .safe = Choose a queue that already has entries of its own. Without entries, a document can only be sent back or discarded there.
help-entry-route =
    .what = The destinations that receive a copy when a person chooses this entry. The last step releases the original, and the document leaves the queue.
    .when = Add a copy step when one more folder needs these documents.
    .safe = Start with one copy step. You can add others later.

# ---- The settings ----

help-settings-min-free =
    .what = The free space to keep on the disk that holds the data folder of Pointsman. When less is free, documents already in the queues can still be routed.
    .when = Raise it when other programs need space on the same disk. It goes from 100 to 1048576 MiB.
    .safe = Use 1024, which is 1 GiB.
    .example = 5120, which is 5 GiB.
help-settings-snapshot =
    .what = Pointsman writes the snapshot into its own data folder. Your backup must then copy it to another device: a snapshot on the same disk is not a backup.
    .when = Turn it off only if you accept losing the waiting documents when the data folder is lost.
    .safe = Leave it on.
help-settings-snapshot-at =
    .what = The time of day when Pointsman writes the snapshot. It follows the clock of the container, which may show another time zone than yours. The nightly deletions start right after the snapshot, and at this time when the snapshot is off.
    .when = Change it so that the snapshot is finished before your backup starts.
    .safe = Use 02:30, and start your backup later, for example at 04:00.
    .example = 23:15, for a quarter past eleven in the evening.
help-settings-purge =
    .what = Each night after the snapshot, Pointsman deletes the originals, the fingerprints and the journal events whose period is over. It never touches the copies that it delivered. Nothing brings back what was deleted.
    .when = Turn it on once you have decided how long documents may stay here. Pointsman first tells how many originals the next night would delete.
    .safe = Leave it off until you are sure of the three periods.
help-settings-originals =
    .what = The file as it was taken. While Pointsman has it, the history can open it, undo its routing or return it to its queue. Afterwards, the history only tells what became of the document.
    .when = Shorten it when personal documents must not stay long. It goes from 7 to 36500 days.
    .safe = Use 90, about three months.
    .example = 30, to keep originals for a month.
help-settings-fingerprints =
    .what = A fingerprint is a number computed from the content of a file. It tells Pointsman that a file was sent before, also after its original was deleted. Nobody can rebuild the file from it.
    .when = Lengthen it when the same documents may come back after more than a year. It goes from 7 to 36500 days, and must be longer than the period of the originals.
    .safe = Use 365, one year.
    .example = 730, for two years.
help-settings-journal =
    .what = The journal tells who did what, and when, with the names of the files. The history is made from it. What still waits, or has an open incident, stays as long as needed.
    .when = Lengthen it when you must be able to answer for older routings. It goes from 7 to 36500 days.
    .safe = Use 365, one year.
    .example = 730, for two years.
help-settings-mail-host =
    .what = The mail server takes the emails of Pointsman and delivers them. It is the only server that Pointsman ever connects to.
    .when = Fill it in to receive an email when an incident opens. Empty every field of the mail server to send no email: the emails that wait are then dropped.
    .safe = Leave it empty until you know the mail server, its port and an account on it.
    .example = mail.example.org, without a port and without a slash.
help-settings-mail-port =
    .what = The port on which the mail server takes emails from programs. It goes from 1 to 65535.
    .when = Change it when the provider of the mail server names another port.
    .safe = Use 587 with STARTTLS, and 465 with TLS from the start.
    .example = 465, for a server that encrypts from the start.
help-settings-mail-security =
    .what = With STARTTLS, the connection starts in clear and is encrypted before Pointsman sends a name, a password or an email. With TLS, it is encrypted from the first byte. Pointsman checks the certificate of the server against the authorities that the system knows. It refuses a certificate that the server signed itself.
    .when = Choose what the provider of the mail server asks for. A wrong choice often shows as a server that does not answer.
    .safe = Use STARTTLS with the port 587.
help-settings-mail-user =
    .what = The name of the account that may send through the mail server. Its password is not part of the configuration: you set it below this form.
    .when = Fill it in when the mail server asks for a sign-in, as most do.
    .safe = Use an account made for Pointsman alone.
    .example = pointsman@example.org, or the name that the provider gave you.
help-settings-mail-sender =
    .what = The address that shows as the sender of every email. Many mail servers accept only the address of the account that signs in.
    .when = Change it when the mail server refuses the emails because of their sender.
    .safe = Use the address of the account that signs in.
    .example = pointsman@example.org, the address of an account made for Pointsman.
help-settings-mail-recipient =
    .what = The one address that receives every email of Pointsman. An email tells that an incident opened, and of which kind. It names no document.
    .when = Change it when another person looks after Pointsman.
    .safe = Use an address that somebody reads every day.
    .example = admin@example.org, or the address of a shared mailbox.
help-settings-alert-kinds =
    .what = Pointsman sends one email when an incident of a ticked kind opens, and never a second one for the same incident. An incident that was already open when you ticked its kind sends nothing. An incident that closes before its email left sends nothing either.
    .when = Tick a kind when nobody would see such an incident in time on the incidents page.
    .safe = Keep the four kinds that are ticked at first: not routed, undo not finished, snapshot failed and copy not taken.
help-settings-alert-language =
    .what = The language of every email. The pages follow the language of each browser, and an email has no browser to follow.
    .when = Choose the language of the person who reads the emails.
    .safe = Either one: it changes only the words.
help-settings-alert-arrival =
    .what = When Pointsman has taken new documents into a queue, it sends one email that tells how many documents wait, the older ones included. Files that arrive together are announced by one email, not by one email each. No email leaves when the new documents were all sent or discarded before it was due. Without a mail server, nothing is sent.
    .when = Leave it ticked when nobody opens Pointsman every day. Untick it when the queues are looked at anyway.
    .safe = Ticked. The documents that arrive while the box is not ticked are never announced, also after you tick it again.
help-settings-alert-arrival-pause =
    .what = The least time, in minutes, between two emails about new documents, from 1 to 10080, which is one week. The first new documents are announced at once. Those that arrive during the pause are announced together, by one email, at the end of the pause. That email tells how many documents wait at that moment.
    .when = Raise it when documents arrive all day long and one email a day is enough. Lower it when a document must be handled soon after it arrives.
    .safe = 60 minutes, which an empty field also gives.
    .example = 60 for at most one email an hour, 1440 for at most one a day.
help-settings-address =
    .what = The address under which people open Pointsman in a browser. With it, the email about an incident links to the incidents page. The email about new documents and a test email link to the overview. A link names no document and no incident.
    .when = Fill it in to open Pointsman from an email. The address must hold no user name and no password, because every email shows it.
    .safe = Leave it empty if the address itself should stay inside your network.
    .example = https://pointsman.example.org, or http://nas.example.org:8080 without encryption.

# ---- The three situations of a destination ----

# `.sign` says how to recognise the situation. The others give the reason of an advised
# value, or the advice itself, for one setting.
situation-takes = The application takes the files away
    .sign = A file disappears from the folder some time after it arrives: the application imports it, then removes it.
    .consumer = Pointsman then delivers here first, and reports a missing copy as taken.
    .allow-delete = Tick it only if nothing else uses this folder. Otherwise, leave it off: somebody may rely on a copy that Pointsman would delete.
    .marker-place = The application may also remove files that it does not know. It does not touch a marker in the folder above, which must be on the same share. { help-marker-share }
situation-keeps = The folder keeps the files
    .sign = The files stay where Pointsman puts them, as in a filing folder. People or programs read them there.
    .consumer = When you undo a routing, Pointsman then reminds you that somebody may already rely on the copy.
    .allow-delete = Leave it off, since somebody may already rely on the copy. Pointsman then leaves it in place until a person decides.
    .marker-place = Nothing removes files from this folder, so the marker is safe there.
situation-unknown = The behaviour is not known
    .sign = You do not know what the application does with the files. Send one test file, watch what happens to it, then choose one of the situations above.
    .consumer = Pointsman then says that a missing copy may already have been taken, and claims nothing more.
    .allow-delete = Leave it off until you know. A deleted copy is gone for good.
    .marker-place = The marker is safe there, whatever the application does. That folder must be on the same share. { help-marker-share }
# Shown once, after the three situations.
situation-staging = In every situation, use one if the application reads files whose name starts with a dot, or cannot ignore unfinished files. Create it beside the destination, under the same mount.
