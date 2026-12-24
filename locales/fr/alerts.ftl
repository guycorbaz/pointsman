# Les courriels. Ils ne nomment ni document, ni file, ni dossier, ni destination : seulement une nature et un nombre.
alert-incident-subject = Pointsman : { $kind }
alert-incident =
    { $count ->
        [one] Pointsman a ouvert un incident : { $kind }.
       *[other] Pointsman a ouvert { $count } incidents : { $kind }.
    }
alert-incident-next = La page des incidents de Pointsman dit de quoi il s'agit, et ce qu'il faut faire.
alert-incident-link = Ouvrir la page des incidents : { $link }
alert-kind-correction-needed = les données d'une application qui reçoit demandent une correction
alert-kind-undo-incomplete = une annulation ne s'est pas terminée
alert-kind-route-not-completed = un document n'a pas été envoyé
alert-kind-routing-overdue = un envoi dure trop longtemps
alert-kind-copy-not-taken = une copie n'a pas été prise à temps
alert-kind-snapshot-failed = l'instantané de la nuit a échoué
alert-kind-purge-failed = les suppressions de la nuit ont échoué
alert-arrival-subject = Pointsman : de nouveaux documents attendent
alert-arrival =
    { $count ->
        [one] De nouveaux documents sont arrivés. Un document attend dans Pointsman.
       *[other] De nouveaux documents sont arrivés. { $count } documents attendent dans Pointsman.
    }
alert-arrival-link = Ouvrir Pointsman : { $link }
alert-test-subject = Pointsman : courriel d'essai
alert-test = Voici le courriel d'essai que vous avez demandé. Le serveur de messagerie l'a accepté : les courriels de Pointsman peuvent donc vous parvenir.
alert-test-link = Ouvrir Pointsman : { $link }
alert-footer = Pointsman a envoyé ce courriel de lui-même. Il ne nomme volontairement aucun document.
