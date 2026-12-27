import QtQuick
import QtQuick.Controls.impl

// One of the little line pictures, in any colour
IconImage {
    property string pic
    property int across: 16
    width: across
    height: across
    sourceSize: Qt.size(across, across)
    source: pic ? "icons/" + pic + ".svg" : ""
}
