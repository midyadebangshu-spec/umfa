import QtQuick
import QtQuick.Window
import "../../../org.umfa.deckglass/contents/ui" as Deck

Item {
    id: view
    property bool dark: true
    property string engine: "DuckDuckGo"
    signal search(string words)
    signal focused()
    // Draws the glass, or the wallpaper behind it; each host has its own
    property Component backdrop: null
    property int motion: 240     // how long things take; 0 when animations are turned off

    // Bing has no logo here, so it shows its first letter
    readonly property string logo: ({ "DuckDuckGo": "duckduckgo", "Google": "google", "Brave Search": "brave", "Startpage": "startpage" })[engine] || ""

    // Glass and lettering follow the dark or light theme
    readonly property bool glassy: back.item !== null && back.item.active === true
    readonly property bool darkInk: !dark
    // Tint for when there is no real glass: enough to read on a bright wallpaper
    readonly property color tint: dark ? Qt.rgba(14 / 255, 16 / 255, 20 / 255, 0.62) : Qt.rgba(1, 1, 1, 0.62)
    readonly property color ink: darkInk ? "#14151A" : "#F6F8FA"
    readonly property color muted: darkInk ? "#2F343E" : "#E4E6EA"
    readonly property color edge: dark ? "#2A2F3A" : "#D8DBE1"

    function send() {
        const words = input.text.trim()
        if (!words) return
        view.search(words)
        input.text = ""
        input.focus = false
    }

    // Let go of the keyboard when the user turns to something else
    readonly property bool windowActive: Window.active
    onWindowActiveChanged: if (!windowActive) input.focus = false

    // Watches presses anywhere in the window. It lies on top, so the desktop's own mouse
    // handling cannot hide them from it, and it never takes a click away from anything.
    Item {
        parent: view.Window.contentItem
        anchors.fill: parent
        z: 1000
        PointHandler {
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onActiveChanged: {
                if (active && input.activeFocus && !bar.contains(bar.mapFromItem(parent, point.position.x, point.position.y)))
                    input.focus = false
            }
        }
    }

    Column {
        anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(parent.width - 32, 520)

        Rectangle {
            id: bar
            width: parent.width
            height: 48
            radius: 24
            color: "transparent"

            // With the pointer on it the bar wakes: a little larger and brighter, its
            // shadow deeper, and a glint follows the pointer over the glass
            HoverHandler { id: over }
            property real wake: over.hovered ? 1 : 0
            Behavior on wake { NumberAnimation { duration: view.motion; easing.type: Easing.OutCubic } }
            scale: view.motion > 0 ? 1 + 0.015 * wake : 1
            // Not while typing: light moving behind the words would get in the way
            property real glow: over.hovered && !input.activeFocus && view.motion > 0 ? 1 : 0
            Behavior on glow { NumberAnimation { duration: view.motion } }
            property point pointer
            Connections {
                target: over
                function onPointChanged() { if (over.hovered) bar.pointer = over.point.position }
            }
            property real glintX: pointer.x
            property real glintY: pointer.y
            // It trails a touch behind, and appears in place when the pointer arrives
            Behavior on glintX { enabled: bar.glow > 0.1; NumberAnimation { duration: view.motion * 0.6; easing.type: Easing.OutCubic } }
            Behavior on glintY { enabled: bar.glow > 0.1; NumberAnimation { duration: view.motion * 0.6; easing.type: Easing.OutCubic } }

            Loader { id: back; anchors.fill: parent; sourceComponent: view.backdrop }
            Binding { when: back.item !== null && back.item.light !== undefined; target: back.item; property: "light"; value: !view.dark }
            Binding { when: back.item !== null && back.item.wake !== undefined; target: back.item; property: "wake"; value: bar.wake }
            Binding { when: back.item !== null && back.item.glow !== undefined; target: back.item; property: "glow"; value: bar.glow }
            Binding { when: back.item !== null && back.item.glintAt !== undefined; target: back.item; property: "glintAt"; value: Qt.point(bar.glintX, bar.glintY) }
            Rectangle { anchors.fill: parent; radius: parent.radius; color: view.tint; visible: !view.glassy }
            // The rim of the glass, brightest where light would catch it
            Canvas {
                anchors.fill: parent
                visible: !view.glassy
                readonly property bool dark: view.dark
                onDarkChanged: requestPaint()
                onWidthChanged: requestPaint()
                onPaint: {
                    const c = getContext("2d"), w = width - 1, h = height - 1, r = h / 2
                    c.reset()
                    const rim = c.createLinearGradient(0, 0, 0, h)
                    rim.addColorStop(0, dark ? "rgba(255,255,255,0.45)" : "rgba(255,255,255,0.95)")
                    rim.addColorStop(0.4, dark ? "rgba(255,255,255,0.16)" : "rgba(255,255,255,0.55)")
                    rim.addColorStop(1, dark ? "rgba(255,255,255,0.12)" : "rgba(0,0,0,0.12)")
                    c.strokeStyle = rim; c.lineWidth = 1
                    c.translate(0.5, 0.5)
                    c.beginPath()
                    c.moveTo(r, 0); c.arcTo(w, 0, w, h, r); c.arcTo(w, h, 0, h, r)
                    c.arcTo(0, h, 0, 0, r); c.arcTo(0, 0, w, 0, r); c.closePath()
                    c.stroke()
                }
            }
            // Without real glass it still brightens
            Rectangle { anchors.fill: parent; radius: parent.radius; color: "#FFFFFF"; opacity: (view.dark ? 0.04 : 0.08) * bar.wake; visible: !view.glassy }
            // The deck's water drop, one on each end of the bar
            Deck.WaterDrop {
                anchors.fill: parent
                watch: bar
                behind: back.item
                light: !view.dark
                duration: view.motion
                magnify: 1.15
                findIcons: () => [engineDisc]
            }
            Deck.WaterDrop {
                anchors.fill: parent
                watch: bar
                behind: back.item
                light: !view.dark
                duration: view.motion
                findIcons: () => [go]
            }

            MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onClicked: input.forceActiveFocus() }

            Rectangle {
                id: engineDisc
                x: 8
                anchors.verticalCenter: parent.verticalCenter
                width: 32
                height: 32
                radius: 16
                color: "#FFFFFF"
                border.color: view.glassy ? "transparent" : view.edge
                Image {
                    anchors.centerIn: parent
                    width: 20
                    height: 20
                    sourceSize: Qt.size(40, 40)
                    visible: view.logo !== ""
                    source: view.logo ? Qt.resolvedUrl("../images/" + view.logo + ".svg") : ""
                }
                Text {
                    anchors.centerIn: parent
                    visible: view.logo === ""
                    text: view.engine.charAt(0)
                    color: "#14151A"
                    font.family: "Inter"
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                }
                Accessible.role: Accessible.Graphic
                Accessible.name: view.engine
            }
            Text {
                x: 52
                anchors.verticalCenter: parent.verticalCenter
                visible: input.text === ""
                text: "Search the web"
                // Firms up as the glass under it brightens
                color: Qt.tint(view.muted, Qt.rgba(view.ink.r, view.ink.g, view.ink.b, bar.wake))
                font.family: "Inter"
                font.pixelSize: 14
            }
            TextInput {
                id: input
                anchors { left: parent.left; leftMargin: 52; right: go.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                color: view.ink
                selectionColor: "#FFCC00"
                selectedTextColor: "#14151A"
                font.family: "Inter"
                font.pixelSize: 14
                clip: true
                activeFocusOnTab: true
                Accessible.role: Accessible.EditableText
                Accessible.name: "Search the web"
                onActiveFocusChanged: if (activeFocus) view.focused()
                onAccepted: view.send()
                Keys.onEscapePressed: { text = ""; focus = false }
            }
            Rectangle {
                id: go
                anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                width: 36
                height: 36
                radius: 18
                // Only the arrow: the water drop is what shows under the pointer. The
                // circle is for the keyboard, which the drop does not follow.
                color: Qt.rgba(view.ink.r, view.ink.g, view.ink.b, activeFocus ? 0.16 : 0)
                Behavior on color { ColorAnimation { duration: 120 } }
                activeFocusOnTab: true
                border.width: activeFocus ? 2 : 0
                border.color: view.ink
                Accessible.role: Accessible.Button
                Accessible.name: "Search"
                Keys.onReturnPressed: view.send()
                Keys.onSpacePressed: view.send()
                Image {
                    anchors.centerIn: parent
                    width: 26
                    height: 16
                    sourceSize: Qt.size(52, 32)
                    source: Qt.resolvedUrl("../images/arrow-" + (view.darkInk ? "ink" : "light") + ".svg")
                }
                MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: view.send() }
            }
        }
    }
}
