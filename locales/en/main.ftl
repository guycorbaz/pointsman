app-name = Pointsman
app-version = Version { $version }
nav-label = Main navigation
nav-configuration = Configuration
nav-history = History
nav-incidents = Incidents
nav-needs-attention = needs attention
request-cross-site-refused = This change was refused because it did not come from a Pointsman page. Nothing changed. Reload the page and try again.
server-unreachable = Pointsman does not answer. Check the network, then look in "History" whether the document was routed.
error-title = Error
error-internal = Pointsman could not complete this request because of an internal error. The log of the container tells more.

# $month is m1 to m12; $time is written HH:MM.
date =
    { $day } { $month ->
        [m1] Jan
        [m2] Feb
        [m3] Mar
        [m4] Apr
        [m5] May
        [m6] Jun
        [m7] Jul
        [m8] Aug
        [m9] Sep
        [m10] Oct
        [m11] Nov
       *[m12] Dec
    } { $year }
date-time = { date }, { $time }

age-now = less than 1 minute
age-minutes =
    { $count ->
        [one] 1 minute
       *[other] { $count } minutes
    }
age-hours =
    { $count ->
        [one] 1 hour
       *[other] { $count } hours
    }
age-days =
    { $count ->
        [one] 1 day
       *[other] { $count } days
    }

# $value already has the decimal mark of the language.
size =
    { $value } { $unit ->
        [gib] GiB
        [mib] MiB
        [kib] KiB
       *[b] B
    }

# ---- Notices of every page ----

data-space-low = Pointsman's data folder has { $free } left. Below { $threshold }, Pointsman takes no new file.
data-space-paused = Pointsman's data folder has only { $free } left, so Pointsman takes no new file. Documents already in queues can still be routed.
snapshot-failed = Last night's snapshot failed ({ $reason }). The last good snapshot is from { $time }.
snapshot-failed-none-yet = The snapshot failed ({ $reason }). There is no good snapshot yet.
snapshot-failed-low-space = not enough space
snapshot-failed-io-error = the data folder cannot be read or written
snapshot-failed-document-missing = the stored file of a document is missing or damaged
snapshot-failed-other = internal error
restore-held-notice =
    { $count ->
        [one] 1 document is held after a restore. It needs a check before routing.
       *[other] { $count } documents are held after a restore. Each needs a check before routing.
    }
