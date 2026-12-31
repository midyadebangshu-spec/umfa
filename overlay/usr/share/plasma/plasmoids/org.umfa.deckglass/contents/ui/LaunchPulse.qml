// An app that is starting: its icon breathes until the window is there.
// Scaled by a transform of its own, so that the water drop's swelling still works.
// Plain QtQuick, so that the preview runs the same code as Plasma.
import QtQuick

Item {
    id: pulse
    property Item target
    property bool running: false
    property bool still: false       // animations are switched off
    property real size: 1
    readonly property bool breathing: running && !still
    visible: false

    Scale {
        id: shape
        origin.x: pulse.target ? pulse.target.width / 2 : 0
        origin.y: pulse.target ? pulse.target.height / 2 : 0
        xScale: pulse.size
        yScale: pulse.size
    }
    function hold() { if (target) target.transform = [shape] }
    onTargetChanged: hold()
    onBreathingChanged: move()
    Component.onCompleted: { hold(); move() }
    function move() {
        if (breathing) { settle.stop(); breathe.start() }
        else { breathe.stop(); if (size !== 1) settle.start() }
    }

    SequentialAnimation {
        id: breathe
        loops: Animation.Infinite
        NumberAnimation { target: pulse; property: "size"; to: 0.78; duration: 430; easing.type: Easing.InOutSine }
        NumberAnimation { target: pulse; property: "size"; to: 1.08; duration: 430; easing.type: Easing.InOutSine }
    }
    NumberAnimation { id: settle; target: pulse; property: "size"; to: 1; duration: 220; easing.type: Easing.OutBack }
}
