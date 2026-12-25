import QtQuick

// Frosted glass for the sidebar: the wallpaper, softened beyond recognition, under a
// tint. A window cannot see what is behind it, so this is its own copy.
Item {
    id: frost
    property string picture: ""
    property color tint
    property real strength: 0.2   // how much of the wallpaper's colour is left

    Image {
        id: shot
        visible: false
        source: frost.picture === "" ? "" : "file://" + frost.picture
        sourceSize.width: 480
        asynchronous: true
        onStatusChanged: small.requestPaint()
    }
    // Drawn very small and blurred, then stretched over the whole side
    Canvas {
        id: small
        width: 36
        height: 100
        smooth: true
        transform: Scale { xScale: frost.width / small.width; yScale: frost.height / small.height }
        onAvailableChanged: requestPaint()
        onImageLoaded: requestPaint()
        readonly property real strength: frost.strength
        onStrengthChanged: requestPaint()
        onPaint: {
            const c = getContext("2d"), w = width, h = height
            c.reset()
            if (shot.status !== Image.Ready) return
            // The canvas reads the file for itself, and paints again once it has
            const file = shot.source.toString()
            if (!isImageLoaded(file)) { loadImage(file); return }
            const k = Math.max(w / shot.implicitWidth, h / shot.implicitHeight) * 1.6
            c.drawImage(file, (w - shot.implicitWidth * k) / 2, (h - shot.implicitHeight * k) / 2, shot.implicitWidth * k, shot.implicitHeight * k)
            const image = c.getImageData(0, 0, w, h), d = image.data
            const reach = 3
            const pass = (step, length, lines, start) => {
                for (let line = 0; line < lines; line++) {
                    const from = start(line), was = []
                    for (let i = 0; i < length; i++) was.push([d[from + i * step], d[from + i * step + 1], d[from + i * step + 2]])
                    for (let i = 0; i < length; i++) {
                        const sum = [0, 0, 0]
                        for (let n = -reach; n <= reach; n++) {
                            const at = was[Math.max(0, Math.min(length - 1, i + n))]
                            sum[0] += at[0]; sum[1] += at[1]; sum[2] += at[2]
                        }
                        for (let v = 0; v < 3; v++) d[from + i * step + v] = sum[v] / (2 * reach + 1)
                    }
                }
            }
            for (let again = 0; again < 2; again++) {
                pass(4, w, h, line => line * w * 4)
                pass(w * 4, h, w, line => line * 4)
            }
            for (let i = 0; i < d.length; i += 4) {
                const grey = 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2]
                for (let v = 0; v < 3; v++) d[i + v] = grey + (d[i + v] - grey) * frost.strength
            }
            // Written back pixel by pixel: putImageData changes nothing in this Qt
            for (let y = 0; y < h; y++)
                for (let x = 0; x < w; x++) {
                    const i = 4 * (y * w + x)
                    c.fillStyle = Qt.rgba(d[i] / 255, d[i + 1] / 255, d[i + 2] / 255, 1)
                    c.fillRect(x, y, 1, 1)
                }
        }
    }
    Rectangle { anchors.fill: parent; color: frost.tint }
    Rectangle { anchors { top: parent.top; bottom: parent.bottom; right: parent.right } width: 1; color: window.edge }
}
