import QtQuick
import QtQuick.Dialogs

// Loaded only when asked for, so that the rest works without the dialog module
FolderDialog {
    title: "Open a folder of photos"
    onAccepted: app.open(selectedFolder.toString())
    Component.onCompleted: open()
}
