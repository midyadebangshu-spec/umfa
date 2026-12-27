import QtQuick

// A button. `main` is the one thing to press, in yellow
Rectangle {
    id: button
    property string label
    property bool main: false
    signal chosen()

    width: Math.ceil(words.implicitWidth) + 28
    height: 30
    radius: 6
    color: main ? window.accent : over.containsMouse ? window.tonal : window.card
    opacity: !enabled ? 0.5 : over.pressed ? 0.8 : 1
    border.width: activeFocus ? 2 : main ? 0 : 1
    border.color: activeFocus ? window.ink : window.line
    activeFocusOnTab: true
    Keys.onReturnPressed: chosen()
    Keys.onSpacePressed: chosen()

    Txt { id: words; anchors.centerIn: parent; text: button.label; color: button.main ? "#14151A" : window.ink; font.weight: Font.Medium; wrapMode: Text.NoWrap }
    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: button.chosen() }
}
