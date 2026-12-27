import QtQuick

// A standing slider: a glass tube that fills from the bottom. No knob; the whole
// tube is the handle, and it swells a little while held
Item {
    id: level
    property string icon: ""
    property string label: ""
    property int value: 0
    property bool dimmed: false
    // The icon at the foot is a button, such as mute
    property bool switchable: false
    signal moved(int value)
    signal toggled()
    // Offers help on a right click or the menu key, where this is something Help looks at
    property bool offers: false
    signal menu(var item, real x, real y)

    // While the hand is on it, what it shows is what the hand says
    property int held: -1
    readonly property int shown: held >= 0 ? held : value
    property real scrolled: 0      // wheel travel not yet worth a step

    // A step from what is shown, not from the system's figure, which lags behind
    function nudge(by) {
        const to = Math.max(0, Math.min(100, shown + by))
        if (to === shown) return
        held = to
        moved(to)
        keep.restart()
    }

    width: 50
    activeFocusOnTab: true
    Accessible.role: Accessible.Slider
    Accessible.name: label + " " + shown + "%"
    // One step for each notch of a wheel; a touchpad's many small moves add up to one
    function scroll(delta) {
        scrolled += delta
        const notches = Math.trunc(scrolled / 120)
        scrolled -= notches * 120
        nudge(notches * 5)
    }
    Keys.onUpPressed: nudge(5)
    Keys.onDownPressed: nudge(-5)
    Keys.onReturnPressed: if (switchable) toggled()
    Keys.onMenuPressed: if (offers) menu(level, width / 2, height / 2)

    Glass {
        id: tube
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width + (drag.pressed ? 4 : 0)
        height: parent.height
        radius: width / 2
        // Darker in the light theme, or the white liquid is lost in it
        color: view.dark ? view.soft : "#1714151A"
        border.width: level.activeFocus ? 2 : 1
        border.color: level.activeFocus ? view.ink : view.rim
        Behavior on width { NumberAnimation { duration: 180 * view.motion; easing.type: Easing.OutBack } }

        // A window on a full tube, so the liquid keeps the tube's round foot and has a level top
        Item {
            id: liquid
            anchors.bottom: parent.bottom
            width: parent.width
            height: Math.round(tube.height * level.shown / 100)
            clip: true
            Behavior on height { enabled: !drag.pressed; NumberAnimation { duration: 240 * view.motion; easing.type: Easing.OutCubic } }
            Rectangle {
                anchors.bottom: parent.bottom
                width: tube.width
                height: tube.height
                radius: tube.radius
                opacity: level.dimmed ? 0.4 : 1
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: view.fillEdge }
                    GradientStop { position: 0.4; color: "#FFFFFF" }
                    GradientStop { position: 1; color: view.fillEdge }
                }
            }
        }
        Text {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 12 }
            text: level.shown + "%"
            color: liquid.height > tube.height - 22 && !level.dimmed ? "#14151A" : view.muted
            font.family: "Inter"
            font.pixelSize: 12
            font.weight: Font.DemiBold
        }
        Glyph {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 15 }
            mark: level.icon
            size: 20
            color: liquid.height > 26 && !level.dimmed ? "#14151A" : view.ink
        }
    }
    MouseArea {
        id: drag
        anchors.fill: parent
        preventStealing: true
        cursorShape: Qt.PointingHandCursor
        function take(y) {
            level.held = Math.round(Math.max(0, Math.min(1, 1 - y / height)) * 100)
        }
        onPressed: mouse => { send.sent = -1; take(mouse.y); send.start() }
        onPositionChanged: mouse => take(mouse.y)
        onReleased: { send.stop(); if (level.held !== send.sent) level.moved(level.held); keep.restart() }
        onWheel: wheel => level.scroll(wheel.angleDelta.y)
    }
    // Over the slider: a click on the icon is mute, not "turn it right down"
    MouseArea {
        visible: level.switchable
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 44
        cursorShape: Qt.PointingHandCursor
        Accessible.role: Accessible.Button
        Accessible.name: "Mute"
        onClicked: level.toggled()
    }
    // Over both, and only for the right button: the slider never moves for it
    MouseArea {
        anchors.fill: parent
        enabled: level.offers
        acceptedButtons: Qt.RightButton
        onClicked: mouse => level.menu(this, mouse.x, mouse.y)
    }
    // Not every step of a drag is worth a command
    Timer {
        id: send
        interval: 120
        repeat: true
        property int sent: -1
        onTriggered: if (level.held !== sent) { sent = level.held; level.moved(level.held) }
    }
    // Held a moment longer, until the system's own figure has caught up: an older
    // reading shown too soon makes the slider jump back
    Timer { id: keep; interval: 1500; onTriggered: if (!drag.pressed) level.held = -1 }
}
