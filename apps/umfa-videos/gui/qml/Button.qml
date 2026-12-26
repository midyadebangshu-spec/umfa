import QtQuick

// A round button with a drawn icon. `strong` is the one yellow button; `marked`
// puts a yellow dot under a button whose thing is on.
Item {
    id: button
    property string shape       // the icon, as SVG elements; INK is its colour
    property string label
    property bool strong: false
    property bool marked: false
    signal clicked()

    width: 36
    height: 36
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: label
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Rectangle {
        anchors.fill: parent
        radius: height / 2
        // Without the water drop the button itself shows where the pointer is
        color: button.strong ? window.accent : button.activeFocus || (window.plain && pointer.containsMouse) ? window.tonal : "transparent"
    }
    Image {
        anchors.centerIn: parent
        width: 20
        height: 20
        sourceSize: Qt.size(40, 40)
        readonly property string ink: button.strong ? "#14151A" : "#F1F3F6"
        source: "data:image/svg+xml;utf8," + encodeURIComponent(
            '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="INK" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">'
                .concat(button.shape, '</svg>').split("INK").join(ink))
    }
    Rectangle {
        visible: button.marked
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 1 }
        width: 4
        height: 4
        radius: 2
        color: window.accent
    }
    MouseArea {
        id: pointer
        anchors.fill: parent
        hoverEnabled: window.plain
        cursorShape: Qt.PointingHandCursor
        onClicked: button.clicked()
    }
}
