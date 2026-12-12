# ---- The /config page ----

firstrun-title = Configurer Pointsman
firstrun-import = Aucune configuration pour l'instant. Importez un fichier de configuration pour commencer.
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
import-too-large = Ce fichier dépasse 1 Mio et n'a pas été vérifié.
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

# ---- Findings: config-<code> ----

config-toml-syntax = Le fichier n'est pas du TOML valide : { $detail }.
config-toml-not-utf8 = Le fichier n'est pas un texte UTF-8.
config-schema-missing = La clé schema manque.
config-schema-unsupported = Le schéma { $found } n'est pas pris en charge ; cette version lit le schéma { $supported }.
config-key-unknown = Clé inconnue : { $key }.
config-key-missing = La clé { $key } est obligatoire.
config-value-type =
    { $key } doit être { $expected ->
        [string] un texte entre guillemets
        [integer] un nombre entier
        [boolean] true ou false
        [strings] une liste de textes entre guillemets
        [table] une table
        [tables] une liste de tables
       *[other] { $expected }
    }.
config-value-allowed = { $key } doit valoir l'une de ces valeurs : { $allowed }.
config-id-invalid = L'identifiant { $id } doit utiliser des lettres minuscules sans accent, des chiffres et des traits d'union simples, de 1 à 48 caractères.
config-id-duplicate =
    Un autre élément de type { $kind ->
        [queue] file
        [input] dossier d'entrée
        [entry] entrée
       *[other] { $kind }
    } utilise déjà l'identifiant { $id }.
config-label-duplicate = Une autre entrée de la file { $queue } utilise déjà le libellé { $label }.
config-text-empty = { $key } ne doit pas être vide.
config-text-too-long = { $key } dépasse { $max } caractères.
config-text-multiline = { $key } doit tenir sur une ligne.
config-number-range = { $key } doit être compris entre { $min } et { $max }.
config-time-invalid = { $key } doit être une heure écrite HH:MM.
config-file-mode-invalid = Le mode de fichier { $value } doit compter trois ou quatre chiffres octaux qui donnent au propriétaire la lecture et l'écriture.
config-ref-queue = La file { $id } n'existe pas.
config-ref-destination = La destination { $id } n'existe pas.
config-path-not-absolute = Le chemin { $path } doit commencer par /.
config-path-not-normal = Le chemin { $path } ne doit contenir ni . ni .. ni / répété ou final.
config-path-inside-data = Le chemin { $path } se trouve dans le dossier de données de Pointsman.
config-path-duplicate =
    Le chemin { $path } est déjà utilisé par { $kind ->
        [input] le dossier d'entrée
       *[destination] la destination
    } { $other }.
config-path-loop = Ceci crée une boucle : { $path } et l'entrée { $input } sont le même dossier, ou l'un est dans l'autre ; les copies reviendraient comme nouveaux documents.
config-path-input-overlap = Le dossier d'entrée { $path } est le même que celui de l'entrée { $other }, ou se trouve à l'intérieur.
config-staging-inside-watched-destination = Le dossier de préparation { $path } se trouve dans la destination, et l'application qui reçoit surveille aussi les sous-dossiers : elle prendrait des copies inachevées. Utilisez un dossier à côté de la destination.
config-marker-invalid = Le fichier témoin { $marker } doit être un chemin relatif sans . ni .. .
config-glob-invalid = Le motif à ignorer { $pattern } n'est pas valide : { $detail }.
config-route-action = Chaque étape de l'envoi doit être soit copy, soit release.
config-route-no-copy = L'envoi doit copier vers au moins une destination.
config-route-copy-repeated = L'envoi copie plus d'une fois vers { $id }.
config-route-release-missing = L'envoi doit se terminer par release.
config-route-release-position = release doit être la dernière étape et n'apparaître qu'une fois.
config-release-value = release doit valoir true.
config-state-in-use =
    { $kind ->
        [queue] La file
       *[other] { $kind }
    } { $id } ne peut pas être supprimée ni renommée : { $count ->
        [one] 1 document en a encore besoin
       *[other] { $count } documents en ont encore besoin
    } (en file, retenus, en cours d'envoi, ou partiellement livrés là).
config-revision-stale = La configuration a changé depuis l'ouverture de ce formulaire (révision { $base } → { $active }).
config-path-missing-now = Ce dossier n'existe pas actuellement. Les envois vers lui seront refusés tant qu'il n'existe pas.
config-staging-other-mount = Le dossier de préparation n'est pas sur le même montage que la destination ; les envois vers elle seront refusés. Montez un seul dossier parent qui contient les deux.
config-staging-inside-destination = Le dossier de préparation se trouve dans la destination. Une application qui surveille aussi les sous-dossiers pourrait prendre des copies inachevées. Un dossier à côté de la destination est plus sûr.
config-allow-delete-not-takes = Les fichiers d'ici peuvent servir de pièces à quelqu'un. Pointsman supprimera ses copies inchangées après un envoi échoué sans demander à personne.
