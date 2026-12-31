// How many things are in the Trash, as it changes. In a file of its own, so that a
// missing module only loses the bump and the full-bin picture.
import QtQuick
import Qt.labs.folderlistmodel

Item {
    id: watch
    property alias folder: files.folder   // one that exists: a missing one lists somewhere else
    readonly property int count: files.status === FolderListModel.Ready ? files.count : -1
    visible: false
    FolderListModel {
        id: files
        showDirs: true
        showHidden: true
        showDotAndDotDot: false
    }
}
