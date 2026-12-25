import QtQuick
import QtQuick.Controls.impl

// A small picture in a rounded square
Rectangle {
    id: tile
    property string icon: ""
    property int size: 28
    property color ink: window.ink
    width: size
    height: size
    radius: size * 0.3
    color: window.tonal
    IconImage {
        anchors.centerIn: parent
        width: Math.round(tile.size * 0.55)
        height: width
        sourceSize: Qt.size(width, height)
        source: tile.icon === "" ? "" : "icons/" + tile.icon + ".svg"
        color: tile.ink
    }
}
