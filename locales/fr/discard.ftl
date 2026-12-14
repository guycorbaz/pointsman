# ---- La confirmation avant d'écarter un document ----

discard-ask = Écarter…
discard-title = Écarter un document
discard-prompt = Le document quitte sa file. Rien n'est envoyé.
discard-kept = Le document peut revenir depuis l'historique : Pointsman conserve son original.
discard-kept-days = Le document peut revenir depuis l'historique : Pointsman conserve son original pendant au moins { $days } jours.
discard-copies = Voici ce que devient chaque copie déjà livrée :
discard-confirm = Écarter ce document
discard-copy-uncertain = { $destination } : Pointsman ne sait pas si la copie est arrivée. Il vérifie d'abord, et n'écarte rien tant qu'il ne le sait pas.
discard-copy-unconfirmed = { $destination } : Pointsman ne sait pas si la copie est arrivée. Il vérifie d'abord. S'il n'en trouve aucune trace, il écarte quand même le document : une copie peut alors rester dans ce dossier, où qu'il soit maintenant.
discard-copy-already-there = { $destination } : le même fichier s'y trouvait avant Pointsman. Pointsman le laissera.

# ---- Pourquoi rien n'a été écarté ----

discard-refused-destinations = Non écarté. Pointsman doit atteindre chaque destination qui a reçu une copie. Le document reste dans sa file. Pas prêt :
discard-refused-config-invalid = Non écarté. La configuration active contient des erreurs ; Pointsman ne peut pas vérifier les copies de ce document. Le document reste dans sa file.
discard-removal-failed = Non écarté. Pointsman n'a pas pu supprimer la copie dans { $destination }. Le document reste dans sa file. Les copies déjà supprimées le restent.
discard-busy = Rien n'a été écarté : ce document est en cours d'envoi, ou une autre action le concernant est en cours. Regardez à nouveau le document.
discard-outdated = Rien n'a changé : le document a été écarté ou remis dans sa file entre-temps. Cette page montre son état actuel.

# ---- Un document écarté, et son retour ----

discard-done = { $file } écarté.
discard-done-link = Voir le document écarté, ou le remettre dans sa file
discard-told = { $file } écarté le { $time } par { $actor }.
discard-outcome-already-present = { $destination } : le même fichier s'y trouvait avant Pointsman ; laissé en place
discard-return = Remettre dans sa file
discard-return-short = Remettre dans sa file…
discard-returned = Remis dans sa file le { $time } par { $actor }.
discard-open-document = Ouvrir le document
discard-back = Le document est revenu dans sa file.
discard-return-busy = Rien n'a changé : une autre action concernant le document est en cours. Réessayez dans un moment.
discard-return-expired = Rien n'a changé : l'original a expiré, et le document ne peut donc pas revenir dans sa file.
discard-not-found = Ce document écarté n'existe pas.
return-refused-no-queue = Non remis. La file que le document a quittée et celle de son dossier d'entrée ne sont plus dans la configuration ; le document n'a nulle part où revenir. Il reste écarté.
return-refused-config-invalid = Non remis. La configuration active contient des erreurs ; Pointsman ne remet rien tant qu'elles ne sont pas corrigées. Le document reste écarté.

# ---- L'historique ----

history-discarded = Écarté
history-outcome-discarded = hors de sa file
history-outcome-returned = remis dans sa file le { $time } par { $actor }

# ---- Un document au contenu d'un document écarté ----

document-held-duplicate-discarded-title = Retenu : même contenu déjà écarté
document-held-duplicate-discarded = Le même contenu a été écarté le { $time } par { $actor } (fichier { $file }). Vérifiez que vous voulez celui-ci.
document-held-discard-link = Voir le document écarté
document-held-discarded-confirm-prompt = Envoyer vers { $entry } bien que le même contenu ait été écarté ?
