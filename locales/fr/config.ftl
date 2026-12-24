# ---- The /config page ----

configurator-active-revision = Révision active { $number } · enregistrée le { $time } · par { $actor }
configurator-invalid-active = La configuration active contient des erreurs. Pointsman ne prend aucun nouveau fichier et n'envoie rien tant qu'elles ne sont pas corrigées.
configurator-invalid-title =
    { $count ->
        [one] La configuration active contient { $count } erreur :
        [1000] La configuration active contient au moins 1000 erreurs. Les 1000 premières trouvées :
       *[other] La configuration active contient { $count } erreurs :
    }
configurator-invalid-help = Importez un fichier corrigé pour la remplacer. Vous pouvez exporter la configuration active et la corriger.
configurator-cancel = Annuler
configurator-reload = Recharger

export-title = Exporter
export-help = Télécharge la révision active sous forme de fichier TOML. Gardez-le comme sauvegarde lisible.
export-active = Exporter la configuration active

import-title = Importer
import-help = Vérifie d'abord un fichier TOML. Rien ne change avant votre confirmation.
import-file = Fichier de configuration
import-check = Vérifier le fichier
import-no-file = Choisissez d'abord un fichier de configuration. Rien n'a été importé.
import-too-large = Ce fichier dépasse 1 Mio et n'a pas été vérifié. Raccourcissez-le, puis importez-le à nouveau.
import-errors-title =
    { $count ->
        [one] Le fichier contient { $count } erreur. Rien n'a été importé.
        [1000] Le fichier contient au moins 1000 erreurs. Les 1000 premières trouvées sont affichées. Rien n'a été importé.
       *[other] Le fichier contient { $count } erreurs. Rien n'a été importé.
    }
import-error-line = Ligne { $line }, { $key } : { $message }
import-error-file-line = Ligne { $line } : { $message }
import-warnings-title =
    { $count ->
        [one] { $count } avertissement. Vous pouvez tout de même importer ce fichier.
       *[other] { $count } avertissements. Vous pouvez tout de même importer ce fichier.
    }
import-valid = Le fichier est valide.
import-count-inputs =
    { $count ->
        [one] { $count } dossier d'entrée
       *[other] { $count } dossiers d'entrée
    }
import-count-destinations =
    { $count ->
        [one] { $count } destination
       *[other] { $count } destinations
    }
import-count-queues =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
import-count-entries =
    { $count ->
        [one] { $count } entrée
       *[other] { $count } entrées
    }
import-replace-warning = L'import remplace toute la configuration active.
import-replace = Remplacer la configuration active
import-no-change = Aucune différence avec la configuration active.
import-done = Importé. La révision active est maintenant la { $number }.

# ---- What the purges will delete, before a configuration makes them delete earlier ----

purge-confirm-title = Suppressions à confirmer
purge-warning-on = Cette configuration active les suppressions de la nuit. Chaque nuit, Pointsman supprime les originaux conservés depuis { $originals } jours, les empreintes conservées depuis { $fingerprints } jours et les événements du journal conservés depuis { $journal } jours.
purge-warning-shorter = Cette configuration raccourcit une durée de conservation. Chaque nuit, Pointsman supprime les originaux conservés depuis { $originals } jours, les empreintes conservées depuis { $fingerprints } jours et les événements du journal conservés depuis { $journal } jours.
purge-warning-count =
    { $count ->
        [0] Aucun original ne serait supprimé la nuit prochaine.
        [one] 1 original serait supprimé la nuit prochaine.
       *[other] { $count } originaux seraient supprimés la nuit prochaine.
    }
purge-warning-final = Rien dans Pointsman ne fait revenir ce qui est supprimé.
purge-confirm-unsaved = Rien n'est encore enregistré.
purge-confirm = Enregistrer, et supprimer chaque nuit
import-replace-purge = Remplacer la configuration active, et supprimer chaque nuit
import-purge-unconfirmed = Rien n'a été importé. Pour confirmer ces suppressions, relancez la commande avec { $option }.

# ---- Findings: config-<code> ----

config-toml-syntax = Le fichier n'est pas du TOML valide : { $detail }. Corrigez cette ligne, puis importez à nouveau le fichier.
config-toml-not-utf8 = Le fichier n'est pas un texte UTF-8. Enregistrez-le à nouveau avec l'encodage UTF-8.
config-schema-missing = La clé schema manque. Ajoutez la ligne schema = 1 en haut du fichier.
config-schema-unsupported = Le schéma { $found } n'est pas pris en charge ; cette version lit le schéma { $supported }. Importez un fichier écrit pour le schéma { $supported }, ou utilisez une version de Pointsman qui lit le schéma { $found }.
config-key-unknown = Clé inconnue : { $key }. Corrigez son orthographe, ou supprimez-la.
config-key-missing = La clé { $key } est obligatoire. Ajoutez-la avec une valeur.
config-value-type =
    { $key } doit être { $expected ->
        [string] un texte entre guillemets
        [integer] un nombre entier
        [boolean] true ou false
        [strings] une liste de textes entre guillemets
        [table] une table
        [tables] une liste de tables
       *[other] { $expected }
    }. Corrigez cette valeur.
config-value-allowed = { $key } doit valoir l'une de ces valeurs : { $allowed }. Choisissez l'une d'elles.
config-id-invalid = L'identifiant { $id } doit utiliser des lettres minuscules sans accent, des chiffres et des traits d'union simples, de 1 à 48 caractères. Choisissez un autre identifiant, par exemple courrier-du-jour.
config-id-duplicate =
    Un autre élément de type { $kind ->
        [queue] file
        [input] dossier d'entrée
        [entry] entrée
       *[other] { $kind }
    } utilise déjà l'identifiant { $id }. Choisissez un autre identifiant.
config-label-duplicate = Une autre entrée de la file { $queue } utilise déjà le libellé { $label }. Choisissez un autre libellé.
config-text-empty = { $key } ne doit pas être vide. Entrez ou choisissez une valeur.
config-text-too-long = { $key } dépasse { $max } caractères. Raccourcissez ce texte.
config-text-multiline = { $key } doit tenir sur une ligne. Supprimez les retours à la ligne et les autres caractères de contrôle.
config-number-range = { $key } doit être compris entre { $min } et { $max }. Choisissez un nombre dans cet intervalle.
config-time-invalid = { $key } doit être une heure écrite HH:MM. Corrigez-la, par exemple en 02:30.
config-file-mode-invalid = Le mode de fichier { $value } doit compter trois ou quatre chiffres octaux qui donnent au propriétaire la lecture et l'écriture. Corrigez-le, par exemple en 0664.
config-ref-queue = La file { $id } n'existe pas. Choisissez une file existante, ou ajoutez d'abord celle-ci.
config-ref-destination = La destination { $id } n'existe pas. Choisissez une destination existante, ou ajoutez d'abord celle-ci.
config-path-not-absolute = Le chemin { $path } doit commencer par /. Écrivez le chemin entier, par exemple /nas/documents/scans.
config-path-not-normal = Le chemin { $path } ne doit contenir ni . ni .. ni / répété ou final. Écrivez le chemin sans eux.
config-path-inside-data = Le chemin { $path } se trouve dans le dossier de données de Pointsman. Choisissez un dossier en dehors.
config-path-duplicate =
    Le chemin { $path } est déjà utilisé par { $kind ->
        [input] le dossier d'entrée
       *[destination] la destination
    } { $other }. Choisissez un autre dossier.
config-path-loop = Ceci crée une boucle : { $path } et le dossier d'entrée { $input } sont identiques, ou l'un est dans l'autre. Les copies reviendraient comme nouveaux documents. Choisissez deux dossiers séparés.
config-path-input-overlap = Le dossier d'entrée { $path } est le même que celui de l'entrée { $other }, ou se trouve à l'intérieur. Choisissez un dossier en dehors.
config-path-choose-folder-overlap = { $path } et la destination { $other } sont le même dossier, ou l'un est dans l'autre. Une personne choisit un dossier dans l'un d'eux : un seul fichier pourrait donc compter comme deux copies. Choisissez deux dossiers séparés.
config-staging-inside-watched-destination = Le dossier de préparation { $path } se trouve dans la destination, et l'application qui reçoit surveille aussi les sous-dossiers : elle prendrait des copies inachevées. Utilisez un dossier à côté de la destination.
config-subfolder-invalid = Le sous-dossier { $name } doit être le nom d'un seul dossier : sans barre oblique, sans saut de ligne et sans point au début. Corrigez-le, par exemple en arrivees.
config-subfolder-needs-choose-folder = Un sous-dossier va avec une destination où une personne choisit un dossier. Activez ce choix, ou supprimez le sous-dossier.
config-exclude-needs-choose-folder = Ces motifs vont avec une destination où une personne choisit un dossier. Activez ce choix, ou supprimez les motifs.
config-marker-invalid = Le fichier témoin { $marker } doit être un chemin relatif sans . ni .. . Corrigez-le, par exemple en .mounted.
config-expect-taken-within-needs-marker = Ce délai demande un fichier témoin : sans lui, Pointsman peut prendre le dossier vide d'un partage non monté pour des copies déjà prises. Indiquez un fichier témoin, ou supprimez le délai.
config-retention-floor = Cette durée doit être d'au moins { $min } jours. Choisissez une durée plus longue.
config-retention-fingerprints-shorter = Les empreintes doivent être conservées plus longtemps que les originaux, et { $days } jours ne dépassent pas { $originals } jours. Conservez les empreintes plus longtemps, ou les originaux moins longtemps.
config-retention-journal-shorter = Le journal doit être conservé au moins aussi longtemps que les originaux, et { $days } jours est plus court que { $originals } jours. Conservez le journal plus longtemps, ou les originaux moins longtemps.
config-glob-invalid = Le motif { $pattern } n'est pas valide : { $detail }. Corrigez-le, ou supprimez-le.
config-address-invalid = L'adresse { $address } doit commencer par http:// ou https:// et nommer un hôte, sans espace, point d'interrogation ni dièse. Corrigez-la, par exemple en https://pointsman.example.org.
config-address-credentials = L'adresse ne doit contenir ni nom d'utilisateur ni mot de passe : chaque courriel la montre. Supprimez ce qui précède le signe @.
config-host-invalid = Le serveur de messagerie { $host } doit être un nom d'hôte ou une adresse IP, seuls, sans port, barre oblique ni espace. Corrigez-le, par exemple en mail.example.org.
config-email-invalid = { $key } doit être une seule adresse de courriel, et { $value } n'en est pas une. Corrigez-la, par exemple en pointsman@example.org.
config-entry-both = Une entrée suit un envoi ou ouvre une file, jamais les deux. Supprimez son envoi, ou la file qu'elle ouvre.
config-entry-neither = Une entrée doit suivre un envoi ou ouvrir une file. Ajoutez un envoi, ou la file qu'elle ouvre.
config-entry-opens-own-queue = Une entrée ne peut pas ouvrir la file qui la propose. Choisissez une autre file.
config-route-action = Chaque étape de l'envoi doit être soit copy, soit release. Donnez à chaque étape une seule action : copy avec une destination, ou release = true.
config-route-no-copy = L'envoi doit copier vers au moins une destination. Ajoutez une étape de copie.
config-route-copy-repeated = L'envoi copie plus d'une fois vers { $id }. Gardez une seule de ces étapes, ou choisissez une autre destination.
config-route-choose-folder-repeated = Une personne choisit un dossier dans { $other } et dans { $id }, et un envoi ne peut en demander qu'un. Gardez une seule de ces destinations, ou désactivez le choix pour l'autre.
config-route-release-missing = L'envoi doit se terminer par release. Ajoutez release comme dernière étape.
config-route-release-position = release doit être la dernière étape et n'apparaître qu'une fois. Placez cette étape à la fin et supprimez les autres.
config-release-value = release doit valoir true. Écrivez release = true.
config-state-in-use =
    { $kind ->
        [queue] La file
        [entry] L'entrée
        [destination] La destination
       *[other] { $kind }
    } { $id } ne peut pas être supprimée ni renommée : { $count ->
        [one] 1 document en a encore besoin
       *[other] { $count } documents en ont encore besoin
    } (en file, retenus, en cours d'envoi, ou partiellement livrés là). Gardez cet élément jusqu'à ce que ces documents soient envoyés et que leurs annulations soient terminées.
config-revision-stale = La configuration a changé depuis l'ouverture de ce formulaire (révision { $base } → { $active }). Chargez la révision actuelle, puis refaites votre modification.
config-path-missing-now = Ce dossier n'existe pas actuellement. Créez-le, montez son partage, ou corrigez le chemin. Tant qu'il n'existe pas, Pointsman n'y prend aucun fichier et refuse les envois qui l'utilisent.
config-path-choose-folder-overlap-now = Sur le disque, ce dossier et la destination { $other } sont le même dossier, ou l'un est dans l'autre, par un lien ou un montage. Une personne choisit un dossier dans l'un d'eux : un seul fichier pourrait donc compter comme deux copies. Choisissez deux dossiers séparés.
config-staging-other-mount = Le dossier de préparation n'est pas sur le même montage que la destination ; les envois vers elle seront refusés. Montez un seul dossier parent qui contient les deux.
config-staging-inside-destination = Le dossier de préparation se trouve dans la destination. Une application qui surveille aussi les sous-dossiers pourrait prendre des copies inachevées. Choisissez un dossier à côté de la destination : c'est plus sûr.
config-allow-delete-not-takes = Les fichiers d'ici peuvent servir de pièces à quelqu'un. Pointsman supprimera ses copies inchangées après un envoi échoué, ou quand un envoi est annulé ou un document écarté, sans demander à personne. Désactivez ce réglage si quelqu'un s'appuie sur les fichiers d'ici.
config-expect-taken-within-not-takes = Ce délai n'a aucun effet, car rien n'indique que les fichiers d'ici sont enlevés. Supprimez-le, ou indiquez que l'application qui reçoit enlève chaque fichier.
