import QtQuick
import QtQuick.Controls.impl

// A round button with a picture, which says what it does when pointed at
Item {
    id: tool
    property string icon
    property string name
    property bool lit: false
    property color tint: app.ink
    signal clicked()
    width: 32
    height: 32
    opacity: enabled ? 1 : 0.35
    activeFocusOnTab: enabled
    Accessible.role: Accessible.Button
    Accessible.name: name
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: app.dark ? "#2EFFFFFF" : "#1414151A"
        visible: tool.lit || area.containsMouse
        border.width: tool.activeFocus ? 2 : 0
        border.color: app.ink
    }
    IconImage { anchors.centerIn: parent; width: 18; height: 18; sourceSize: Qt.size(18, 18); source: "icons/" + tool.icon + ".svg"; color: tool.tint }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tool.clicked() }
    Rectangle {
        visible: area.containsMouse && tool.name !== ""
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.bottom; topMargin: 8 }
        width: tip.implicitWidth + 16
        height: 24
        radius: 7
        z: 10
        color: app.dark ? "#3A4150" : "#14151A"
        Txt { id: tip; anchors.centerIn: parent; text: tool.name; color: "#FFFFFF"; font.pixelSize: 12 }
    }
}
