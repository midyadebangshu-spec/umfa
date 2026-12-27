import QtQuick

// A box to tick. Drawn only: the row it sits in is what is pressed
Rectangle {
    id: box
    property bool on: false
    width: 18
    height: 18
    radius: 5
    color: on ? window.accent : "transparent"
    border.width: on ? 0 : 2
    border.color: window.muted
    // The two strokes of a tick
    Rectangle { x: 3.5; y: 9; width: 6.5; height: 2; radius: 1; rotation: 45; color: "#14151A"; visible: box.on }
    Rectangle { x: 6.5; y: 8; width: 10; height: 2; radius: 1; rotation: -48; color: "#14151A"; visible: box.on }
}
