app-name = Pointsman
app-version = Version { $version }
home-tagline = Pointsman envoie chaque fichier entrant dans les bons dossiers.
nav-label = Navigation principale
nav-configuration = Configuration
request-cross-site-refused = Cette modification a été refusée, car elle ne venait pas d'une page de Pointsman. Rien n'a changé. Rechargez la page et réessayez.
error-title = Erreur
error-internal = Pointsman n'a pas pu traiter cette demande à cause d'une erreur interne. Le journal du conteneur en dit plus.

# $month is m1 to m12; $time is written HH:MM.
date-time =
    { $day } { $month ->
        [m1] janv.
        [m2] févr.
        [m3] mars
        [m4] avr.
        [m5] mai
        [m6] juin
        [m7] juil.
        [m8] août
        [m9] sept.
        [m10] oct.
        [m11] nov.
       *[m12] déc.
    } { $year }, { $time }
