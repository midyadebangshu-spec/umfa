import QtQuick

// A round glass button: screenshot, settings, lock, power
Item {
    id: button
    property string mark: ""
    property string label: ""
    signal clicked()

    width: 40
    height: 40
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: label
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Glass {
        width: parent.width
        height: parent.height
        y: hit.containsMouse ? -2 : 0
        color: hit.containsMouse ? view.lit : view.soft
        border.width: button.activeFocus ? 2 : 1
        border.color: button.activeFocus ? view.ink : view.rim
        scale: hit.pressed ? 0.92 : 1
        Behavior on y { NumberAnimation { duration: 180 * view.motion; easing.type: Easing.OutBack } }
        Behavior on scale { NumberAnimation { duration: 90 * view.motion } }
        Behavior on color { ColorAnimation { duration: 140 * view.motion } }
        Glyph { anchors.centerIn: parent; mark: button.mark; color: view.ink }
    }
    MouseArea { id: hit; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: button.clicked() }
}
