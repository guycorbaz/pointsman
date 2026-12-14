# ---- La confirmation d'une annulation ----

undo-title = Annuler un envoi
undo-ask = Annuler cet envoi…
undo-short = Annuler l'envoi
undo-again = Reprendre l'annulation
undo-prompt = Le document revient dans sa file. Voici ce que devient chaque copie :
undo-explanation = Pointsman ne supprime que des copies inchangées. Une copie supprimée ne va pas dans une corbeille. Le responsable de chaque application qui reçoit corrige ses données : la page « Incidents » garde un rappel pour chaque copie qui reste ou qui a disparu.
undo-confirm = Annuler cet envoi
undo-cancel = Ne rien changer
undo-try-again = Réessayer
undo-asked-again = Rien n'a changé. Une copie ou un réglage n'est plus tel que cette page le montrait. Regardez à nouveau chaque copie, puis confirmez.

# $consumer vaut takes, keeps ou unknown.
undo-copy-removable = { $destination } : la copie { $file } sera supprimée.
undo-copy-asks =
    { $consumer ->
        [takes] { $destination } : la copie { $file } n'a pas encore été prise. La laisser ou la supprimer ?
        [keeps] { $destination } : la copie { $file } est dans le dossier, où les fichiers restent. Quelqu'un s'appuie peut-être déjà dessus. La laisser ou la supprimer ?
       *[other] { $destination } : la copie { $file } est dans le dossier. Elle a peut-être déjà été utilisée. La laisser ou la supprimer ?
    }
undo-copy-leave = La laisser
undo-copy-remove = La supprimer
undo-copy-gone =
    { $consumer ->
        [takes] { $destination } : la copie { $file } a été prise. Pointsman ne peut pas la reprendre.
        [keeps] { $destination } : la copie { $file } n'y est plus, alors que les fichiers y restent : quelqu'un l'a peut-être déplacée, renommée ou supprimée. Pointsman ne peut pas la reprendre.
       *[other] { $destination } : la copie { $file } n'y est plus ; elle a peut-être déjà été prise. Pointsman ne peut pas la reprendre.
    }
undo-copy-changed = { $destination } : la copie { $file } a maintenant un autre contenu. Pointsman la laissera.
undo-copy-already-there = { $destination } : le même fichier s'y trouvait avant l'envoi. Pointsman le laissera.
undo-copy-shared = { $destination } : le fichier { $file } est aussi une autre copie, de ce document ou d'un autre. Pointsman le laissera.
undo-copy-unchecked = { $destination } : Pointsman n'a pas pu vérifier si le fichier { $file } est aussi une autre copie. Il le laissera.
undo-copy-unconfigured = { $destination } : cette destination n'est plus dans la configuration, ou son dossier a changé de place. Pointsman laissera la copie { $file }.
undo-copy-cut-short = { $destination } : une suppression précédente de la copie { $file } ne s'est pas terminée. Pointsman la termine d'abord.

# ---- Pourquoi rien n'a été annulé ----

undo-refused-destinations = Non annulé. Pointsman doit atteindre chaque destination qui a reçu une copie. Rien n'a changé. Pas prêt :
undo-refused-no-answer = son dossier ne répond pas, ou ne dit pas ce qu'est devenue la copie
undo-refused-folder-missing = ce dossier n'y est pas. Si le partage est monté, créez un dossier vide du même nom, puis réessayez
undo-refused-no-queue = Non annulé. La file de cet envoi et celle du dossier d'entrée du document ne sont plus dans la configuration ; le document n'a nulle part où revenir. Rien n'a changé.
undo-refused-config-invalid = Non annulé. La configuration active contient des erreurs ; Pointsman n'annule rien tant qu'elles ne sont pas corrigées. Rien n'a changé.
undo-outdated = Rien n'a changé : cet envoi ne peut pas, ou plus, être annulé. Cette page montre son état actuel.
undo-expired = Rien n'a changé : l'original a expiré, et cet envoi ne peut donc plus être annulé.
undo-busy = Rien n'a changé : le document est en cours d'envoi, ou une autre action le concernant est en cours. Regardez à nouveau dans un moment.

# ---- L'issue d'une annulation ----

undo-running = Cet envoi est en cours d'annulation. Rechargez cette page dans un moment.
undo-incomplete-restarted = Pointsman a redémarré pendant l'annulation du { $time }. Le document est toujours envoyé, et son original est conservé. Les copies déjà supprimées le restent. Reprenez l'annulation pour la terminer.
undo-incomplete-removal-failed = L'annulation du { $time } ne s'est pas terminée : Pointsman n'a pas pu supprimer la copie dans { $destination }. Le document est toujours envoyé, et son original est conservé. Les copies déjà supprimées le restent. Reprenez l'annulation pour la terminer.
undo-incomplete-internal-error = L'annulation du { $time } ne s'est pas terminée à cause d'une erreur interne. Le document est toujours envoyé, et son original est conservé. Les copies déjà supprimées le restent. Reprenez l'annulation pour la terminer ; le journal du conteneur en dit plus.
undo-done = Envoi de { $file } vers { $entry } annulé le { $time } par { $actor }. Le document est revenu dans sa file.
undo-done-meaning = Pour chaque copie qui reste ou qui a disparu, le responsable de l'application qui reçoit corrige ses données. La page « Incidents » liste celles que personne n'a encore réglées.
undo-open-document = Ouvrir le document dans sa file
undo-outcome-removed = { $destination } : copie { $file } supprimée
undo-outcome-left = { $destination } : copie { $file } laissée en place
undo-outcome-gone =
    { $consumer ->
        [takes] { $destination } : la copie { $file } avait été prise
        [keeps] { $destination } : la copie { $file } n'y était plus ; quelqu'un l'a peut-être déplacée, renommée ou supprimée
       *[other] { $destination } : la copie { $file } n'y était plus ; elle a peut-être déjà été prise
    }
undo-outcome-changed = { $destination } : la copie { $file } avait un autre contenu ; laissée en place
undo-outcome-already-present = { $destination } : le même fichier s'y trouvait avant l'envoi ; laissé en place

# ---- Un document revenu après une annulation ----

document-undone-title = Envoi annulé
document-undone = L'envoi avec { $entry } du { $time } a été annulé. Les copies ci-dessous comptent toujours comme livrées : Pointsman ne les livre pas à nouveau.
document-undone-incidents-link = Voir les incidents ouverts
document-last-undone = L'envoi du { $time } a été annulé.
document-badge-undone = Envoi annulé

# ---- Incidents ----

incidents-title = Incidents
incidents-empty = Aucun incident ouvert.
incidents-help = Chaque ligne demande l'attention de quelqu'un. Quand Pointsman peut constater que l'affaire est terminée, il ferme lui-même la ligne.
incidents-opened = Ouvert
incidents-kind = Nature
incidents-document = Document
incidents-destination = Destination
incidents-action = Action
incident-correction-needed = Correction nécessaire
incident-correction-needed-next = Le responsable de l'application qui reçoit y corrige ses données, puis dit ici comment l'affaire a été réglée.
incident-undo-incomplete = Annulation non terminée
incident-undo-incomplete-next = Reprenez l'annulation. Jusqu'à sa fin, le document compte comme envoyé.
incident-route-not-completed = Document non envoyé
incident-route-not-completed-next = Corrigez ce qui empêche l'envoi, puis ouvrez le document et choisissez à nouveau l'entrée.
incident-routing-overdue = Envoi trop long
incident-routing-overdue-next = Vérifiez que les destinations de cet envoi répondent. La ligne se ferme quand l'envoi se termine.
incident-copy-not-taken = Copie non prise
incident-copy-not-taken-next = Vérifiez que l'application qui reçoit fonctionne. La ligne se ferme peu après la prise de la copie.
incident-snapshot-failed = Instantané échoué
incident-snapshot-failed-next = Voyez l'avis sur l'instantané, sur cette page. La ligne se ferme au prochain instantané réussi.
incident-purge-failed = Suppressions de la nuit échouées
incident-purge-failed-next = Vérifiez le disque et les droits du dossier de données. Le journal du conteneur en dit plus. Pointsman réessaie chaque nuit. La ligne se ferme quand les suppressions réussissent.
incident-copy-still-there = Livrée le { $time }, la copie { $file } est toujours dans le dossier.
# $state est le dernier que Pointsman a vu ; $consumer vaut takes, keeps ou unknown.
incident-copy =
    { $state ->
        [gone] { $consumer ->
            [takes] La copie { $file } a été prise.
            [keeps] La copie { $file } n'y est plus, alors que les fichiers y restent : quelqu'un l'a peut-être déplacée, renommée ou supprimée.
           *[other] La copie { $file } n'y est plus ; elle a peut-être déjà été prise.
        }
        [changed] La copie { $file } a maintenant un autre contenu.
       *[other] { $consumer ->
            [takes] La copie { $file } a été laissée dans le dossier ; elle a peut-être été prise depuis.
            [keeps] La copie { $file } a été laissée dans le dossier, où les fichiers restent ; quelqu'un s'appuie peut-être déjà dessus.
           *[other] La copie { $file } a été laissée dans le dossier ; elle a peut-être déjà été utilisée.
        }
    }
incident-settle = Régler…
incident-settle-prompt = Qu'est devenu le document là-bas ? Pointsman ne peut pas vérifier votre réponse.
incident-removed-there = Supprimé là-bas
incident-removed-there-help = Pointsman peut y livrer à nouveau le document.
incident-kept-there = Gardé là-bas
incident-kept-there-help = Pointsman compte toujours la copie comme livrée.
incident-stays-there = Elle reste là…
incident-stays-there-prompt = Pointsman n'attend alors plus que cette copie soit prise. Il la compte toujours comme livrée.
incident-stays-there-confirm = La copie reste là
incident-settled = L'incident est réglé.
incident-already-closed = Rien n'a changé : cet incident était déjà clos.
incident-busy = Rien n'a changé : le document est en cours d'envoi, ou une autre action le concernant est en cours. Réessayez dans un moment.
incident-not-found = Cet incident n'existe pas.
