import QtQuick
import QtQuick.Dialogs

// Loaded only when asked for, so that the rest works without the dialog module
FileDialog {
    property string device
    title: "Choose what to send"
    fileMode: FileDialog.OpenFiles
    onAccepted: window.phone("send", device, selectedFiles.map(file => file.toString()).join("\n"))
    Component.onCompleted: open()
}
