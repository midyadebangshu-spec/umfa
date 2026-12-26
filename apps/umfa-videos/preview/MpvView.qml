import QtQuick

// A still picture where mpv would draw the film, for preview.sh only
Image {
    property var handle
    signal ready()
    signal failed()
    fillMode: Image.PreserveAspectCrop
    source: ""
    Component.onCompleted: ready()
}
