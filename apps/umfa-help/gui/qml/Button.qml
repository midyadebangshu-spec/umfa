import QtQuick

// A capsule button. `main` is the one thing to press, in yellow
Rectangle {
    id: button
    property string label
    property bool main: false
    signal chosen()

    width: words.implicitWidth + 36
    height: 34
    radius: 17
    color: main ? window.accent : window.tonal
    opacity: !enabled ? 0.5 : press.pressed ? 0.8 : 1
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    activeFocusOnTab: true
    Keys.onReturnPressed: chosen()
    Keys.onSpacePressed: chosen()

    Txt { id: words; anchors.centerIn: parent; text: button.label; color: button.main ? "#14151A" : window.ink; font.weight: Font.DemiBold; wrapMode: Text.NoWrap }
    MouseArea { id: press; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: button.chosen() }
}
