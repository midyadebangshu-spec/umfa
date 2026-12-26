import QtQuick

// A small picture with round corners. A Canvas, so that it needs no shader
Canvas {
    id: picture
    property url source
    property real corner: 8
    onSourceChanged: loadImage(source)
    Component.onCompleted: loadImage(source)
    onImageLoaded: requestPaint()
    onWidthChanged: requestPaint()
    Image { id: size; source: picture.source; visible: false; onStatusChanged: picture.requestPaint() }
    onPaint: {
        const c = getContext("2d"), w = width, h = height, r = corner
        c.reset()
        if (!isImageLoaded(source) || size.implicitWidth === 0) return
        c.beginPath()
        c.moveTo(r, 0); c.arcTo(w, 0, w, h, r); c.arcTo(w, h, 0, h, r)
        c.arcTo(0, h, 0, 0, r); c.arcTo(0, 0, w, 0, r); c.closePath()
        c.clip()
        const iw = size.implicitWidth, ih = size.implicitHeight, k = Math.max(w / iw, h / ih)
        c.drawImage(source, (w - iw * k) / 2, (h - ih * k) / 2, iw * k, ih * k)
    }
}
