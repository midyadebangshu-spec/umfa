// A small picture of the sky: `kind` as weather.js names it, by day or night.
// Drawn here, on a grid of 40 by 40.
import QtQuick

Canvas {
    id: icon
    property string kind: "clear"
    property bool day: true
    property bool dark: true

    readonly property color sun: dark ? "#FF9F45" : "#F07F1A"
    readonly property color moon: dark ? "#D5DDF0" : "#6C789A"
    readonly property color cloud: dark ? "#C3CAD6" : "#98A2B3"
    readonly property color rain: dark ? "#4DA3FF" : "#1F76D9"
    readonly property color snow: dark ? "#EAF3FF" : "#5B9BD5"

    onKindChanged: requestPaint()
    onDayChanged: requestPaint()
    onDarkChanged: requestPaint()

    onPaint: {
        const c = getContext("2d")
        c.reset()
        c.scale(width / 40, height / 40)
        c.lineCap = "round"

        function disc(x, y, r, colour) {
            c.fillStyle = colour
            c.beginPath()
            c.arc(x, y, r, 0, Math.PI * 2)
            c.fill()
        }
        function stroke(x1, y1, x2, y2, colour, wide) {
            c.strokeStyle = colour
            c.lineWidth = wide
            c.beginPath()
            c.moveTo(x1, y1)
            c.lineTo(x2, y2)
            c.stroke()
        }
        // The sun, or the moon at night, with its middle at (x, y)
        function orb(x, y, r) {
            if (!day) {
                disc(x, y, r * 1.15, moon)
                c.globalCompositeOperation = "destination-out"
                disc(x + r * 0.6, y - r * 0.5, r, "#000000")
                c.globalCompositeOperation = "source-over"
                return
            }
            disc(x, y, r, sun)
            for (let i = 0; i < 8; i++) {
                const a = i * Math.PI / 4
                stroke(x + Math.cos(a) * r * 1.45, y + Math.sin(a) * r * 1.45,
                       x + Math.cos(a) * r * 1.9, y + Math.sin(a) * r * 1.9, sun, r * 0.28)
            }
        }
        // A cloud whose flat underside is at `base`
        function puff(base) {
            disc(12, base - 6, 6.5, cloud)
            disc(21, base - 11, 9, cloud)
            disc(29, base - 7, 7, cloud)
            c.fillStyle = cloud
            c.fillRect(12, base - 8, 17, 8.5)
        }

        if (kind === "clear") {
            orb(20, 20, 9)
        } else if (kind === "partly") {
            orb(26, 14, 7)
            puff(33)
        } else if (kind === "fog") {
            puff(24)
            stroke(7, 29, 33, 29, cloud, 2.5)
            stroke(11, 35, 29, 35, cloud, 2.5)
        } else {
            puff(kind === "cloud" ? 30 : 26)
            if (kind === "drizzle") {
                for (const x of [14, 21, 28]) stroke(x, 31, x - 1, 33, rain, 2.5)
            } else if (kind === "rain") {
                for (const x of [14, 22, 30]) stroke(x, 30, x - 3, 37, rain, 2.5)
            } else if (kind === "snow") {
                for (const p of [[13, 31], [21, 35], [29, 31]]) disc(p[0], p[1], 2, snow)
            } else if (kind === "storm") {
                c.fillStyle = sun
                c.beginPath()
                c.moveTo(21, 23)
                c.lineTo(15, 32)
                c.lineTo(20, 32)
                c.lineTo(17, 40)
                c.lineTo(27, 29)
                c.lineTo(22, 29)
                c.lineTo(26, 23)
                c.closePath()
                c.fill()
            }
        }
    }
}
