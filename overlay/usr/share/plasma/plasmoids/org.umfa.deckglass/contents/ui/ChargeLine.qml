// Plugging in the charger: a line of light runs along the deck as far as the battery
// is full, rests, and fades. Plain QtQuick, so that the preview runs the same code.
import QtQuick

Item {
    id: line
    property bool still: false
    property color accent: "#FFCC00"
    property var plugged: null     // not known until the first look
    property real level: 0         // 0 to 1
    property real reach: 0         // how far the light has run
    readonly property real inset: height / 2

    // What the battery says, as "Charging 62" or "Not charging 80"
    function read(text) {
        const words = text.trim().split(/\s+/)
        if (words.length < 2) return
        const percent = Number(words.pop())
        const now = words.join(" ") !== "Discharging"
        level = Math.max(0, Math.min(100, percent)) / 100
        if (plugged === false && now) show.restart()
        plugged = now
    }

    Item {
        id: light
        opacity: 0
        visible: opacity > 0
        x: line.inset
        width: (line.width - 2 * line.inset) * line.reach
        height: line.height
        // Along the top edge: the dots of open apps are along the bottom
        Rectangle {      // the glow under the line
            width: parent.width
            y: 5
            height: 14
            gradient: Gradient {
                GradientStop { position: 0; color: Qt.rgba(line.accent.r, line.accent.g, line.accent.b, 0.34) }
                GradientStop { position: 1; color: Qt.rgba(line.accent.r, line.accent.g, line.accent.b, 0) }
            }
        }
        Rectangle { y: 2; width: parent.width; height: 3; radius: 1.5; color: line.accent }
        Rectangle {      // its bright end
            x: parent.width - width / 2
            y: 0
            width: 7; height: 7; radius: 3.5
            color: "#fff3c2"
        }
    }

    SequentialAnimation {
        id: show
        PropertyAction { target: line; property: "reach"; value: line.still ? line.level : 0 }
        PropertyAction { target: light; property: "opacity"; value: 1 }
        NumberAnimation { target: line; property: "reach"; to: line.level; duration: line.still ? 0 : 900; easing.type: Easing.OutCubic }
        PauseAnimation { duration: 1300 }
        NumberAnimation { target: light; property: "opacity"; to: 0; duration: line.still ? 0 : 450 }
    }
}
