import QtQuick.Dialogs

// Loaded only when asked for, so that the rest works without the dialog module
FileDialog {
    title: "Open a document"
    nameFilters: ["PDF documents (*.pdf)", "All files (*)"]
    onAccepted: window.open(selectedFile.toString())
}
