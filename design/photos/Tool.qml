import QtQuick
import QtQuick.Controls.impl

// A round button with a picture
Item {
    id: tool
    property string icon
    property bool lit: false
    property color tint: app.ink
    width: 32
    height: 32
    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: app.dark ? "#2EFFFFFF" : "#1414151A"
        visible: tool.lit || area.containsMouse
    }
    IconImage { anchors.centerIn: parent; width: 18; height: 18; sourceSize: Qt.size(18, 18); source: "icons/" + tool.icon + ".svg"; color: tool.tint }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor }
}
