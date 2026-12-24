// The preview's stand-in for GlassBackdrop.qml: a ready-blurred copy of the
// wallpaper, cut to the shape of the bar.
import QtQuick

Canvas {
    id: glass
    property url blurred
    property real windowWidth
    property real windowHeight

    Image { id: back; source: glass.blurred; visible: false; onStatusChanged: glass.requestPaint() }
    Timer { interval: 100; running: true; onTriggered: glass.requestPaint() }
    onPaint: {
        const c = getContext("2d"), w = width, h = height, r = h / 2
        c.reset()
        if (back.status !== Image.Ready) return
        c.beginPath()
        c.moveTo(r, 0); c.arcTo(w, 0, w, h, r); c.arcTo(w, h, 0, h, r)
        c.arcTo(0, h, 0, 0, r); c.arcTo(0, 0, w, 0, r); c.closePath()
        c.clip()
        const at = glass.mapToItem(null, 0, 0)
        const iw = back.implicitWidth, ih = back.implicitHeight
        const k = Math.max(windowWidth / iw, windowHeight / ih)
        c.drawImage(back, (windowWidth - iw * k) / 2 - at.x, (windowHeight - ih * k) / 2 - at.y, iw * k, ih * k)
    }
}
