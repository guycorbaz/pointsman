# The emails. They name no document, queue, folder or destination: only a kind and a count.
alert-incident-subject = Pointsman: { $kind }
alert-incident =
    { $count ->
        [one] Pointsman opened an incident: { $kind }.
       *[other] Pointsman opened { $count } incidents: { $kind }.
    }
alert-incident-next = The incidents page of Pointsman tells what it is about, and what to do.
alert-incident-link = Open the incidents page: { $link }
alert-kind-correction-needed = the records of a receiving application need a correction
alert-kind-undo-incomplete = an undo did not finish
alert-kind-route-not-completed = a document was not routed
alert-kind-routing-overdue = a routing takes too long
alert-kind-copy-not-taken = a copy was not taken in time
alert-kind-snapshot-failed = the nightly snapshot failed
alert-kind-purge-failed = the nightly deletions failed
alert-arrival-subject = Pointsman: new documents wait
alert-arrival =
    { $count ->
        [one] New documents arrived. One document waits in Pointsman.
       *[other] New documents arrived. { $count } documents wait in Pointsman.
    }
alert-arrival-link = Open Pointsman: { $link }
alert-digest-subject = Pointsman: what waits
alert-digest-nothing = Nothing waits in Pointsman: no document, no file left in an input folder and no open incident.
alert-digest-intro = This is what waits in Pointsman at this moment.
alert-digest-documents =
    { $count ->
        [0] No document waits.
        [one] One document waits.
       *[other] { $count } documents wait.
    }
alert-digest-held =
    { $count ->
        [one] One of them is held.
       *[other] { $count } of them are held.
    }
alert-digest-files =
    { $count ->
        [0] No file is left in an input folder.
        [one] One file is in an input folder and was not taken:
       *[other] { $count } files are in the input folders and were not taken:
    }
alert-digest-incidents =
    { $count ->
        [0] No incident is open.
        [one] One incident is open:
       *[other] { $count } incidents are open:
    }
alert-digest-incident = { $count }: { $kind }
alert-digest-link = Open the overview of Pointsman: { $link }
alert-test-subject = Pointsman: test email
alert-test = This is the test email that you asked for. The mail server accepted it, so the emails of Pointsman can reach you.
alert-test-link = Open Pointsman: { $link }
alert-footer = Pointsman sent this email by itself. It names no document on purpose.
