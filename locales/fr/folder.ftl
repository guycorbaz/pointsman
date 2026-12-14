# The folders of a destination that a person chooses for each document.

# Where a copy is: the destination, then the folder chosen there.
folder-place = { $destination } › { $folder }
folder-entry = choisir un dossier
folder-into = La copie va dans le sous-dossier { $subfolder } du dossier que vous choisissez.
folder-search = Chercher un dossier
folder-search-button = Chercher
folder-refresh = Actualiser
folder-recent = Dossiers récents
folder-all =
    { $count ->
        [one] { $count } dossier
       *[other] { $count } dossiers
    }
folder-none = Il n'y a aucun dossier à choisir ici. Créez-en un dans { $destination }, puis actualisez.
folder-none-unmarked = Pointsman ne trouve aucun dossier à choisir ici. Le partage de { $destination } n'est peut-être pas monté : vérifiez-le d'abord. S'il est monté, créez-y un dossier, puis actualisez.
folder-found =
    { $count ->
        [0] Aucun dossier n'a ces mots dans son nom.
        [one] { $count } dossier trouvé
       *[other] { $count } dossiers trouvés
    }
folder-waiting = Pointsman lit les dossiers…
folder-unavailable = Les dossiers de { $destination } ne peuvent pas être montrés : { $reason }.
folder-unavailable-others = Les dossiers de { $destination } ne peuvent pas être montrés : { $reason }. Les entrées qui mènent ailleurs fonctionnent toujours.
folder-delivered = ce document a une copie ici
