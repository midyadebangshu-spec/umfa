// A pane of glass over `source` (the wallpaper). Plain QtQuick, so that the preview
// on any PC runs the same code as Plasma.
import QtQuick

Item {
    id: glass
    property Item source: null
    property rect area          // where the glass lies on the source
    // False where the effect cannot run; whoever holds the glass then tints it itself
    readonly property bool active: effect.visible
    property bool light: false   // light glass or dark: the theme's choice
    // Is the wallpaper under it light? Glass of the other tone has to cover more of it,
    // or the lettering on it would be lost.
    property bool bright: true
    readonly property int margin: 32
    property real corner: 0      // radius of the corners; 0 makes a capsule
    property real frost: 7       // how much the middle is softened
    property real thicken: 0     // more cover, where a pane holds much lettering
    property real shade: 1       // its shadow; 0 where the window ends at the glass and would cut it off
    // The pointer is on it: it brightens, and a glint lies where the pointer is
    property real wake: 0
    property real glow: 0
    property point glintAt

    ShaderEffectSource {
        id: behind
        visible: false
        width: effect.width
        height: effect.height
        sourceItem: glass.source
        // A wide pane with much lettering is softened more, from a half-size picture
        textureSize: glass.frost > 7 ? Qt.size(width / 2, height / 2) : Qt.size(0, 0)
        sourceRect: Qt.rect(glass.area.x - glass.margin, glass.area.y - glass.margin,
                            glass.area.width + 2 * glass.margin, glass.area.height + 2 * glass.margin)
    }
    ShaderEffect {
        id: effect
        anchors.fill: parent
        anchors.margins: -glass.margin
        visible: glass.source !== null && GraphicsInfo.api !== GraphicsInfo.Software && status !== ShaderEffect.Error
        property variant source: behind
        property real margin: glass.margin
        property real tone: glass.light ? 1 : 0
        property real cover: Math.min(0.92, (glass.light ? (glass.bright ? 0.34 : 0.74) : (glass.bright ? 0.58 : 0.42)) + glass.thicken)
        property size size: Qt.size(width, height)
        property real wake: glass.wake
        property real glow: glass.glow
        property real corner: glass.corner
        property real frost: glass.frost
        property real shade: glass.shade
        property point glint: Qt.point(glass.glintAt.x + glass.margin, glass.glintAt.y + glass.margin)
        property vector4d limit: glass.source
            ? Qt.vector4d(glass.margin - glass.area.x + 1, glass.margin - glass.area.y + 1,
                          glass.margin - glass.area.x + glass.source.width - 1, glass.margin - glass.area.y + glass.source.height - 1)
            : Qt.vector4d(0, 0, width, height)
        fragmentShader: Qt.resolvedUrl("../shaders/liquidglass.frag.qsb")
    }

    // Judge the wallpaper from a small picture of it. Looked at again now and then,
    // as the user may change the wallpaper or move the widget.
    // A hidden deck's window has no picture to give
    readonly property bool shown: Window.window !== null && Window.window.visible
    function measure() {
        if (!shown || !source || !probe.available || source.width <= 0 || source.height <= 0) return
        // The picture lives only as long as this callback, so it is read here
        source.grabToImage(result => {
            probe.loadImage(result.url)
            if (!probe.isImageLoaded(result.url)) return
            const c = probe.getContext("2d")
            const kx = 160 / glass.source.width, ky = 100 / glass.source.height
            c.clearRect(0, 0, probe.width, probe.height)
            c.drawImage(result.url, glass.area.x * kx, glass.area.y * ky,
                        glass.area.width * kx, glass.area.height * ky, 0, 0, probe.width, probe.height)
            const d = c.getImageData(0, 0, probe.width, probe.height).data
            probe.unloadImage(result.url)
            let sum = 0
            for (let i = 0; i < d.length; i += 4) sum += 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2]
            const light = sum / (d.length / 4) / 255
            // A little slack, so a middling wallpaper does not make it flicker
            glass.bright = light > (glass.bright ? 0.45 : 0.55)
        }, Qt.size(160, 100))
    }
    Timer { interval: 4000; repeat: true; running: glass.source !== null && glass.shown; onTriggered: glass.measure() }
    Timer { id: soon; interval: 300; onTriggered: glass.measure() }
    onSourceChanged: soon.restart()
    onShownChanged: soon.restart()
    onAreaChanged: soon.restart()
    Canvas {
        id: probe
        width: 16
        height: 4
        opacity: 0
    }
}
