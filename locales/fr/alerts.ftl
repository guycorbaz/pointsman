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
alert-digest-subject = Pointsman : ce qui attend
alert-digest-nothing = Rien n'attend dans Pointsman : aucun document, aucun fichier laissé dans un dossier d'entrée et aucun incident ouvert.
alert-digest-intro = Voici ce qui attend dans Pointsman en ce moment.
alert-digest-documents =
    { $count ->
        [0] Aucun document n'attend.
        [one] Un document attend.
       *[other] { $count } documents attendent.
    }
alert-digest-held =
    { $count ->
        [one] L'un d'eux est retenu.
       *[other] { $count } d'entre eux sont retenus.
    }
alert-digest-files =
    { $count ->
        [0] Aucun fichier n'est laissé dans un dossier d'entrée.
        [one] Un fichier est dans un dossier d'entrée et n'a pas été pris :
       *[other] { $count } fichiers sont dans les dossiers d'entrée et n'ont pas été pris :
    }
alert-digest-incidents =
    { $count ->
        [0] Aucun incident n'est ouvert.
        [one] Un incident est ouvert :
       *[other] { $count } incidents sont ouverts :
    }
alert-digest-incident = { $count } : { $kind }
alert-digest-link = Ouvrir la vue d'ensemble de Pointsman : { $link }
alert-test-subject = Pointsman : courriel d'essai
alert-test = Voici le courriel d'essai que vous avez demandé. Le serveur de messagerie l'a accepté : les courriels de Pointsman peuvent donc vous parvenir.
alert-test-link = Ouvrir Pointsman : { $link }
alert-footer = Pointsman a envoyé ce courriel de lui-même. Il ne nomme volontairement aucun document.
