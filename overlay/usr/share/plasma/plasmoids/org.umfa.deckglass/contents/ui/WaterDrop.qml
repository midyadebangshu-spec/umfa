// The panel's water drops. One is given the app in use as its home and stays on it. The
// other watches the window and runs to whatever icon the pointer is on, and magnifies
// that icon where it stands, centred in the drop. The drop swells up where the pointer comes in,
// stretches thin as it runs, wobbles as it settles, flattens under a click and sinks
// away when the pointer leaves. Drawn under the icons. Plain QtQuick; the host says
// which items are icons, so the preview runs the same code as Plasma.
import QtQuick

Item {
    id: hover
    property Item watch: null       // the whole window: where the pointer is followed
    property var findIcons: null    // returns the icon items there are now
    property bool light: false
    property Item behind: null      // the deck's glass, which the drop magnifies
    property int duration: 240      // 0 when the computer has animations turned off
    property real magnify: 1.25     // how much larger the icon under the drop looks

    property Item home: null        // for the fixed drop: the icon of the app in use
    property Item taken: null       // the icon the other drop is on; the fixed one makes way
    property Item pointed: null     // the icon under the pointer
    // The fixed drop stops this far above the panel's bottom, for the app's dots
    readonly property real restGap: 9
    property Item current: null
    // Where the drop should be: its two sides, the height of it, and the icon's middle
    property real targetLeft: 0
    property real targetRight: 0
    property real tall: 0
    property real targetY: 0
    property bool rightwards: true

    // Each side runs there on its own, the one in front faster, so the drop stretches
    // like water as it travels. It appears in place when the pointer comes from outside.
    property real leftSide: targetLeft
    property real rightSide: targetRight
    readonly property bool sliding: drop.opacity > 0.05 && duration > 0
    Behavior on leftSide {
        enabled: hover.sliding
        NumberAnimation { duration: hover.duration * (hover.rightwards ? 1.3 : 0.8); easing.type: Easing.OutBack; easing.overshoot: 1.1 }
    }
    Behavior on rightSide {
        enabled: hover.sliding
        NumberAnimation { duration: hover.duration * (hover.rightwards ? 0.8 : 1.3); easing.type: Easing.OutBack; easing.overshoot: 1.1 }
    }
    // How near an end of the deck the drop must come to run into it
    readonly property real endReach: 14
    // The drop stays this far inside the deck's edge, however it swings or bounces
    readonly property real inset: 2

    // The middle of an icon
    function centre(icon) {
        return icon.parent.mapToItem(hover, icon.x + icon.width / 2, icon.y + icon.height / 2)
    }
    function over(point) {
        let best = null, nearest = 1e9
        for (const icon of findIcons ? findIcons() : []) {
            const c = centre(icon)
            const dx = Math.abs(point.x - c.x), dy = Math.abs(point.y - c.y)
            if (dx <= icon.width / 2 + 3 && dy <= icon.height / 2 + 8 && dx < nearest) { best = icon; nearest = dx }
        }
        pointed = best
        show()
    }
    // The icon under the pointer, or for the fixed drop the app in use
    function show() {
        if (pointed) pick(pointed, true)
        else pick(home && home.visible && home !== taken ? home : null, false)
    }
    onHomeChanged: show()
    onTakenChanged: show()
    // Apps come and go and the icons move: the fixed drop goes after its own
    Timer {
        interval: 250
        repeat: true
        running: hover.home !== null
        onTriggered: hover.show()
    }
    function pick(icon, under) {
        if (icon) {
            const c = centre(icon)
            // On the large icons the drop is as tall as the deck and curves as its ends
            // do; on the small ones it only surrounds the icon
            const large = icon.width >= 32
            let across = large ? Math.min(width, height) - 2 * inset : Math.max(icon.width, icon.height) + 10
            if (!under) across = Math.min(across, icon.width + 2, height - restGap - inset)
            let left = c.x - across / 2, right = c.x + across / 2
            // At an end of the deck it reaches the end, and as far the other way, so
            // that the icon stays in its middle
            if (under && large && left < endReach) { left = inset; right = 2 * c.x - inset }
            else if (under && large && right > width - endReach) { right = width - inset; left = 2 * c.x - right }
            rightwards = left + right >= leftSide + rightSide
            tall = across
            targetY = under ? c.y : Math.min(c.y, height - restGap - across / 2)
            targetLeft = left
            targetRight = right
        }
        if (icon !== current) {
            if (current) growthOf(current).up = false
            current = icon
        }
        // Only the pointer magnifies; the fixed drop leaves the icon its size
        if (icon) growthOf(icon).up = under
    }

    // One per icon that has been pointed at, so each settles back at its own pace
    property var growths: []
    function growthOf(icon) {
        let found = growths.find(l => l.icon === icon)
        if (!found) {
            growths = growths.filter(l => l.icon !== null)
            found = growth.createObject(hover, { icon: icon })
            growths.push(found)
        }
        return found
    }
    Component {
        id: growth
        QtObject {
            id: one
            property Item icon: null
            property bool up: false
            property real t: up && hover.duration > 0 ? 1 : 0
            Behavior on t { NumberAnimation { duration: hover.duration; easing.type: Easing.OutBack } }
            // Grows about its own middle and goes nowhere
            onTChanged: if (icon) icon.scale = 1 + (hover.magnify - 1) * t
        }
    }

    // How far it has swelled up, from nothing to whole
    property real swell: current ? 1 : 0
    Behavior on swell {
        enabled: hover.duration > 0
        NumberAnimation { duration: hover.duration * (hover.current ? 1.2 : 0.8); easing.type: hover.current ? Easing.OutBack : Easing.InCubic; easing.overshoot: 1.1 }
    }
    // One wobble as it arrives: wider and flatter, then the other way, then still
    property real wobble: 0
    onCurrentChanged: if (current && duration > 0) wobbling.restart()
    SequentialAnimation {
        id: wobbling
        PauseAnimation { duration: hover.duration * 0.75 }
        NumberAnimation { target: hover; property: "wobble"; to: 1; duration: hover.duration * 0.4; easing.type: Easing.OutSine }
        NumberAnimation { target: hover; property: "wobble"; to: -0.6; duration: hover.duration * 0.45; easing.type: Easing.InOutSine }
        NumberAnimation { target: hover; property: "wobble"; to: 0.25; duration: hover.duration * 0.4; easing.type: Easing.InOutSine }
        NumberAnimation { target: hover; property: "wobble"; to: 0; duration: hover.duration * 0.35; easing.type: Easing.InOutSine }
    }
    // Flattens while the button is down, springs back when it is let go
    property bool pressed: false
    property real squash: pressed && duration > 0 ? 1 : 0
    Behavior on squash {
        enabled: hover.duration > 0
        NumberAnimation { duration: hover.duration * (hover.pressed ? 0.35 : 1.1); easing.type: hover.pressed ? Easing.OutQuad : Easing.OutBack; easing.overshoot: 2 }
    }
    property real tallNow: tall
    Behavior on tallNow { enabled: hover.sliding; NumberAnimation { duration: hover.duration } }

    // Water keeps its volume: what it gains in length while running it loses in height
    readonly property real stretch: duration > 0 && targetRight > targetLeft
        ? Math.max(0, Math.min(1, (rightSide - leftSide) / (targetRight - targetLeft) - 1)) : 0
    readonly property real grown: 0.35 + 0.65 * swell
    readonly property real longness: (rightSide - leftSide) * grown * (1 + 0.055 * wobble + 0.10 * squash)

    readonly property rect shape: Qt.rect(drop.x, drop.y, drop.width, drop.height)

    // The drop's shape, never past the deck
    Item {
        id: drop
        readonly property real middle: (hover.leftSide + hover.rightSide) / 2
        x: Math.max(hover.inset, middle - hover.longness / 2)
        width: Math.max(0, Math.min(hover.width - hover.inset, middle + hover.longness / 2) - x)
        height: Math.min(hover.height - 2 * hover.inset,
                         hover.tallNow * hover.grown * (1 - 0.25 * hover.stretch) * (1 - 0.055 * hover.wobble) * (1 - 0.16 * hover.squash))
        y: Math.max(hover.inset, Math.min(hover.height - hover.inset - height,
                                          hover.targetY - height / 2 + (1 - Math.min(1, hover.swell)) * 4))
        opacity: Math.max(0, Math.min(1, hover.swell * 1.6))
    }

    // Water over the glass; a flat patch of light where the effect cannot run
    readonly property bool wet: behind !== null && behind.active === true && GraphicsInfo.api !== GraphicsInfo.Software
                                && water.status !== ShaderEffect.Error
    readonly property int margin: 10
    Rectangle {
        visible: !hover.wet
        x: drop.x; y: drop.y; width: drop.width; height: drop.height
        radius: height / 2
        color: hover.light ? Qt.rgba(1, 1, 1, 0.7) : Qt.rgba(1, 1, 1, 0.17)
        opacity: drop.opacity
    }
    ShaderEffectSource {
        id: under
        visible: false
        sourceItem: hover.wet ? hover.behind : null
        sourceRect: Qt.rect(water.x, water.y, water.width, water.height)
        width: water.width
        height: water.height
    }
    ShaderEffect {
        id: water
        x: drop.x - hover.margin
        y: drop.y - hover.margin
        width: drop.width + 2 * hover.margin
        height: drop.height + 2 * hover.margin
        visible: hover.wet && drop.opacity > 0.01
        opacity: drop.opacity
        property variant source: under
        property real margin: hover.margin
        property real tone: hover.light ? 1 : 0
        property size size: Qt.size(width, height)
        fragmentShader: Qt.resolvedUrl("../shaders/waterdrop.frag.qsb")
    }

    // Lies over the whole window. Its handlers only look on: the icons below still get
    // the pointer and the click, and Plasma's tooltips still show. It has to be on top,
    // as Plasma's icons keep the pointer from anything underneath them.
    Item {
        parent: hover.watch
        anchors.fill: parent
        z: 1000
        visible: hover.watch !== null
        PointHandler {
            acceptedButtons: Qt.LeftButton
            onActiveChanged: hover.pressed = active && hover.pointed !== null
        }
        HoverHandler {
            id: pointer
            blocking: false
            onPointChanged: if (hovered) hover.over(parent.mapToItem(hover, point.position.x, point.position.y))
            onHoveredChanged: if (!hovered) { hover.pointed = null; hover.show() }
        }
    }
}
