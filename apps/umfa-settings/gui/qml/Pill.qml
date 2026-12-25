import QtQuick

// A button that leads somewhere else
Rectangle {
    id: pill
    property string text: ""
    signal clicked()
    implicitWidth: Math.max(78, word.implicitWidth + 26)
    implicitHeight: 28
    radius: 14
    color: press.containsMouse ? window.line : window.tonal
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    scale: press.pressed ? 0.96 : 1
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: text
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Behavior on scale { NumberAnimation { duration: 100 * window.motion } }
    Txt { id: word; anchors.centerIn: parent; text: pill.text; font.weight: Font.DemiBold; font.pixelSize: 12 }
    MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: pill.clicked() }
}
