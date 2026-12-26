// The player's signs, drawn on a grid of 24: "play", "pause", "next", "previous"
import QtQuick

Canvas {
    id: glyph
    property string kind: "play"
    property color ink
    implicitWidth: 16
    implicitHeight: 16
    onKindChanged: requestPaint()
    onInkChanged: requestPaint()
    onPaint: {
        const c = getContext("2d")
        c.reset()
        c.scale(width / 24, height / 24)
        c.fillStyle = ink
        function triangle(left, right) {
            c.beginPath()
            c.moveTo(left, 5)
            c.lineTo(right, 12)
            c.lineTo(left, 19)
            c.closePath()
            c.fill()
        }
        if (kind === "play") {
            triangle(7, 20)
        } else if (kind === "pause") {
            c.fillRect(6, 5, 4, 14)
            c.fillRect(14, 5, 4, 14)
        } else if (kind === "next") {
            triangle(5, 16)
            c.fillRect(16.5, 5, 3, 14)
        } else {
            triangle(19, 8)
            c.fillRect(4.5, 5, 3, 14)
        }
    }
}
