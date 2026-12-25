import QtQuick

// One key. It lifts a little under the pointer and sinks when pressed
Rectangle {
    id: button
    property string text: ""
    property string name: text
    // 0 a figure, 1 a sign, 2 equals
    property int kind: 0
    property bool small: false
    signal pressed()
    radius: height / 2
    color: kind === 2 ? (area.containsMouse ? "#FFD633" : "#FFCC00")
        : kind === 1 ? (area.containsMouse ? window.line : window.sign)
        : area.containsMouse ? window.keyUp : window.key
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    scale: area.pressed ? 0.95 : area.containsMouse ? 1.04 : 1
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: name
    Keys.onSpacePressed: pressed()
    Behavior on scale { NumberAnimation { duration: 110 * window.motion; easing.type: Easing.OutCubic } }
    Txt {
        anchors.centerIn: parent
        text: button.text
        color: button.kind === 2 ? "#14151A" : window.ink
        font.pixelSize: button.small ? 13 : 22
        font.weight: button.small || button.kind === 2 ? Font.DemiBold : Font.Normal
    }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: button.pressed() }
}
