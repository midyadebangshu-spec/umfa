// A copy or a download on an app's icon has finished: a yellow tick pops up, then leaves.
// Plain QtQuick, so that the preview runs the same code as Plasma.
import QtQuick

Item {
    id: done
    property bool still: false
    property color accent: "#FFCC00"
    property int last: -1       // percent at the last look; -1 when no progress showed
    property real drawn: 0      // how much of the tick is drawn, 0 to 1
    width: 18
    height: 18
    opacity: 0
    visible: opacity > 0

    // Reaching the end, or going away just short of it. Going away earlier is a
    // cancelled or failed job, which gets no tick
    function watch(percent) {
        if ((percent >= 100 && last < 100) || (percent < 0 && last >= 98 && last < 100)) show.restart()
        last = percent
    }

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: done.accent
        border.width: 0.5
        border.color: "#40000000"
    }
    Canvas {
        id: tick
        anchors.fill: parent
        onPaint: {
            const c = getContext("2d")
            c.reset()
            if (done.drawn <= 0) return
            c.strokeStyle = "#17181c"
            c.lineWidth = 2.2
            c.lineCap = "round"
            c.lineJoin = "round"
            c.beginPath()
            c.moveTo(4.8, 9.4)
            const first = Math.min(1, done.drawn / 0.4)
            c.lineTo(4.8 + 3 * first, 9.4 + 3 * first)
            if (done.drawn > 0.4) {
                const second = (done.drawn - 0.4) / 0.6
                c.lineTo(7.8 + 5.6 * second, 12.4 - 6 * second)
            }
            c.stroke()
        }
    }
    onDrawnChanged: tick.requestPaint()

    SequentialAnimation {
        id: show
        PropertyAction { target: done; property: "drawn"; value: done.still ? 1 : 0 }
        PropertyAction { target: done; property: "opacity"; value: 1 }
        NumberAnimation { target: done; property: "scale"; from: done.still ? 1 : 0.2; to: 1; duration: done.still ? 0 : 260; easing.type: Easing.OutBack; easing.overshoot: 2.2 }
        NumberAnimation { target: done; property: "drawn"; to: 1; duration: done.still ? 0 : 200; easing.type: Easing.OutCubic }
        PauseAnimation { duration: 1500 }
        NumberAnimation { target: done; property: "opacity"; to: 0; duration: done.still ? 0 : 260 }
    }
}
