# The folders of a destination that a person chooses for each document.

# Where a copy is: the destination, then the folder chosen there.
folder-place = { $destination } › { $folder }
folder-entry = choose a folder
folder-into = The copy goes into the subfolder { $subfolder } of the folder that you choose.
folder-search = Search a folder
folder-search-button = Search
folder-refresh = Refresh
folder-recent = Recent folders
folder-all =
    { $count ->
        [one] 1 folder
       *[other] { $count } folders
    }
folder-none = There is no folder to choose here. Create one in { $destination }, then refresh.
folder-none-unmarked = Pointsman finds no folder to choose here. The share of { $destination } may not be mounted: check this first. If it is mounted, create a folder there, then refresh.
folder-found =
    { $count ->
        [0] No folder has these words in its name.
        [one] 1 folder found
       *[other] { $count } folders found
    }
folder-waiting = Pointsman is reading the folders…
folder-unavailable = The folders of { $destination } cannot be shown: { $reason }.
folder-unavailable-others = The folders of { $destination } cannot be shown: { $reason }. The entries for other places still work.
folder-delivered = this document has a copy here
