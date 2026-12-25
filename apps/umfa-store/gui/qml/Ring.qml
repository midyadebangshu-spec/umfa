import QtQuick

// How far a job is, as a circle
Canvas {
    id: ring
    property real value: 0
    readonly property color track: window.line
    implicitWidth: 34
    implicitHeight: 34
    onValueChanged: requestPaint()
    onTrackChanged: requestPaint()
    onPaint: {
        const c = getContext("2d"), r = width / 2 - 2
        c.reset()
        c.lineWidth = 3.5
        c.lineCap = "round"
        c.strokeStyle = track
        c.beginPath(); c.arc(width / 2, height / 2, r, 0, 2 * Math.PI); c.stroke()
        c.strokeStyle = "#FFCC00"
        c.beginPath(); c.arc(width / 2, height / 2, r, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * Math.max(0.03, value)); c.stroke()
    }
}
