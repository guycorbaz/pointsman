app-name = Pointsman
app-version = Version { $version }
home-tagline = Pointsman sends each incoming file to the right folders.
nav-label = Main navigation
nav-configuration = Configuration
request-cross-site-refused = This change was refused because it did not come from a Pointsman page. Nothing changed. Reload the page and try again.
error-title = Error
error-internal = Pointsman could not complete this request because of an internal error. The log of the container tells more.

# $month is m1 to m12; $time is written HH:MM.
date-time =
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
    } { $year }, { $time }
