// Quick Settings over the panel, on any PC. preview.sh puts this beside the
// widget's own files. A preview cannot run programs, so it asks `umfa-quick watch`
// through files in the `talk` folder.
import QtQuick
import QtQuick.Window
import "plasmoids/org.umfa.quick/contents/ui"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.home/contents/ui"

Window {
    id: window
    visible: true
    width: 1280
    height: 720
    title: "Umfa Quick Settings"

    // preview.sh passes these after "--"
    function given(name) {
        const found = Qt.application.arguments.find(a => a.startsWith("--" + name + "="))
        return found ? found.slice(name.length + 3) : ""
    }
    readonly property string talk: "file://" + given("talk")
    readonly property string repo: "file://" + given("repo")
    readonly property string wallpaperFile: repo + "/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
    readonly property bool lightAsked: given("light") === "yes"

    property var status: ({})
    property bool quiet: false
    property bool open: true
    // The preview's own look: its "Dark mode" tile shows and switches this
    property bool sampleDark: !lightAsked
    readonly property bool dark: sampleDark

    property int asked: 0
    function ask(line) {
        const request = new XMLHttpRequest()
        request.open("PUT", talk + "/ask-" + (1000000 + asked++))
        request.send(line + "\n")
    }
    function read() {
        const request = new XMLHttpRequest()
        request.onreadystatechange = () => {
            if (request.readyState !== XMLHttpRequest.DONE || !request.responseText) return
            try {
                const found = JSON.parse(request.responseText)
                if (JSON.stringify(found) !== JSON.stringify(window.status)) {
                    window.status = found
                }
            } catch (e) {}
        }
        request.open("GET", talk + "/status.json")
        request.send()
    }
    Timer { interval: 250; repeat: true; running: true; triggeredOnStart: true; onTriggered: window.read() }

    Image { id: wallpaper; anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: window.wallpaperFile }
    MouseArea { anchors.fill: parent; onClicked: window.open = false }

    // The search bar of the home screen, so the glass can be compared
    HomeView {
        x: (parent.width - 560) / 2
        y: parent.height * 0.2
        width: 560
        height: 96
        dark: window.dark
        backdrop: Component { LiquidGlass { source: wallpaper; area: Qt.rect((window.width - 520) / 2, window.height * 0.2, 520, 48); light: !window.dark } }
    }

    // The popup, in the corner, on the same glass as the deck
    Item {
        id: popup
        width: view.implicitWidth
        height: view.implicitHeight
        x: window.width - width - 12
        y: deck.y - height - 12 + (window.open ? 0 : 16)
        opacity: window.open ? 1 : 0
        scale: window.open ? 1 : 0.96
        transformOrigin: Item.BottomRight
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 160 } }
        Behavior on y { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        Behavior on scale { NumberAnimation { duration: 260; easing.type: Easing.OutBack } }

        Image { id: blurred; source: "file://" + window.given("blurred"); visible: false; onStatusChanged: pane.requestPaint() }
        Canvas {
            id: pane
            // Only where the real glass cannot be drawn
            visible: !liquid.active
            // Room around the glass for its shadow
            readonly property int room: 32
            x: -room
            y: -room
            width: parent.width + room * 2
            height: parent.height + room * 2
            onPaint: {
                const c = getContext("2d"), r = 28, w = popup.width, h = popup.height
                function shape(grow, drop) {
                    const g = grow || 0, d = drop || 0, round = r + g
                    const x0 = -g, y0 = -g + d, x1 = w + g, y1 = h + g + d
                    c.beginPath()
                    c.moveTo(x0 + round, y0); c.arcTo(x1, y0, x1, y1, round); c.arcTo(x1, y1, x0, y1, round)
                    c.arcTo(x0, y1, x0, y0, round); c.arcTo(x0, y0, x1, y0, round); c.closePath()
                }
                c.reset()
                c.translate(room, room)
                // The shadow, as faint layers one inside another: a real blur is far too slow here
                c.fillStyle = "rgba(0,0,0,0.028)"
                for (let i = 11; i > 0; i--) { shape(i * 2, 8); c.fill() }
                c.save(); shape(); c.clip()
                if (blurred.status === Image.Ready) {
                    const iw = blurred.implicitWidth, ih = blurred.implicitHeight
                    const k = Math.max(window.width / iw, window.height / ih)
                    c.drawImage(blurred, (window.width - iw * k) / 2 - popup.x, (window.height - ih * k) / 2 - popup.y, iw * k, ih * k)
                }
                c.fillStyle = window.dark ? "rgba(14,16,20,0.66)" : "rgba(244,245,248,0.62)"
                c.fillRect(0, 0, w, h)
                const sheen = c.createLinearGradient(0, 0, 0, h * 0.5)
                sheen.addColorStop(0, window.dark ? "rgba(255,255,255,0.10)" : "rgba(255,255,255,0.45)")
                sheen.addColorStop(1, "rgba(255,255,255,0)")
                c.fillStyle = sheen; c.fillRect(0, 0, w, h)
                c.restore()
                // The lit rim: brightest where the light falls, from the upper left
                const rim = c.createLinearGradient(0, 0, w, h)
                rim.addColorStop(0, "rgba(255,255,255,0.70)")
                rim.addColorStop(0.3, "rgba(255,255,255,0.18)")
                rim.addColorStop(0.72, "rgba(255,255,255,0.10)")
                rim.addColorStop(1, "rgba(255,255,255,0.45)")
                c.strokeStyle = rim; c.lineWidth = 1.4; shape(); c.stroke()
            }
            onWidthChanged: requestPaint()
            onHeightChanged: requestPaint()
            Connections { target: window; function onDarkChanged() { pane.requestPaint() } }
        }
        DeckGlass {
            id: liquid
            anchors.fill: parent
            corner: 28
            frost: 12
            light: !window.dark
            wallpaper: window.wallpaperFile
            screenSize: Qt.size(window.width, window.height)
            origin: Qt.point(popup.x, popup.y)
        }
        MouseArea { anchors.fill: parent }
        QuickView {
            id: view
            anchors.fill: parent
            status: Object.assign({}, window.status, window.status.dark === undefined ? {} : { dark: window.sampleDark })
            quiet: window.quiet
            dark: window.dark
            shown: window.open
            onPhone: (what, id) => {
                window.ask(("phone " + what + " " + id).trim())
                if (what === "ring") said = "Ringing."
            }
            onSend: id => window.ask("open file-chooser")
            onChange: (key, value) => {
                if (key === "dark") window.sampleDark = value === "on"
                if (key === "quiet") window.quiet = value === "on"
                else window.ask(key + " " + value)
            }
            onOpen: what => window.ask("open " + what)
        }
    }

    PreviewPanel {
        id: deck
        dark: window.dark
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 8 }
        umfaIcons: window.repo + "/overlay/usr/share/icons/Umfa/scalable/apps/"
        umfaIconsLight: window.repo + "/overlay/usr/share/icons/Umfa-light/scalable/apps/"
        appIcons: ["file:///usr/share/icons/hicolor/128x128/apps/firefox.png", window.given("office") ? "file://" + window.given("office") : "file:///usr/share/icons/hicolor/128x128/apps/firefox.png"]
        pane: Component { DeckGlass { wallpaper: window.wallpaperFile; screenSize: Qt.size(window.width, window.height); origin: Qt.point(deck.x, deck.y) } }
        backdrop: "file://" + window.given("blurred")
        windowWidth: window.width
        windowHeight: window.height
        button: Component {
            Item {
                width: marks.width + 16
                height: 34
                Rectangle { anchors.fill: parent; radius: 10; color: window.open ? (window.dark ? "#24FFFFFF" : "#1A14151A") : "transparent" }
                DeckStatus { id: marks; anchors.centerIn: parent; glance: window.status; ink: deck.ink }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.open = !window.open }
            }
        }
    }

    // --phone opens the phone screen, for a picture of it
    Component.onCompleted: if (Qt.application.arguments.indexOf("--phone") >= 0) view.phoning = true

    // For a picture without a screen: --shot=<file>
    Timer {
        interval: 2500
        running: window.given("shot") !== ""
        onTriggered: window.contentItem.grabToImage(result => { result.saveToFile(window.given("shot")); Qt.quit() })
    }
}
