# ---- First run ----

firstrun-title = Configurer Pointsman
firstrun-help = Ajoutez ces éléments dans l'ordre, ou importez un fichier de configuration. Un dossier d'entrée a besoin d'une file. Une entrée a besoin d'une file, et soit d'une destination, soit d'une autre file à ouvrir.
firstrun-destination = Ajouter une destination
firstrun-queue = Ajouter une file
firstrun-input = Ajouter un dossier d'entrée
firstrun-entry = Ajouter une entrée et son envoi
firstrun-done = fait
firstrun-next = À faire maintenant
firstrun-or-import = Ou importer un fichier de configuration
firstrun-ready = Pointsman est prêt. Un document déposé dans { $input } apparaît dans sa file quand il n'a plus changé pendant le temps réglé pour ce dossier.
firstrun-open-queue = Ouvrir { $queue }

# ---- The sections ----

configurator-sections = Sections de la configuration
configurator-exchange = Import et export
configurator-path = Le chemin d'un document
configurator-path-input = Un fichier arrive dans ce dossier. Pointsman le prend quand il ne change plus.
configurator-path-queue = Le document attend ici une personne.
configurator-path-entry = La personne choisit une des entrées que propose la file. Une entrée peut aussi ouvrir une autre file, où attend le choix suivant.
configurator-path-destination = Chaque destination de l'envoi de cette entrée reçoit une copie.
configurator-destination-intro = Une destination est un dossier qui reçoit des copies des documents. L'envoi d'une entrée dit quelles destinations reçoivent une copie.
configurator-queue-intro = Une file contient les documents qui attendent un choix. Les dossiers d'entrée et les entrées d'autres files la remplissent, et ses propres entrées sont les choix qu'elle propose.
configurator-input-intro = Un dossier d'entrée est un dossier dans lequel Pointsman prend des fichiers. Chaque dossier d'entrée met ses documents dans une seule file.
configurator-entry-intro = Une entrée est un choix que propose une file. Son envoi nomme les destinations qui reçoivent une copie du document, ou elle ouvre une autre file et ne copie rien.
configurator-destination-list = Destinations
configurator-destination-add = Ajouter une destination
configurator-destination-none = Pas encore de destination.
configurator-queue-list = Files
configurator-queue-add = Ajouter une file
configurator-queue-none = Pas encore de file.
configurator-input-list = Dossiers d'entrée
configurator-input-add = Ajouter un dossier d'entrée
configurator-input-none = Pas encore de dossier d'entrée.
configurator-entry-list = Entrées
configurator-entry-add = Ajouter une entrée
configurator-entry-none = Pas encore d'entrée.
configurator-entry-up = Monter { $entry }
configurator-entry-down = Descendre { $entry }
configurator-destination-tag-takes = enlève les fichiers
configurator-destination-tag-keeps = garde les fichiers
configurator-destination-tag-unknown = inconnu
configurator-destination-tag-removes = supprime sans demander
configurator-destination-tag-choose-folder = dossier choisi à chaque fois
configurator-entry-tag-opens = ouvre une file

# ---- Saving a form ----

configurator-save = Enregistrer
configurator-remove = Supprimer
configurator-saved = Enregistré. La révision active est maintenant la { $number }.
configurator-warnings-title =
    { $count ->
        [one] { $count } avertissement. Il n'empêche pas l'enregistrement.
       *[other] { $count } avertissements. Ils n'empêchent pas l'enregistrement.
    }
configurator-errors-summary =
    { $count ->
        [one] La configuration n'a pas été enregistrée. Corrigez { $count } erreur :
        [1000] La configuration n'a pas été enregistrée. Corrigez au moins 1000 erreurs. Les 1000 premières trouvées :
       *[other] La configuration n'a pas été enregistrée. Corrigez { $count } erreurs :
    }
# $place is a field, or another object.
configurator-finding = { $place } : { $message }
configurator-object = { $object } { $name }
configurator-object-step = { $place }, étape { $number }
configurator-not-found = La configuration active ne contient pas cet élément. Il a peut-être été supprimé ou renommé. Revenez à la page de configuration et choisissez dans ses listes.
configurator-form-unreadable = Ce formulaire n'a pas pu être lu. Rien n'a été enregistré. Ouvrez à nouveau le formulaire.

# ---- The forms ----

configurator-form-title = { $object } · { $name }
configurator-destination-title = Destination
configurator-destination-new = Nouvelle destination
configurator-queue-title = File
configurator-queue-new = Nouvelle file
configurator-input-title = Dossier d'entrée
configurator-input-new = Nouveau dossier d'entrée
configurator-entry-title = Entrée
configurator-entry-new = Nouvelle entrée
# The long help of a setting: its texts are in help.ftl.
configurator-help-button = Aide : { $label }
configurator-help-close = Fermer
configurator-help-when = Quand le changer :
configurator-help-safe = En cas de doute :
configurator-help-example = Exemple :
configurator-situations = Quels réglages conviennent à l'application qui reçoit ?
configurator-situations-help = Cherchez la situation qui ressemble à la vôtre, puis choisissez vous-même les réglages ci-dessous. Rien ici ne change le formulaire.
configurator-choose = Choisir…
configurator-label = Libellé
configurator-label-help = Le nom affiché, sur une ligne d'au plus 80 caractères.
configurator-label-optional = Libellé (facultatif)
configurator-label-optional-help = Le nom affiché, sur une ligne d'au plus 80 caractères. S'il est vide, l'identifiant s'affiche.
configurator-id = Identifiant
configurator-id-help = Lettres minuscules sans accent, chiffres et traits d'union simples. Il ne peut plus changer après le premier enregistrement.
configurator-id-fixed = Identifiant
configurator-id-fixed-help = Un identifiant ne peut plus changer après le premier enregistrement.

configurator-destination-path = Dossier
configurator-destination-path-help = Le dossier qui reçoit les copies. Pointsman ne le crée jamais.
configurator-destination-consumer = Ce que deviennent les fichiers ici
configurator-destination-consumer-takes = L'application qui reçoit enlève chaque fichier
configurator-destination-consumer-keeps = Les fichiers restent dans le dossier
configurator-destination-consumer-unknown = Inconnu
configurator-destination-consumer-help = Pointsman s'en sert pour formuler ses comptes rendus et pour choisir l'ordre des copies. En cas de doute, gardez « Inconnu » : Pointsman considère alors que chaque copie ici a peut-être été prise.
configurator-destination-taken-within = Délai prévu pour qu'un fichier soit pris (minutes, facultatif)
configurator-destination-taken-within-help = Quand une copie est encore là après ce délai, Pointsman le signale sur la page des incidents. Il ne supprime jamais cette copie. Laissez vide pour n'avoir aucun délai.
configurator-destination-allow-delete = Pointsman peut supprimer ici ses propres copies inchangées sans demander
configurator-destination-allow-delete-help = Seulement après un envoi échoué, ou quand un envoi est annulé ou un document écarté. Laissez décoché si autre chose que l'application qui reçoit s'appuie sur les fichiers d'ici. Décoché, Pointsman laisse la copie et demande à une personne.
configurator-destination-marker = Fichier témoin (facultatif)
configurator-destination-marker-help = Tant que le fichier témoin manque, Pointsman refuse d'envoyer ici : cela montre que le partage n'est pas monté. Si l'application qui reçoit prend ou supprime les fichiers inconnus, placez le témoin dans le dossier parent.
configurator-destination-marker-place = Emplacement du fichier témoin
configurator-destination-marker-inside = Dans ce dossier
configurator-destination-marker-parent = Dans le dossier parent
configurator-destination-marker-resolved = Pointsman cherche { $path }
configurator-destination-staging = Dossier de préparation (facultatif)
configurator-destination-staging-help = Pointsman écrit d'abord chaque copie ici et ne la place dans la destination qu'une fois complète et vérifiée. Utilisez un dossier à côté de la destination, pas à l'intérieur, si l'application qui reçoit regarde aussi les sous-dossiers.
configurator-destination-advanced = Avancé
configurator-destination-choose-folder = Une personne choisit ici un dossier pour chaque document
configurator-destination-choose-folder-help = La vue de la file montre alors les dossiers de la destination, tels qu'ils sont à ce moment. Pointsman ne les crée, ne les renomme et ne les supprime jamais.
configurator-destination-subfolder = Sous-dossier du dossier choisi (facultatif)
configurator-destination-subfolder-help = La copie va dans ce sous-dossier. Pointsman le crée s'il manque. Laissez vide pour livrer dans le dossier choisi lui-même.
configurator-destination-exclude = Dossiers que personne ne peut choisir (facultatif)
configurator-destination-exclude-help = Un motif par ligne, par exemple archive*. Les noms qui commencent par un point ne sont jamais montrés.
configurator-destination-watches-subfolders = L'application regarde aussi dans les sous-dossiers
configurator-destination-watches-subfolders-help = Cochez si l'application qui reçoit prend aussi les fichiers des sous-dossiers. Pointsman refuse alors un dossier de préparation placé dans la destination.
configurator-destination-collision = Quand un fichier du même nom s'y trouve déjà
configurator-destination-collision-suffix = Ajouter un numéro : facture (2).pdf
configurator-destination-collision-refuse = Ne pas livrer : l'envoi échoue
configurator-destination-collision-help = Pointsman n'écrase jamais un fichier. Choisissez « Ne pas livrer » si l'application qui reçoit ne supporte pas un nom modifié.
configurator-destination-file-mode = Mode des fichiers (facultatif)
configurator-destination-file-mode-help = Droits donnés à chaque copie, pour que l'application qui reçoit puisse la lire ou la modifier. Pouvoir la supprimer dépend des droits du dossier. Laissez vide pour garder le réglage par défaut de Pointsman.
configurator-destination-file-group = Groupe des fichiers (facultatif)
configurator-destination-file-group-help = Groupe numérique donné à chaque copie. Le conteneur de Pointsman doit en faire partie.
configurator-destination-copy-timeout = Délai par copie (secondes)
configurator-destination-copy-timeout-help = Une copie qui dure plus longtemps échoue, pour qu'un partage qui ne répond plus ne bloque pas tous les envois.

configurator-input-path = Dossier
configurator-input-path-help = Le dossier dans lequel Pointsman prend des fichiers. Ses sous-dossiers ne sont pas surveillés.
configurator-input-queue = File
configurator-input-queue-help = La file dans laquelle entrent les documents.
configurator-input-scan-interval = Temps entre deux passages dans le dossier (secondes)
configurator-input-scan-interval-help = De 2 à 3600.
configurator-input-quiet-period = Temps sans changement avant de prendre un fichier (secondes)
configurator-input-quiet-period-help = De 5 à 86400. Choisissez un temps plus long pour un dossier rempli par un outil de synchronisation.
configurator-input-check-complete = Vérifier que les fichiers PDF et JPEG sont complets
configurator-input-check-complete-help = Un fichier qui ne se termine pas comme un fichier complet reste dans l'entrée et est revérifié à chaque passage. Un scan ou un transfert encore en cours n'est donc pas pris.
configurator-input-reappear = Supprimer à nouveau un fichier qui revient dans les (jours)
configurator-input-reappear-help = Certains outils de synchronisation remettent un fichier supprimé. Pointsman supprime à nouveau un tel fichier, sans nouveau document, s'il est identique à un fichier déjà pris. 0 désactive ce contrôle.
configurator-input-ignore = Noms de fichiers à ignorer (facultatif)
configurator-input-ignore-help = Un motif par ligne, par exemple *.tmp.

configurator-entry-description = Description sur une ligne
configurator-entry-description-help = Affichée sous le libellé dans la vue de la file, au plus 200 caractères.
configurator-entry-queue = File
configurator-entry-queue-help = La file qui propose cette entrée.
configurator-entry-does = Ce que fait cette entrée
configurator-entry-does-route = Copier le document
configurator-entry-does-open = Ouvrir une autre file
configurator-entry-does-help = Soit elle copie le document vers les destinations de son envoi, soit elle le déplace dans une autre file pour un second choix. Jamais les deux : laissez l'autre partie sur « Choisir… ».
configurator-entry-opens = File à ouvrir
configurator-entry-opens-help = La file où le document attend le choix suivant. Rien n'est copié.
configurator-entry-route = Envoi
configurator-entry-route-help = Ce qui arrive, dans cet ordre, à un document pour lequel cette entrée est choisie. Chaque destination apparaît au plus une fois.
configurator-route-step = Étape { $number } : copier vers
configurator-route-up = Monter l'étape { $number }
configurator-route-down = Descendre l'étape { $number }
configurator-route-remove = Supprimer l'étape { $number }
configurator-route-add-copy = Ajouter une copie
configurator-route-release = Libérer l'original

configurator-settings = Réglages
configurator-settings-help = L'espace libre à garder, l'instantané de la nuit, les durées de conservation et les courriels. Ils valent pour l'ensemble des dossiers d'entrée, files, entrées et destinations.
configurator-settings-open = Modifier les réglages
configurator-settings-min-free = Espace libre minimum pour les données de Pointsman (Mio)
configurator-settings-min-free-help = En dessous, Pointsman ne prend plus de nouveau fichier et saute l'instantané de la nuit. Un avertissement apparaît en dessous du double de cette valeur.
configurator-settings-snapshot = Écrire un instantané chaque nuit
configurator-settings-snapshot-help = Une copie cohérente de la base et des documents de Pointsman, que votre sauvegarde conserve. La procédure de restauration s'en sert.
configurator-settings-snapshot-at = Heure de l'instantané
configurator-settings-snapshot-at-help = Heure locale du conteneur, au format HH:MM.
configurator-settings-snapshot-off = Sans instantané, la perte du dossier de données fait perdre tous les documents en attente. Réactivez-le, sauf si vous acceptez cette perte.
configurator-settings-purge = Supprimer chaque nuit ce qui a été conservé assez longtemps
configurator-settings-purge-help = Sans cela, Pointsman conserve tout, et les trois durées ci-dessous ne changent rien.
configurator-settings-originals = Conserver les originaux pendant (jours)
configurator-settings-originals-help = À compter de l'envoi ou de la mise à l'écart du document. Un document en attente conserve toujours son original.
configurator-settings-fingerprints = Reconnaître un même contenu pendant (jours)
configurator-settings-fingerprints-help = Pendant cette durée après son dernier envoi ou sa dernière mise à l'écart, un même contenu est retenu quand il revient. Cette durée doit dépasser celle des originaux.
configurator-settings-journal = Conserver le journal pendant (jours)
configurator-settings-journal-help = Au moins aussi longtemps que les originaux. Un document quitte l'historique avec son dernier événement du journal.
configurator-settings-mail = Serveur de messagerie
configurator-settings-mail-host = Nom du serveur de messagerie
configurator-settings-mail-host-help = Le serveur qui envoie les courriels de Pointsman. Laissez vides tous les champs du serveur de messagerie pour n'envoyer aucun courriel.
configurator-settings-mail-port = Port
configurator-settings-mail-port-help = En général 587 avec STARTTLS, et 465 avec TLS dès le début.
configurator-settings-mail-security = Chiffrement
configurator-settings-mail-security-help = Pointsman n'envoie jamais de courriel sans chiffrement, et vérifie toujours le certificat du serveur.
configurator-settings-mail-security-starttls = STARTTLS : chiffré avant tout envoi
configurator-settings-mail-security-tls = TLS dès le début
configurator-settings-mail-user = Nom d'utilisateur
configurator-settings-mail-user-help = Le nom qui ouvre la session sur le serveur de messagerie. Laissez vide si le serveur n'en demande pas. Le mot de passe se règle sous ce formulaire.
configurator-settings-mail-sender = Adresse de l'expéditeur
configurator-settings-mail-sender-help = L'adresse d'où viennent les courriels. Le serveur de messagerie doit l'accepter.
configurator-settings-mail-recipient = Adresse du destinataire
configurator-settings-mail-recipient-help = La seule adresse qui reçoit tous les courriels.
configurator-settings-alerts = Courriels
configurator-settings-alert-kinds = Incidents qui envoient un courriel
configurator-settings-alert-kinds-help = Un courriel pour chaque incident d'une nature cochée, à son ouverture. Un courriel ne nomme aucun document.
configurator-settings-alert-language = Langue des courriels
configurator-settings-alert-language-help = Un courriel a une seule langue, quel que soit le navigateur de la personne qui le lit.
configurator-settings-alert-language-en = Anglais
configurator-settings-alert-language-fr = Français
configurator-settings-alert-arrival = Envoyer un courriel à l'arrivée de nouveaux documents
configurator-settings-alert-arrival-help = Un seul courriel, qui dit combien de documents attendent. Il ne nomme aucun document.
configurator-settings-alert-arrival-pause = Pause entre deux courriels de nouveaux documents (minutes)
configurator-settings-alert-arrival-pause-help = Au plus un tel courriel pendant cette durée. Laissez vide pour 60 minutes.
configurator-settings-digest-days = Jours du récapitulatif
configurator-settings-digest-days-help = Chaque jour coché, un courriel dit combien de documents, de fichiers et d'incidents attendent. Il ne nomme aucun document. Sans jour coché, aucun récapitulatif n'est envoyé.
configurator-settings-digest-day-mon = Lundi
configurator-settings-digest-day-tue = Mardi
configurator-settings-digest-day-wed = Mercredi
configurator-settings-digest-day-thu = Jeudi
configurator-settings-digest-day-fri = Vendredi
configurator-settings-digest-day-sat = Samedi
configurator-settings-digest-day-sun = Dimanche
configurator-settings-digest-at = Heure du récapitulatif
configurator-settings-digest-at-help = Heure locale du conteneur, au format HH:MM. Laissez vide pour 07:00.
configurator-settings-address = Adresse de Pointsman
configurator-settings-address-help = L'adresse que l'on saisit pour ouvrir Pointsman. Avec elle, chaque courriel contient un lien vers Pointsman. Laissez vide pour des courriels sans lien.
configurator-mail-password = Mot de passe du serveur de messagerie
configurator-mail-password-help = Le mot de passe est conservé dans la base de Pointsman, à part de la configuration : aucun export ne le contient, et aucune page ne le montre. Il n'y est pas chiffré, et l'instantané de la nuit le contient aussi.
configurator-mail-password-stored = Un mot de passe est enregistré.
configurator-mail-password-none = Aucun mot de passe n'est enregistré.
configurator-mail-password-new = Nouveau mot de passe
configurator-mail-password-set = Enregistrer ou remplacer le mot de passe
configurator-mail-password-remove = Supprimer le mot de passe
configurator-mail-test = Courriel d'essai
configurator-mail-test-help = Pointsman envoie un courriel au destinataire, avec les réglages tels qu'ils sont enregistrés et le mot de passe enregistré. Enregistrez d'abord le formulaire ci-dessus.
configurator-mail-test-send = Envoyer un courriel d'essai
mail-password-set = Le mot de passe du serveur de messagerie est enregistré.
mail-password-removed = Le mot de passe du serveur de messagerie est supprimé.
mail-password-empty = Rien n'a changé : le champ du mot de passe était vide. Saisissez le mot de passe, puis choisissez « Enregistrer ou remplacer le mot de passe ».
mail-password-too-long = Rien n'a changé : le mot de passe dépasse 1024 octets. Vérifiez votre saisie.
mail-test-sent = Le serveur de messagerie a accepté le courriel d'essai. Cherchez-le dans la boîte du destinataire.
mail-test-no-server = Aucun courriel n'a été envoyé : les réglages ne nomment aucun serveur de messagerie. Renseignez le serveur de messagerie, enregistrez, puis envoyez à nouveau le courriel d'essai.
mail-test-failed = Le courriel d'essai n'a pas été envoyé : { $reason }. Vérifiez le serveur de messagerie, ses réglages et le mot de passe, puis réessayez.
