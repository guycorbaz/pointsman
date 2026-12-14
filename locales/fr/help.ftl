# The long help of each setting: see locales/en/help.ftl.

# ---- Every object ----

help-label =
    .what = Le nom que l'on lit sur les pages de Pointsman. Il n'a aucun effet sur l'endroit où vont les fichiers.
    .when = Changez-le quand vous voulez, par exemple si l'on ne reconnaît pas ce nom.
    .safe = Prenez un nom court qui dit à quoi cela sert.
    .example = Import comptable, pour une destination. Courrier du jour, pour une file.
help-id =
    .what = Le nom que Pointsman utilise lui-même, par exemple dans le fichier de configuration et dans les adresses des pages.
    .when = Choisissez-le quand vous ajoutez l'élément. Il ne peut plus changer après le premier enregistrement.
    .safe = Prenez le libellé en minuscules sans accent, avec des traits d'union à la place des espaces.
    .example = import-comptable, pour le libellé Import comptable.

# ---- A destination ----

help-destination-path =
    .what = Le dossier où Pointsman place ses copies. Écrivez son chemin tel que le conteneur de Pointsman le voit.
    .when = Changez-le quand l'application qui reçoit cherche ses fichiers dans un autre dossier.
    .safe = Prenez le dossier que l'application surveille déjà. Il doit exister, et ne peut pas être un dossier d'entrée.
    .example = /nas/comptabilite/import, un chemin entier qui commence par /.
help-destination-consumer =
    .what = Dit ce que l'application qui reçoit fait des fichiers trouvés ici. Ce choix change l'ordre des copies et les mots des comptes rendus.
    .when = Changez-le quand vous savez ce que devient un fichier dans ce dossier. Les situations en haut de ce formulaire vous aident à choisir.
    .safe = Gardez « { configurator-destination-consumer-unknown } ». Pointsman dit alors qu'une copie absente a peut-être déjà été prise.
help-destination-taken-within =
    .what = Le temps laissé à l'application qui reçoit pour prendre une copie ici. Passé ce délai, Pointsman ouvre un incident. Il ne supprime ni ne déplace jamais la copie.
    .when = Remplissez ce champ quand une copie qui reste ici est le signe d'un problème. Il n'a d'effet que si l'application enlève chaque fichier, et demande un fichier témoin.
    .safe = Laissez vide : Pointsman n'attend alors rien. Sinon, prenez un délai plus long que le temps dont l'application a besoin, de 1 à 43200 minutes.
    .example = 1440, c'est-à-dire un jour.
help-destination-allow-delete =
    .what = Permet à Pointsman de supprimer des copies ici après un envoi échoué, ou quand un envoi est annulé ou un document écarté. Il ne supprime que ses propres copies, restées inchangées. Cette suppression est définitive.
    .when = Cochez quand l'application enlève les fichiers et que rien d'autre n'utilise ce dossier.
    .safe = Laissez décoché. Pointsman laisse alors ses copies en place jusqu'à ce qu'une personne décide.
help-destination-marker =
    .what = Un fichier qui montre que le partage réseau est monté. Sans lui, Pointsman peut prendre le dossier vide sous un partage non monté pour le vrai.
    .when = Utilisez-en un pour chaque dossier d'un partage réseau. Créez vous-même le fichier vide sur le partage, puis écrivez son nom ici.
    .safe = Utilisez un fichier témoin. Laissez vide seulement quand le dossier n'est pas sur un partage réseau.
    .example = .monte, un fichier vide sur le partage.
help-destination-marker-place =
    .what = Dit si Pointsman cherche le fichier témoin dans la destination ou dans son dossier parent. Sans fichier témoin, ce choix n'a aucun effet.
    .when = Choisissez « { configurator-destination-marker-parent } » quand l'application prend ou supprime les fichiers qu'elle ne connaît pas.
    .safe = Choisissez « { configurator-destination-marker-parent } » quand ce dossier est sur le même partage. { help-marker-share }
help-marker-share = Un partage monté exactement sur la destination demande une autre solution. Montez plutôt le dossier parent, ou prenez un sous-dossier du partage comme destination.
help-destination-staging =
    .what = Un dossier où Pointsman écrit chaque copie avant de la placer dans la destination. Sans lui, les copies inachevées sont dans la destination, sous des noms qui commencent par un point.
    .when = Utilisez-en un quand l'application lit les fichiers dont le nom commence par un point, ou ne sait pas ignorer des fichiers inachevés.
    .safe = Créez un dossier à côté de la destination et écrivez son chemin ici. Les deux doivent être sur le même montage, sinon Pointsman refuse l'envoi.
    .example = /nas/comptabilite/import-preparation, à côté de /nas/comptabilite/import.
help-destination-choose-folder =
    .what = Laisse une personne choisir, pour chaque document, un des dossiers de la destination. Un dossier créé là-bas peut être choisi tout de suite, sans rien changer ici.
    .when = Cochez quand il y a un dossier par projet ou par client. Un envoi ne peut avoir qu'une seule destination de ce genre.
    .safe = Laissez décoché. Chaque copie va alors dans la destination elle-même.
help-destination-subfolder =
    .what = Le dossier, à l'intérieur du dossier choisi, qui reçoit la copie. Pointsman le crée s'il manque, avec le groupe et le mode des fichiers réglés plus bas.
    .when = Remplissez ce champ quand chaque projet a son propre dossier pour les nouveaux documents.
    .safe = Laissez vide. La copie va alors dans le dossier choisi lui-même.
    .example = arrivees, un seul nom sans barre oblique.
help-destination-exclude =
    .what = Les noms des dossiers que la vue de la file ne montre pas et que personne ne peut choisir. Dans un motif, une étoile remplace n'importe quels caractères.
    .when = Ajoutez un motif pour un dossier créé par un serveur ou un autre programme, par exemple une corbeille.
    .safe = Laissez vide. Pointsman montre alors tous les dossiers, sauf les liens et les noms qui commencent par un point.
    .example = @eaDir, un dossier que créent certains serveurs de fichiers. archive*, pour tous les noms qui commencent par archive.
help-destination-watches-subfolders =
    .what = Dit à Pointsman que l'application prend aussi les fichiers des dossiers placés dans celui-ci. Pointsman refuse alors un dossier de préparation dans la destination.
    .when = Cochez quand l'application regarde dans les sous-dossiers.
    .safe = Cochez. Cela ne change rien d'autre.
help-destination-collision =
    .what = Dit ce que fait Pointsman quand un autre fichier porte ici le même nom. Quand exactement le même fichier est déjà là, il compte comme livré.
    .when = Choisissez « { configurator-destination-collision-refuse } » quand l'application a besoin du nom exact.
    .safe = Gardez « { configurator-destination-collision-suffix } ». Le document arrive et aucun fichier n'est perdu.
help-destination-file-mode =
    .what = Les droits de chaque copie, en 3 ou 4 chiffres octaux. Les trois derniers sont pour le propriétaire, le groupe et tous les autres.
    .when = Remplissez ce champ quand l'application ne peut pas lire ou modifier les copies. Pouvoir les supprimer dépend des droits du dossier.
    .safe = Laissez vide. Les copies reçoivent alors les droits habituels des nouveaux fichiers.
    .example = 0664, pour que le propriétaire et le groupe puissent lire et écrire, et les autres seulement lire.
help-destination-file-group =
    .what = Le numéro du groupe auquel appartient chaque copie. Le mode des fichiers dit si ce groupe peut les lire ou les modifier.
    .when = Remplissez ce champ quand l'application utilise un autre compte et ne peut pas se servir des copies.
    .safe = Laissez vide. Le conteneur de Pointsman doit faire partie de tout groupe que vous écrivez ici.
    .example = 100, si c'est le numéro du groupe sur votre système.
help-destination-copy-timeout =
    .what = Le temps le plus long pour écrire et vérifier une copie, puis à nouveau pour lui donner son nom. Ensuite, Pointsman abandonne la copie et l'envoi échoue.
    .when = Augmentez-le quand de gros fichiers ou un partage lent font échouer de bonnes copies. Il va de 10 à 3600 secondes.
    .safe = Laissez vide pour utiliser 300 secondes, soit cinq minutes.
    .example = 900, soit quinze minutes.

# ---- An input ----

help-input-path =
    .what = Le dossier où arrivent les fichiers. Pointsman copie chaque fichier dans son propre dossier de données, puis le supprime ici.
    .when = Changez-le quand votre scanner ou vos programmes enregistrent leurs fichiers dans un autre dossier.
    .safe = Prenez un dossier qui ne sert à rien d'autre, car Pointsman le vide. Pointsman doit avoir le droit d'y écrire.
    .example = /nas/documents/scans, un chemin entier qui commence par /.
help-input-queue =
    .what = La file où les documents de ce dossier attendent une personne.
    .when = Choisissez une autre file pour garder ces documents à part, par exemple un grand lot de vieux scans.
    .safe = Choisissez la file de vos documents de tous les jours. Une seule file suffit le plus souvent.
help-input-scan-interval =
    .what = Le temps que Pointsman attend avant de regarder à nouveau dans le dossier. Avec un temps plus court, il voit plus tôt les nouveaux fichiers.
    .when = Augmentez-le quand le partage est lent.
    .safe = Laissez vide pour utiliser 10 secondes.
    .example = 30, pour deux passages par minute.
help-input-quiet-period =
    .what = Le temps pendant lequel un fichier doit rester inchangé avant que Pointsman le prenne. Un scanner écrit peut-être encore un fichier qui change.
    .when = Augmentez-le quand un outil de synchronisation remplit le dossier. Un tel outil peut s'arrêter un moment au milieu d'un fichier.
    .safe = Laissez vide pour utiliser 60 secondes. Un temps plus long est sûr aussi : les documents apparaissent seulement plus tard.
    .example = 600, soit dix minutes, pour un dossier que remplit un outil de synchronisation.
help-input-check-complete =
    .what = Pointsman vérifie que chaque fichier PDF ou JPEG a bien sa fin normale. Il ne vérifie pas les autres types de fichiers.
    .when = Décochez seulement quand des fichiers que vous ouvrez normalement restent dans le dossier comme « peut-être incomplets ».
    .safe = Laissez coché.
help-input-reappear =
    .what = Le nombre de jours pendant lesquels Pointsman supprime un fichier identique remis par un outil de synchronisation. Il vérifie d'abord qu'il a toujours sa propre copie.
    .when = Augmentez-le quand des fichiers supprimés reviennent après un temps plus long. Il va jusqu'à 90 jours.
    .safe = Laissez vide pour utiliser 7 jours.
    .example = 30, pour un ordinateur qui se synchronise une fois par mois.
help-input-ignore =
    .what = Les noms des fichiers que Pointsman ne doit pas prendre. Dans un motif, une étoile remplace n'importe quels caractères.
    .when = Ajoutez un motif quand un autre programme met ses propres fichiers dans ce dossier.
    .safe = Laissez vide. Pointsman laisse toujours de côté les fichiers dont le nom commence par un point ou par ~$.
    .example = *.tmp, pour tous les fichiers dont le nom finit par .tmp.

# ---- An entry ----

help-entry-description =
    .what = Une ligne qui explique ce choix à la personne qui trie les documents.
    .when = Changez-la quand on hésite entre deux entrées.
    .safe = Dites quels documents vont ici et où ils sont envoyés.
    .example = Facture ou reçu : import comptable et archive
help-entry-queue =
    .what = La file où l'on voit ce choix. Une entrée appartient à une seule file.
    .when = Choisissez une autre file quand ce choix concerne d'autres documents. Pour le proposer dans deux files, ajoutez une entrée dans chacune.
    .safe = Pour un premier choix, choisissez la file que remplit votre dossier d'entrée. Pour un second, choisissez celle qu'une autre entrée ouvre.
help-entry-does =
    .what = Dit ce qui arrive quand une personne choisit cette entrée. Elle copie le document, ou le déplace dans une autre file, où la personne continue.
    .when = Ouvrez une autre file quand une seule file aurait besoin de trop d'entrées. La seconde file propose alors les choix plus précis.
    .safe = Gardez « { configurator-entry-does-route } ». Une entrée qui ouvre une file ne copie rien, et le document peut être renvoyé.
help-entry-opens =
    .what = La file où va le document quand une personne choisit cette entrée. Il y prend place selon son âge, et garde les copies déjà livrées.
    .when = Changez-la quand une autre file propose les choix suivants. La file doit exister, et ne peut pas être celle qui propose cette entrée.
    .safe = Choisissez une file qui a déjà ses propres entrées. Sans entrées, un document ne peut y être que renvoyé ou écarté.
help-entry-route =
    .what = Les destinations qui reçoivent une copie quand une personne choisit cette entrée. La dernière étape libère l'original, et le document quitte la file.
    .when = Ajoutez une copie quand un dossier de plus a besoin de ces documents.
    .safe = Commencez par une seule copie. Vous pourrez en ajouter d'autres plus tard.

# ---- The settings ----

help-settings-min-free =
    .what = L'espace libre à garder sur le disque qui contient le dossier de données de Pointsman. En dessous, les documents déjà dans les files peuvent toujours être envoyés.
    .when = Augmentez-le quand d'autres programmes ont besoin de place sur le même disque. Il va de 100 à 1048576 Mio.
    .safe = Prenez 1024, soit 1 Gio.
    .example = 5120, soit 5 Gio.
help-settings-snapshot =
    .what = Pointsman écrit l'instantané dans son propre dossier de données. Votre sauvegarde doit ensuite le copier sur un autre appareil : sur le même disque, ce n'est pas une sauvegarde.
    .when = Décochez seulement si vous acceptez de perdre les documents en attente avec le dossier de données.
    .safe = Laissez coché.
help-settings-snapshot-at =
    .what = L'heure à laquelle Pointsman écrit l'instantané. Elle suit l'horloge du conteneur, qui peut avoir un autre fuseau horaire que vous. Les suppressions de la nuit commencent juste après l'instantané, et à cette heure-là s'il est désactivé.
    .when = Changez-la pour que l'instantané soit fini avant le début de votre sauvegarde.
    .safe = Prenez 02:30, et lancez votre sauvegarde plus tard, par exemple à 04:00.
    .example = 23:15, pour onze heures et quart du soir.
help-settings-purge =
    .what = Chaque nuit après l'instantané, Pointsman supprime les originaux, les empreintes et les événements du journal dont la durée est écoulée. Il ne touche jamais aux copies qu'il a livrées. Rien ne fait revenir ce qui est supprimé.
    .when = Cochez quand vous avez décidé combien de temps les documents peuvent rester ici. Pointsman indique d'abord combien d'originaux la nuit prochaine supprimerait.
    .safe = Laissez décoché tant que vous n'êtes pas sûr des trois durées.
help-settings-originals =
    .what = Le fichier tel qu'il a été pris. Tant que Pointsman l'a, l'historique permet de l'ouvrir, d'annuler son envoi ou de le remettre dans sa file. Ensuite, l'historique dit seulement ce que le document est devenu.
    .when = Raccourcissez cette durée quand des documents personnels ne doivent pas rester longtemps. Elle va de 7 à 36500 jours.
    .safe = Prenez 90, soit environ trois mois.
    .example = 30, pour conserver les originaux un mois.
help-settings-fingerprints =
    .what = Une empreinte est un nombre calculé à partir du contenu d'un fichier. Elle indique à Pointsman qu'un fichier a déjà été envoyé, même après la suppression de son original. Personne ne peut reconstituer le fichier à partir d'elle.
    .when = Allongez cette durée quand les mêmes documents peuvent revenir après plus d'un an. Elle va de 7 à 36500 jours, et doit dépasser celle des originaux.
    .safe = Prenez 365, soit un an.
    .example = 730, pour deux ans.
help-settings-journal =
    .what = Le journal dit qui a fait quoi, et quand, avec les noms des fichiers. L'historique en est tiré. Ce qui attend encore, ou a un incident ouvert, reste aussi longtemps que nécessaire.
    .when = Allongez cette durée quand vous devez pouvoir rendre compte d'envois plus anciens. Elle va de 7 à 36500 jours.
    .safe = Prenez 365, soit un an.
    .example = 730, pour deux ans.

# ---- The three situations of a destination ----

situation-takes = L'application enlève les fichiers
    .sign = Un fichier disparaît du dossier quelque temps après son arrivée : l'application l'importe, puis le supprime.
    .consumer = Pointsman livre alors ici en premier, et annonce comme prise une copie absente.
    .allow-delete = Cochez seulement si rien d'autre n'utilise ce dossier. Sinon, laissez décoché : quelqu'un s'appuie peut-être sur une copie que Pointsman supprimerait.
    .marker-place = L'application supprime peut-être aussi les fichiers qu'elle ne connaît pas. Elle ne touche pas à un fichier témoin placé dans le dossier parent, qui doit être sur le même partage. { help-marker-share }
situation-keeps = Le dossier garde les fichiers
    .sign = Les fichiers restent là où Pointsman les place, comme dans un dossier de classement. Des personnes ou des programmes les y lisent.
    .consumer = Quand vous annulez un envoi, Pointsman vous rappelle alors que quelqu'un s'appuie peut-être déjà sur la copie.
    .allow-delete = Laissez décoché, car quelqu'un s'appuie peut-être déjà sur la copie. Pointsman la laisse alors en place jusqu'à ce qu'une personne décide.
    .marker-place = Rien ne supprime de fichiers dans ce dossier : le fichier témoin y est en sécurité.
situation-unknown = Le comportement n'est pas connu
    .sign = Vous ne savez pas ce que l'application fait des fichiers. Envoyez un fichier d'essai, regardez ce qu'il devient, puis choisissez une des situations ci-dessus.
    .consumer = Pointsman dit alors qu'une copie absente a peut-être déjà été prise, et n'affirme rien de plus.
    .allow-delete = Laissez décoché tant que vous ne savez pas. Une copie supprimée l'est définitivement.
    .marker-place = Le fichier témoin y est en sécurité, quoi que fasse l'application. Ce dossier doit être sur le même partage. { help-marker-share }
# Shown once, after the three situations.
situation-staging = Dans tous les cas, utile si l'application lit les fichiers dont le nom commence par un point, ou ne sait pas ignorer les copies inachevées. Créez-le à côté de la destination, sur le même montage.
