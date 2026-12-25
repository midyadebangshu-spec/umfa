import QtQuick
import QtQuick.Controls.impl

// An arrow or a cross lying over a picture
Rectangle {
    id: round
    property string icon: ""
    property string label: ""
    signal clicked()
    width: 40
    height: 40
    radius: 20
    color: press.containsMouse ? "#E6000000" : "#A6000000"
    border.width: activeFocus ? 2 : 1
    border.color: activeFocus ? "#FFFFFF" : "#40FFFFFF"
    scale: press.pressed ? 0.94 : 1
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: label
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    IconImage { anchors.centerIn: parent; width: 18; height: 18; sourceSize: Qt.size(18, 18); source: "icons/" + round.icon + ".svg"; color: "#FFFFFF" }
    MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: round.clicked() }
}
