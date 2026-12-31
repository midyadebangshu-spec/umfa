// Tells of each new screenshot. In a file of its own, so that a missing module only
// loses the preview.
import QtQuick
import Qt.labs.folderlistmodel

Item {
    id: watch
    property alias folder: files.folder   // one that exists: a missing one lists somewhere else
    signal taken(string path)
    visible: false

    function look() {
        if (files.status !== FolderListModel.Ready || files.count === 0) return
        const modified = files.get(0, "fileModified")
        if (modified && pick.fresh(files.get(0, "fileName"), modified.getTime(), Date.now())) taken(files.get(0, "filePath"))
    }
    ShotPick { id: pick }
    FolderListModel {
        id: files
        nameFilters: ["Screenshot_*.png"]
        showDirs: false
        sortField: FolderListModel.Time    // the newest first
        onCountChanged: watch.look()
        onStatusChanged: watch.look()
    }
}
