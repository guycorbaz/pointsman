# ---- L'issue d'un envoi ----

routing-running = Envoi de { $file } vers { $entry }…
routing-pending-long = Envoi en cours. Cette page se met à jour à la fin de l'envoi.
routing-already-routed = Ce document n'est plus dans cette file : il a été envoyé, ou est en cours d'envoi, depuis un autre écran.
routing-details = Détails
routing-waiting = { $file } attend son tour pour être envoyé vers { $entry } : un autre document est en cours d'envoi.
routing-done =
    { $file } envoyé vers { $entry } : { $count ->
        [one] { $count } copie déposée et vérifiée.
       *[other] { $count } copies déposées et vérifiées.
    }
routing-done-remaining =
    { $file } envoyé vers { $entry } : { $count ->
        [one] { $count } copie manquante déposée et vérifiée. Les autres avaient été livrées auparavant.
       *[other] { $count } copies manquantes déposées et vérifiées. Les autres avaient été livrées auparavant.
    }
routing-done-earlier = { $file } envoyé vers { $entry } : toutes les copies avaient été livrées auparavant. Rien n'a été copié maintenant.
routing-done-meaning = Déposé et vérifié : chaque fichier est dans son dossier et identique à l'original. Son acceptation par l'application qui reçoit se vérifie dans cette application.
routing-done-meaning-earlier = Déposé et vérifié : chaque fichier était complet dans son dossier et identique à l'original quand Pointsman l'a livré. Son acceptation par l'application qui reçoit se vérifie dans cette application.
routing-incomplete = Pointsman a redémarré pendant cet envoi. Le document est de retour dans cette file, partiellement livré. Les copies terminées restent en place : { $copies }. L'envoyer à nouveau avec la même entrée ne livre que les copies manquantes.
routing-incomplete-no-copy = Pointsman a redémarré pendant cet envoi. Le document est de retour dans cette file.
routing-broken = Pointsman n'a pas pu terminer cet envoi à cause d'une erreur interne. Le document revient dans sa file. Le journal du conteneur en dit plus.
routing-not-found = Cet envoi n'existe pas.
routing-running-long = Un envoi dure depuis { $minutes } minutes. Les autres envois attendent qu'il se termine.
routing-over = Pointsman n'envoie plus de documents à cause d'une erreur interne. Redémarrez son conteneur. Le journal du conteneur en dit plus.

# ---- Pourquoi rien n'a été copié ; .short suit une heure ----

routing-refused-missing = Non envoyé. La destination { $destination } est introuvable. Rien n'a été copié. Le document reste dans cette file.
    .short = dossier introuvable
routing-refused-marker-missing = Non envoyé. La destination { $destination } n'est pas montée : son fichier témoin manque. Rien n'a été copié. Le document reste dans cette file.
    .short = partage non monté (fichier témoin absent)
routing-refused-not-a-directory = Non envoyé. La destination { $destination } n'est pas un dossier. Rien n'a été copié. Le document reste dans cette file.
    .short = n'est pas un dossier
routing-refused-not-writable = Non envoyé. Pointsman ne peut pas écrire dans la destination { $destination }. Rien n'a été copié. Le document reste dans cette file.
    .short = écriture impossible
routing-refused-staging-unusable = Non envoyé. Le dossier de préparation de { $destination } est inutilisable. Rien n'a été copié. Le document reste dans cette file.
    .short = dossier de préparation inutilisable
routing-refused-folder-missing = Non envoyé. { $destination } n'est pas un dossier que l'on peut choisir maintenant : il a été supprimé, renommé ou exclu. Rien n'a été copié. Le document reste dans cette file.
    .short = pas de tel dossier à choisir
routing-refused-subfolder-unusable = Non envoyé. Dans { $destination }, un fichier ou un lien porte le nom du sous-dossier qui reçoit les copies. Rien n'a été copié. Le document reste dans cette file.
    .short = un fichier ou un lien porte le nom du sous-dossier
routing-refused-not-readable = Non envoyé. Pointsman ne peut pas lire le dossier de { $destination }. Rien n'a été copié. Le document reste dans cette file.
    .short = dossier illisible
routing-refused-config-invalid = Non envoyé. La configuration active contient des erreurs ; Pointsman n'envoie rien tant qu'elles ne sont pas corrigées. Le document reste dans cette file.
    .short = configuration en erreur
routing-refused-hold-unconfirmed = Non envoyé. Ce document est retenu et demande d'abord votre confirmation. Rien n'a été copié.
    .short = retenu, non confirmé
routing-refused-copy-undecided = Non envoyé. Choisissez ce que deviennent les copies déjà livrées, puis envoyez à nouveau. Rien n'a été copié.
    .short = copies livrées à décider
routing-refused-folder-undecided = Non envoyé. L'endroit où cette entrée livre a changé, ou aucun dossier n'a été choisi. Choisissez à nouveau le dossier. Rien n'a été copié.
routing-refused-uncertain = Non envoyé. Pointsman ne sait pas encore si { $destination } a reçu sa copie, car son dossier n'est pas disponible. Rien n'a été copié. Le document reste dans cette file.
    .short = copie précédente pas encore vérifiée
routing-refused-uncertain-folder = Non envoyé. Pointsman ne sait pas encore ce qu'est devenue la copie dans { $destination }, car sa destination ne répond pas, ou une suppression précédente n'y est pas terminée. Rien n'a été copié. Vérifiez que le partage est monté. Si quelqu'un a renommé ou supprimé le dossier, créez-en un vide du même nom. Puis choisissez à nouveau.
routing-refused-copy-unconfirmed = Pas encore envoyé. Pointsman ne sait pas si une copie précédente est arrivée dans { $destination } : le dossier n'y est pas maintenant, ou il n'a aucune trace de la copie. Rien n'a été copié. Cherchez la copie, puis répondez ci-dessous.
routing-refused-copy-going = Non envoyé. Pointsman supprime le fichier dans { $destination } pour un autre document, et ce document compte sur le même fichier. Rien n'a été copié. Choisissez à nouveau dans un moment. Si cela dure, vérifiez que les dossiers des destinations sont là.
routing-refused-entry-gone = Non envoyé. Cette entrée n'est plus dans la configuration. Rien n'a été copié. Le document reste dans cette file.
    .short = l'entrée n'existe plus
routing-refused-claimed = Non envoyé. Ce document est ouvert sur un autre écran. Rien n'a été copié.
    .short = ouvert sur un autre écran

# ---- Pourquoi un envoi a échoué ----

routing-failed-io-error = Non envoyé. La copie vers { $destination } a échoué. Le document reste dans cette file.
    .short = copie échouée
routing-failed-verify-mismatch = Non envoyé. La copie vers { $destination } ne correspond pas à l'original. Le document reste dans cette file.
    .short = copie différente de l'original
routing-failed-timeout = Non envoyé. La copie vers { $destination } a pris trop de temps et a été arrêtée. Le document reste dans cette file.
    .short = copie trop longue
routing-failed-name-taken = Non envoyé. Un autre fichier nommé { $file } se trouve déjà dans { $destination }, et cette destination n'accepte pas de nom modifié. Le document reste dans cette file.
    .short = nom déjà pris
routing-failed-name-exhausted = Non envoyé. Pointsman n'a trouvé aucun nom de fichier libre dans { $destination }. Le document reste dans cette file.
    .short = aucun nom de fichier libre
routing-failed-publish-unsupported = Non envoyé. Le dossier de { $destination } ne permet pas à Pointsman de déposer une copie terminée en toute sécurité. Rien n'y a été laissé. Le document reste dans cette file.
    .short = dossier sans dépôt sûr
routing-failed-source-unreadable = Non envoyé. Pointsman ne peut pas lire le fichier enregistré de ce document. Rien n'a été copié. Le document reste dans cette file.
    .short = fichier enregistré illisible
routing-failed-removal = Non envoyé. Pointsman n'a pas pu supprimer la copie précédente dans { $destination }. Aucune nouvelle copie n'a été faite. Le document reste dans cette file.

# ---- Une ligne par destination ; $consumer vaut takes, keeps ou unknown ----

routing-copy-delivered =
    { $consumer ->
        [takes] { $destination } : déposée et vérifiée
        [keeps] { $destination } : déposée et vérifiée
       *[other] { $destination } : déposée et vérifiée ; elle a peut-être déjà été prise
    }
routing-copy-already-there = { $destination } : le même fichier s'y trouvait déjà
# $state est le dernier que Pointsman a vu.
routing-copy-earlier =
    { $state ->
        [gone] { $destination } : livrée auparavant, elle n'y est plus ; pas copiée à nouveau
        [changed] { $destination } : livrée auparavant, elle a changé depuis ; pas copiée à nouveau
       *[other] { $destination } : livrée auparavant ; pas copiée à nouveau
    }
routing-copy-uncertain = { $destination } : Pointsman ne sait pas encore si la copie est arrivée
routing-copy-not-ready = { $destination } : { $reason }
routing-copy-left = { $destination } : copie précédente laissée en place
routing-copy-removed = { $destination } : copie supprimée
routing-copy-failed = { $destination } : copie échouée
routing-copy-not-attempted = { $destination } : pas tenté
routing-copy-left-kept =
    { $consumer ->
        [keeps] { $destination } : copie laissée en place. Les fichiers y restent, et quelqu'un s'appuie peut-être déjà dessus ; Pointsman ne supprime pas de copie ici sans la confirmation d'une personne.
       *[other] { $destination } : copie laissée en place. Elle a peut-être déjà été prise ; Pointsman ne supprime pas de copie ici sans la confirmation d'une personne.
    }
routing-failed-copy-left-missing =
    { $consumer ->
        [takes] { $destination } a déjà pris sa copie ; Pointsman n'a pas pu la reprendre.
        [keeps] La copie dans { $destination } n'y est plus, alors que les fichiers y restent : quelqu'un l'a peut-être déplacée, renommée ou supprimée.
       *[other] La copie dans { $destination } a disparu ; elle a peut-être déjà été prise.
    }
routing-failed-copy-left-changed = La copie { $file } dans { $destination } a maintenant un autre contenu ; Pointsman l'a laissée en place.
routing-failed-copy-left-io-error = Pointsman n'a pas pu supprimer la copie { $file } de { $destination }. Supprimez-la à la main.
routing-failed-copy-left-unchecked = { $destination } : copie laissée en place. Pointsman n'a pas pu vérifier si le fichier { $file } est aussi une autre copie.

# ---- La suppression d'une copie ----

routing-copy-remove = Supprimer cette copie…
routing-copy-remove-prompt =
    { $consumer ->
        [keeps] Supprimer { $file } de { $destination } ? Les fichiers y restent, et quelqu'un s'appuie peut-être déjà dessus. Ne le supprimez que si personne n'en a besoin.
       *[other] Supprimer { $file } de { $destination } ? Elle a peut-être déjà été prise. Ne la supprimez que si personne ne l'a utilisée.
    }
routing-copy-remove-confirm = Supprimer la copie
routing-copy-remove-keep = La garder
routing-copy-removed-by-person = { $destination } : copie supprimée par { $actor }
routing-copy-not-removed = Pointsman n'a pas pu vérifier ou supprimer la copie { $file } dans { $destination } : son dossier n'est pas disponible, ou la suppression a échoué. La copie reste inscrite. Réessayez plus tard.
routing-copy-not-ours = Pointsman n'a pas créé le fichier { $file } dans { $destination } ; il l'a laissé en place.
routing-copy-busy = Rien n'a été supprimé : ce document est en cours d'envoi, ou une autre action le concernant est en cours. Regardez à nouveau le document.
routing-copy-shared = Rien n'a été supprimé : le même fichier est aussi une autre copie, de ce document ou d'un autre. Pointsman le laisse en place.
routing-copy-unchecked = Rien n'a été supprimé : Pointsman n'a pas pu vérifier si le même fichier est aussi une autre copie. Le dossier d'une autre copie n'est pas là, ou ne répond pas. Réessayez plus tard.

# ---- Un document partiellement livré, retenu ou déjà choisi ----

document-partial-title = Partiellement livré
# $count est le nombre de copies manquantes.
document-partial =
    Envoyé avec { $entry } le { $time }, mais pas terminé. Livré : { $delivered }. { $count ->
        [0] Aucune copie ne manque pour cette entrée.
       *[other] Manquant : { $missing }.
    }
document-partial-same-entry =
    { $count ->
        [0] Toutes les copies ont déjà été livrées ; ne copie rien
       *[other] Ne livre que les copies manquantes ({ $count })
    }
document-partial-other-entry-warning = Les copies déjà livrées restent inscrites pour ce document. Choisissez pour chacune, puis envoyez vers { $entry }.
document-partial-copy-leave = La laisser
document-partial-copy-remove = La supprimer si elle est inchangée
document-unconfirmed-title = Copie non confirmée
document-unconfirmed = Un envoi précédent s'est arrêté juste quand il plaçait la copie dans { $destination }. Pointsman ne sait pas si la copie est arrivée. Il vérifie à nouveau quand vous choisissez une entrée.
document-unconfirmed-prompt = Une copie est peut-être déjà dans { $destination }, ou là où ce dossier se trouve maintenant. Si le partage n'est pas monté, montez-le d'abord : Pointsman vérifie alors lui-même. Sinon, cherchez la copie. Si vous continuez, le document peut être livré deux fois. Votre réponse vaut pour ce choix seulement.
document-route = Envoyer
document-route-anyway = Envoyer quand même
document-route-cancel = Annuler
document-held-duplicate = Un fichier au contenu identique a été envoyé le { $time } avec { $entry } (fichier { $file }). L'envoyer à nouveau risque de le livrer deux fois.
document-held-duplicate-title = Retenu : même contenu déjà envoyé
document-held-earlier-link = Voir l'envoi précédent
document-held-confirm-prompt = Envoyer vers { $entry } bien que le même contenu ait déjà été envoyé ?
document-held-taken-confirm-prompt = Envoyer vers { $entry } bien que Pointsman ait déjà pris le même contenu ?
document-held-restore-confirm = J'ai vérifié les destinations : envoyer vers { $entry }.
document-last-refused = Dernier envoi refusé le { $time } ({ $destination }) : { $reason }.
document-last-failed = Dernier envoi échoué le { $time } ({ $destination }) : { $reason }.
document-last-incomplete = Dernier envoi interrompu par un redémarrage le { $time }. Les copies terminées restent en place.
document-last-failed-no-destination = Dernier envoi échoué le { $time } : { $reason }.
document-badge-refused = Dernier envoi refusé
document-badge-failed = Dernier envoi échoué
document-badge-incomplete = Dernier envoi interrompu
document-badge-routing = En cours d'envoi

# ---- Historique ----

history-title = Historique
history-empty = Aucun envoi pour l'instant.
history-outcome-partial = partiellement livré
history-outcome-remaining = copies manquantes
history-confirmed-by = confirmé par { $actor }
history-time = Heure
history-document = Document
history-entry = Entrée
history-outcome = Issue
history-actor = Par
history-action = Action
history-original = Original
original-kept = Original conservé
original-kept-until = Original conservé jusqu'au { $date }
original-expired = Original expiré
original-open = Ouvrir
original-download = Télécharger
original-expired-page = L'original de ce document a expiré : Pointsman l'a supprimé à la fin de sa durée de conservation. L'historique dit encore ce que le document est devenu.
history-outcome-running = en cours
history-outcome-done = terminé
history-outcome-refused = refusé
history-outcome-failed = échoué
history-outcome-incomplete = interrompu par un redémarrage
history-outcome-undone = annulé
history-outcome-undo-incomplete = annulation non terminée
history-outcome-undo-running = annulation en cours
history-older = Plus anciens
history-routing-line = { $entry } · { $time } · par { $actor }
