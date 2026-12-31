import QtQuick

// A stand-in for the bottom panel, used only by preview-home.sh. Its layout follows
// org.kde.plasma.desktop-layout.js; icons Umfa does not ship come from this PC.
Rectangle {
    id: panel
    property url umfaIcons
    property var appIcons: []   // Firefox and ONLYOFFICE, as found on this PC
    property Component button: null
    // The real glass, when the preview can run it; its lettering follows the wallpaper
    property Component pane: null
    readonly property Item glazingItem: glazing.item
    property Component waterDrop: null      // the hover animation, also the widget's own code
    // Open apps, to show their dots: [{ at: icon number, windows: 2, active: true }]
    property var openApps: []
    property Component dots: null           // AppDots, also the widget's own code
    function iconItems() {
        const found = []
        for (let i = 0; i < row.children.length; i++)
            if (row.children[i].source !== undefined && row.children[i].width >= 16) found.push(row.children[i])
        return found
    }
    property url umfaIconsLight
    readonly property bool liquid: glazing.item !== null && glazing.item.active
    property bool dark: true
    property bool trashFull: false
    property bool notified: false   // there is something to read: the tray's bell
    readonly property real bellLeft: row.x + bellIcon.x
    readonly property bool darkInk: !dark
    Binding { when: panel.liquid; target: glazing.item; property: "light"; value: !panel.dark }
    readonly property url icons: dark ? umfaIcons : umfaIconsLight
    readonly property color ink: darkInk ? "#4A505C" : "#F1F3F6"
    width: row.width + 28
    height: 56
    color: "transparent"

    // Glass, with the values of scripts/build-panel.py. Plasma and KWin do the real
    // blur; here a ready-blurred copy of the wallpaper is drawn behind.
    property url backdrop
    property real windowWidth
    property real windowHeight
    Image { id: back; source: panel.backdrop; visible: false; onStatusChanged: glass.requestPaint() }
    Canvas {
        id: glass
        anchors.fill: parent
        visible: !panel.liquid
        onPaint: {
            const c = getContext("2d"), r = 26
            let w = width, h = height
            function round() {
                c.beginPath()
                c.moveTo(r, 0); c.arcTo(w, 0, w, h, r); c.arcTo(w, h, 0, h, r)
                c.arcTo(0, h, 0, 0, r); c.arcTo(0, 0, w, 0, r); c.closePath()
            }
            c.reset()
            c.save(); round(); c.clip()
            if (back.status === Image.Ready) {
                const iw = back.implicitWidth, ih = back.implicitHeight
                const k = Math.max(panel.windowWidth / iw, panel.windowHeight / ih)
                c.drawImage(back, (panel.windowWidth - iw * k) / 2 - panel.x,
                            (panel.windowHeight - ih * k) / 2 - panel.y, iw * k, ih * k)
            }
            c.fillStyle = panel.dark ? Qt.rgba(14 / 255, 16 / 255, 20 / 255, 0.60) : Qt.rgba(1, 1, 1, 0.62); c.fillRect(0, 0, w, h)
            c.fillStyle = Qt.rgba(1, 1, 1, 0.05); c.fillRect(0, 0, w, h)
            c.restore()
            // The rim, side by side and corner by corner, as the Plasma style draws it
            const white = a => "rgba(255,255,255," + a + ")"
            const top = 0.34, side = 0.16, bottom = 0.24
            function rim(inset, width_, strength) {
                const a = inset, x = w - inset, y = h - inset, k = r - inset
                c.lineWidth = width_
                function straight(x1, y1, x2, y2, v) {
                    c.strokeStyle = white(v * strength)
                    c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke()
                }
                function corner(cx, cy, from, x1, y1, x2, y2, stops) {
                    const g = c.createLinearGradient(x1, y1, x2, y2)
                    for (let i = 0; i < 3; i++) g.addColorStop(i / 2, white(stops[i] * strength))
                    c.strokeStyle = g
                    c.beginPath(); c.arc(cx, cy, k, from, from + Math.PI / 2, false); c.stroke()
                }
                straight(r, a, w - r, a, top); straight(x, r, x, h - r, side)
                straight(w - r, y, r, y, bottom); straight(a, h - r, a, r, side)
                corner(r, r, Math.PI, a, r, r, a, [side, 0.75, top])
                corner(w - r, r, -Math.PI / 2, w - r, a, x, r, [top, 0.20, side])
                corner(w - r, h - r, 0, x, h - r, w - r, y, [side, 0.60, bottom])
                corner(r, h - r, Math.PI / 2, r, y, a, h - r, [bottom, 0.12, side])
            }
            rim(2, 4, 0.18)
            rim(0.6, 1.2, 1)
        }
        onWidthChanged: requestPaint()
    }
    onXChanged: glass.requestPaint()
    onDarkChanged: glass.requestPaint()
    onYChanged: glass.requestPaint()

    Loader { id: glazing; anchors.fill: parent; sourceComponent: panel.pane }
    Binding { when: glazing.item !== null; target: glazing.item; property: "shade"; value: 0 }
    Loader { anchors.fill: parent; sourceComponent: panel.waterDrop }

    Repeater {
        model: panel.dots ? panel.openApps : []
        Loader {
            required property var modelData
            readonly property Item icon: row.children.length > modelData.at ? row.children[modelData.at] : null
            x: icon ? row.x + icon.x + (icon.width - width) / 2 : 0
            y: panel.height - 9
            sourceComponent: panel.dots
            onLoaded: {
                item.windows = modelData.windows
                item.tint = modelData.active ? (panel.dark ? "#FFCC00" : Qt.darker("#FFCC00", 1.3)) : panel.ink
                item.opacity = modelData.active ? 1 : 0.7
            }
        }
    }

    component Icon: Image {
        width: 40
        height: 40
        sourceSize: Qt.size(80, 80)
        smooth: true
        mipmap: true
        anchors.verticalCenter: parent.verticalCenter
    }

    Row {
        id: row
        anchors.centerIn: parent
        height: parent.height
        spacing: 6
        Icon { source: panel.icons + "system-file-manager.svg" }
        Icon { source: panel.appIcons[0] || "" }
        Icon { source: panel.appIcons[1] || "" }
        Icon { source: panel.icons + "plasmadiscover.svg" }
        Icon { source: panel.icons + "systemsettings.svg" }
        // The apps menu's nine dots, as org.umfa.apps draws them
        Icon {
            source: "data:image/svg+xml;utf8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" fill="' + panel.ink + '">'
                + [12, 20, 28].map(y => [12, 20, 28].map(x => '<circle cx="' + x + '" cy="' + y + '" r="2.6"/>').join("")).join("") + '</svg>')
        }
        // The two icon themes keep their places apart
        Icon { source: panel.icons + (panel.dark ? "../places/" : "../../places/scalable/") + (panel.trashFull ? "user-trash-full.svg" : "user-trash.svg") }
        Item { width: 8; height: 1 }
        // Plasma's notification icon, on the deck only while there is something to read
        Item {
            id: bellIcon
            visible: panel.notified
            width: 22
            height: 22
            anchors.verticalCenter: parent.verticalCenter
            Image {
                anchors.fill: parent
                sourceSize: Qt.size(44, 44)
                source: "data:image/svg+xml;utf8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="0 0 22 22">'
                    + '<g fill="none" stroke="' + panel.ink + '" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">'
                    + '<path d="M5 15.500c1.300-1.400 1.500-2.800 1.500-5.500a4.500 4.500 0 0 1 9 0c0 2.700.200 4.100 1.500 5.500z"/><path d="M9.500 18.200a1.800 1.800 0 0 0 3 0"/></g>'
                    + '<circle cx="16" cy="6" r="3.200" fill="' + panel.ink + '"/></svg>')
            }
        }
        // The tray's arrow: its other icons are all under it
        Item {
            width: 22
            height: 22
            anchors.verticalCenter: parent.verticalCenter
            Rectangle { x: 4; y: 10; width: 9; height: 1.5; rotation: -40; color: panel.ink; antialiasing: true }
            Rectangle { x: 10; y: 10; width: 9; height: 1.5; rotation: 40; color: panel.ink; antialiasing: true }
        }
        // The Quick Settings button, when its preview is the one running
        Loader { anchors.verticalCenter: parent.verticalCenter; sourceComponent: panel.button; visible: panel.button !== null }
        Item { width: 8; height: 1 }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            Text { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(new Date(), "hh:mm"); color: panel.ink; font.family: "Inter"; font.pixelSize: 15 }
            Text { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatDate(new Date(), "d MMM yyyy"); color: panel.ink; font.family: "Inter"; font.pixelSize: 12 }
        }
        Item { width: 6; height: 1 }
    }
}
