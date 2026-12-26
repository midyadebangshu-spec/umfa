import QtQuick

// A capsule to press. `main` makes it the one yellow button of the screen.
Rectangle {
    id: button
    property string text
    property bool main: false
    signal clicked()
    implicitWidth: Math.max(86, word.implicitWidth + 30)
    implicitHeight: 32
    radius: height / 2
    color: main ? app.accent : press.containsMouse ? app.line : app.tonal
    border.width: activeFocus ? 2 : 0
    border.color: app.ink
    scale: press.pressed ? 0.97 : 1
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: text
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Txt { id: word; anchors.centerIn: parent; text: button.text; font.weight: Font.DemiBold; font.pixelSize: 12; color: button.main ? "#14151A" : app.ink }
    MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: button.clicked() }
}
