import QtQuick
import QtQuick.Controls.impl

// A standing slider, as in Quick Settings: a tube that fills from the bottom. The
// whole tube is the handle, and it swells a little while held
Item {
    id: tube
    property int amount: 0
    property int lowest: 0
    property string name: ""
    property string icon: ""
    property bool dimmed: false
    signal moved(int amount)
    width: 52
    activeFocusOnTab: true
    Accessible.role: Accessible.Slider
    Accessible.name: name + " " + amount + "%"
    function take(to) {
        const whole = Math.round(Math.max(lowest, Math.min(100, to)))
        if (whole !== amount) moved(whole)
    }
    Keys.onUpPressed: take(amount + 5)
    Keys.onDownPressed: take(amount - 5)

    Rectangle {
        id: glass
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width + (drag.pressed ? 4 : 0)
        height: parent.height
        radius: width / 2
        color: window.night ? "#262B36" : "#E3E5EA"
        border.width: tube.activeFocus ? 2 : 1
        border.color: tube.activeFocus ? window.ink : window.edge
        Behavior on width { NumberAnimation { duration: 260 * window.motion; easing.type: Easing.OutBack } }

        // A window on a full tube, so the liquid keeps the round foot and has a level top
        Item {
            id: liquid
            anchors.bottom: parent.bottom
            width: parent.width
            height: Math.round(glass.height * tube.amount / 100)
            clip: true
            Behavior on height { enabled: !drag.pressed; NumberAnimation { duration: 260 * window.motion; easing.type: Easing.OutCubic } }
            Rectangle {
                anchors.bottom: parent.bottom
                width: glass.width
                height: glass.height
                radius: glass.radius
                opacity: tube.dimmed ? 0.4 : 1
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: window.night ? "#D5D9E0" : "#FFFFFF" }
                    GradientStop { position: 0.4; color: "#FFFFFF" }
                    GradientStop { position: 1; color: window.night ? "#C4C9D2" : "#F1F2F5" }
                }
            }
        }
        IconImage {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 14 }
            width: 18
            height: 18
            sourceSize: Qt.size(18, 18)
            source: "icons/" + tube.icon + ".svg"
            color: liquid.height > 26 && !tube.dimmed ? "#14151A" : window.ink
        }
    }
    MouseArea {
        id: drag
        anchors.fill: parent
        preventStealing: true
        cursorShape: Qt.PointingHandCursor
        property real scrolled: 0
        onPressed: mouse => tube.take(100 * (1 - mouse.y / height))
        onPositionChanged: mouse => tube.take(100 * (1 - mouse.y / height))
        onWheel: wheel => {
            scrolled += wheel.angleDelta.y
            const notches = Math.trunc(scrolled / 120)
            scrolled -= notches * 120
            if (notches) tube.take(tube.amount + notches * 5)
        }
    }
}
