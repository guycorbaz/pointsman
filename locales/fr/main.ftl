app-name = Pointsman
app-version = Version { $version }
nav-label = Navigation principale
nav-configuration = Configuration
nav-history = Historique
nav-incidents = Incidents
nav-needs-attention = demande votre attention
request-cross-site-refused = Cette modification a été refusée, car elle ne venait pas d'une page de Pointsman. Rien n'a changé. Rechargez la page et réessayez.
server-unreachable = Pointsman ne répond pas. Vérifiez le réseau, puis regardez dans « Historique » si le document a été envoyé.
error-title = Erreur
error-internal = Pointsman n'a pas pu traiter cette demande à cause d'une erreur interne. Le journal du conteneur en dit plus.

# $month is m1 to m12; $time is written HH:MM.
date =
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
    } { $year }
date-time = { date }, { $time }

age-now = moins d'une minute
age-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
age-hours =
    { $count ->
        [one] { $count } heure
       *[other] { $count } heures
    }
age-days =
    { $count ->
        [one] { $count } jour
       *[other] { $count } jours
    }

# $value already has the decimal mark of the language.
size =
    { $value } { $unit ->
        [gib] Gio
        [mib] Mio
        [kib] Kio
       *[b] o
    }

# ---- Notices of every page ----

data-space-low = Le dossier de données de Pointsman n'a plus que { $free } de libre. En dessous de { $threshold }, Pointsman ne prend plus de nouveau fichier.
data-space-paused = Le dossier de données de Pointsman n'a plus que { $free } de libre ; Pointsman ne prend donc plus de nouveau fichier. Les documents déjà en file peuvent encore être envoyés.
snapshot-failed = L'instantané de cette nuit a échoué ({ $reason }). Le dernier instantané réussi date du { $time }.
snapshot-failed-none-yet = L'instantané a échoué ({ $reason }). Il n'existe encore aucun instantané réussi.
snapshot-failed-low-space = espace insuffisant
snapshot-failed-io-error = le dossier de données ne peut pas être lu ou écrit
snapshot-failed-document-missing = le fichier enregistré d'un document est absent ou abîmé
snapshot-failed-other = erreur interne
restore-held-notice =
    { $count ->
        [one] { $count } document est retenu après une restauration. Il doit être vérifié avant l'envoi.
       *[other] { $count } documents sont retenus après une restauration. Chacun doit être vérifié avant l'envoi.
    }
mail-waiting =
    { $count ->
        [one] 1 courriel attend d'être envoyé : { $reason }. Pointsman réessaie chaque minute.
       *[other] { $count } courriels attendent d'être envoyés : { $reason }. Pointsman réessaie chaque minute.
    }
mail-failure-no-answer = le serveur de messagerie n'a pas répondu à temps
mail-failure-connection-refused = Pointsman n'a pas pu se connecter au serveur de messagerie
mail-failure-encryption-refused = la connexion n'a pas pu être chiffrée, ou le certificat du serveur de messagerie n'a pas été accepté
mail-failure-sign-in-refused = le serveur de messagerie a refusé le nom d'utilisateur ou le mot de passe, ou aucun mot de passe n'est enregistré
mail-failure-message-refused = le serveur de messagerie a refusé l'expéditeur, le destinataire ou le courriel
mail-failure-other = erreur interne
