import QtQuick
import QtQuick.Templates as T

// A switch whose knob stretches while held and springs across
T.Switch {
    id: control
    property bool on: false
    signal flipped(bool on)
    checked: on
    onToggled: flipped(checked)
    implicitWidth: 38
    implicitHeight: 22
    Keys.onReturnPressed: { toggle(); flipped(checked) }
    indicator: Rectangle {
        width: 38
        height: 22
        radius: 11
        color: control.checked ? window.accent : window.night ? "#3A404C" : "#C9CDD4"
        border.width: control.visualFocus ? 2 : 0
        border.color: window.ink
        Behavior on color { ColorAnimation { duration: 180 * window.motion } }
        Rectangle {
            x: control.checked ? parent.width - width - 3 : 3
            y: 3
            width: control.down ? 20 : 16
            height: 16
            radius: 8
            color: "#FFFFFF"
            Behavior on x { NumberAnimation { duration: 320 * window.motion; easing.type: Easing.OutBack; easing.overshoot: 2.2 } }
            Behavior on width { NumberAnimation { duration: 140 * window.motion; easing.type: Easing.OutCubic } }
        }
    }
}
