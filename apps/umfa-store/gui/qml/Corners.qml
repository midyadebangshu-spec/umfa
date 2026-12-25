import QtQuick

// Rounds a square thing by painting its corners in the colour around it, which
// Qt 6.4 can do without shaders
Item {
    id: corners
    property int radius: 16
    property color colour: window.paper
    anchors.fill: parent
    Repeater {
        model: 4
        Canvas {
            required property int index
            readonly property color ink: corners.colour
            width: corners.radius
            height: corners.radius
            x: index === 1 || index === 2 ? corners.width - width : 0
            y: index >= 2 ? corners.height - height : 0
            rotation: index * 90
            onInkChanged: requestPaint()
            onPaint: {
                const c = getContext("2d"), r = width
                c.reset()
                c.fillStyle = ink
                c.beginPath()
                c.moveTo(0, 0)
                c.lineTo(r, 0)
                c.arc(r, r, r, -Math.PI / 2, Math.PI, true)
                c.closePath()
                c.fill()
            }
        }
    }
}
