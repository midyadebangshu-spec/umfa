import QtQuick

// One screen. It fades and rises into place
Item {
    id: screen
    property bool current: false
    anchors.fill: parent
    opacity: 0
    visible: opacity > 0
    enabled: current
    transform: Translate {
        y: current ? 0 : 10
        Behavior on y { NumberAnimation { duration: 220 * window.motion; easing.type: Easing.OutCubic } }
    }
    states: State { name: "on"; when: screen.current; PropertyChanges { target: screen; opacity: 1 } }
    transitions: Transition { to: "on"; NumberAnimation { property: "opacity"; duration: 200 * window.motion } }
}
