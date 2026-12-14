# ---- The overview ----

overview-queues = Files
overview-no-queue = Aucune file pour l'instant.
overview-count =
    { $count ->
        [one] { $count } document
       *[other] { $count } documents
    }
overview-oldest = Le plus ancien attend depuis { $age }
overview-held =
    { $count ->
        [one] { $count } retenu
       *[other] { $count } retenus
    }
overview-partial =
    { $count ->
        [one] { $count } partiellement livré
       *[other] { $count } partiellement livrés
    }
overview-routing-running = Envoi en cours depuis { $age }

# ---- The state of the inputs ----

input-status-title = Entrées
input-status-available = Disponible
input-status-unavailable = Indisponible
input-status-source-kept = Fichiers source non supprimés
input-status-error = Erreur
input-status-paused = Prise en charge suspendue
input-status-pending = Pas encore vérifiée

input-unavailable = L'entrée { $input } est indisponible : { $reason }. Les autres entrées continuent de fonctionner.
input-unavailable-not-found = le dossier est introuvable
input-unavailable-permission-denied = Pointsman n'a pas le droit de lire le dossier
input-unavailable-not-a-directory = ce n'est pas un dossier
input-unavailable-other = le dossier ne peut pas être lu
input-source-kept = Pointsman ne peut pas supprimer les fichiers de l'entrée { $input } : { $reason }. Les documents sont pris, mais leurs fichiers source restent.
input-source-kept-permission-denied = il n'a pas le droit de modifier le dossier
input-source-kept-read-only-filesystem = le dossier est en lecture seule
input-source-kept-copy-unverified = une copie enregistrée ne peut pas être relue
input-source-kept-other = la suppression a échoué
input-failed = Pointsman n'a pas pu prendre des fichiers de l'entrée { $input } à cause d'une erreur interne. Les fichiers y restent. Le journal du conteneur en dit plus.
input-error-unreadable-name = L'entrée { $input } contient un fichier dont le nom n'est pas un texte valide (UTF-8). Pointsman ignore ce fichier ; renommez-le pour qu'il soit pris.

input-not-taken =
    { $count ->
        [one] { $count } fichier présent mais non pris
       *[other] { $count } fichiers présents mais non pris
    }
input-not-taken-waiting =
    { $count ->
        [one] { $count } attend de ne plus changer pendant assez longtemps
       *[other] { $count } attendent de ne plus changer pendant assez longtemps
    }
input-not-taken-low-space =
    { $count ->
        [one] { $count } attend de l'espace libre
       *[other] { $count } attendent de l'espace libre
    }
input-not-taken-possibly-incomplete =
    { $count ->
        [one] { $count } peut-être incomplet
       *[other] { $count } peut-être incomplets
    }
input-not-taken-zero-byte =
    { $count ->
        [one] { $count } vide (0 octet)
       *[other] { $count } vides (0 octet)
    }
input-not-taken-subfolder =
    { $count ->
        [one] { $count } dans un sous-dossier
       *[other] { $count } dans des sous-dossiers
    }
input-not-taken-ignored = { $count } au nom ignoré
input-not-taken-unreadable-name = { $count } au nom illisible
input-not-taken-unreadable = { $count } impossible à lire : accès refusé, lien ou fichier spécial
input-not-taken-help = Pointsman laisse ces fichiers où ils sont. Déplacez-les, renommez-les ou supprimez-les dans le dossier d'entrée.

# ---- The queue view ----

queue-count-oldest =
    { $count ->
        [one] { $count } document · attend depuis { $age }
       *[other] { $count } documents · le plus ancien attend depuis { $age }
    }
queue-document-taken = Reçu le { $time } · { $size } · entrée { $input }
queue-open-new-tab = Ouvrir dans un nouvel onglet
queue-download = Télécharger
queue-all-documents = Tous les documents ({ $count })
queue-close = Fermer
queue-preview = Aperçu
queue-no-preview = Pas d'aperçu pour ce type de fichier.
queue-file-unreadable = Le fichier ne peut pas être lu.
queue-entries = Entrées
queue-no-entries = Cette file n'a pas encore d'entrée. Ajoutez-en une dans la configuration.
queue-skip = Passer au document suivant
queue-empty = Rien en attente dans { $queue }.
queue-empty-hint = Un nouveau fichier apparaît ici quand il n'a plus changé pendant le temps réglé pour son dossier d'entrée.
queue-empty-hint-opened = Les documents arrivent ici quand une personne choisit une entrée qui ouvre cette file.
queue-empty-hint-closed = Aucun dossier d'entrée ne remplit cette file et aucune entrée ne l'ouvre : aucun nouveau document n'arrive ici.

# ---- The condition of a document ----

document-held-duplicate-queued-title = Retenu : même contenu déjà en attente
document-held-duplicate-queued = Un fichier au contenu identique attend déjà dans { $queue } (fichier { $file }). Envoyer les deux risque de le livrer deux fois.
document-held-duplicate-taken-title = Retenu : même contenu déjà pris
document-held-duplicate-taken = Pointsman a déjà pris un fichier au contenu identique. Envoyer celui-ci risque de le livrer deux fois.
document-held-seen-before = Un fichier au contenu identique a été envoyé ou écarté pour la dernière fois le { $time }. Le document précédent n'est plus dans l'historique. Envoyer celui-ci risque de le livrer deux fois.
document-held-earlier-document-link = Voir le document précédent
document-held-restore-title = À vérifier avant l'envoi
document-held-restore = Pointsman a été restauré à partir d'une sauvegarde du { $time }. Ce document a peut-être été envoyé après cette sauvegarde. Vérifiez ses destinations avant de l'envoyer.

# ---- Refusals ----

queue-not-found = Cette file n'existe pas.
document-not-found = Ce document n'existe pas.
