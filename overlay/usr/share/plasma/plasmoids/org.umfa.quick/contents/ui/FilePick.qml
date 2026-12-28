import QtQuick
import QtQuick.Dialogs

// Loaded only when asked for, so that the widget works without the dialog module
FileDialog {
    property string device
    signal picked(string device, var files)
    title: "Choose what to send to your phone"
    fileMode: FileDialog.OpenFiles
    onAccepted: picked(device, selectedFiles.map(file => file.toString()))
}
