import QtQuick
import QtQuick.Controls.impl
import QtQuick.Window
import org.umfa.search

// The search box: apps, settings, files, sums and the web. Opened with Alt+Space.
Window {
    id: window
    width: 604
    // Room for the longest list and for the shadow; the card is only as tall as it needs
    height: 480
    visible: true
    color: "transparent"
    flags: Qt.Dialog | Qt.FramelessWindowHint
    title: "Search"

    Backend { id: backend; Component.onCompleted: start() }

    readonly property bool night: backend.dark
    // True once the pane of glass is really drawn; until then, and where it cannot be, the card is solid
    readonly property bool glassy: pane.item !== null && pane.item.active
    readonly property color paper: night ? "#12141A" : "#FCFCFD"
    // The preview puts the wallpaper behind the box; the real box has the desktop there
    readonly property string staged: backend.backdrop || ""
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? (glassy ? "#C6CBD4" : "#9BA3AF") : (glassy ? "#3F4552" : "#5F6673")
    readonly property color edge: night ? "#2CFFFFFF" : "#1F14151A"
    readonly property color line: night ? "#14FFFFFF" : "#1014151A"
    readonly property color tile: night ? "#1AFFFFFF" : "#0D14151A"
    readonly property color accent: night ? "#FFCC00" : "#8A6100"
    readonly property bool motion: backend.level !== "Lite"

    // Close when the user clicks somewhere else
    property bool wasActive: false
    onActiveChanged: {
        if (active) wasActive = true
        else if (wasActive && !backend.keepOpen) Qt.quit()
    }
    MouseArea { anchors.fill: parent; onClicked: if (!backend.keepOpen) Qt.quit() }

    Timer { interval: 100; repeat: true; running: backend.indexing; onTriggered: backend.poll() }

    ListModel { id: rows }
    // Nothing typed: the apps opened lately, side by side
    property bool before: true
    property int chosen: 0
    // True while new results are being put in place: nothing glides then
    property bool fresh: false
    property string shownFor: ""

    // Rows move under a pointer that is lying still, when the list scrolls or grows.
    // Only a pointer that has itself moved may take the selection
    property point lastPointer: Qt.point(-1, -1)
    function pointed(item, mouse) {
        const at = item.mapToItem(null, mouse.x, mouse.y)
        const moved = lastPointer.x >= 0 && (Math.abs(at.x - lastPointer.x) > 1 || Math.abs(at.y - lastPointer.y) > 1)
        lastPointer = Qt.point(at.x, at.y)
        return moved
    }
    Connections {
        target: backend
        function onResultsChanged() {
            // The same words with more found (the files arrived): the choice stays put
            const again = window.shownFor === input.text
            const held = again ? Math.max(0, window.before ? window.chosen : list.currentIndex) : 0
            window.shownFor = input.text
            window.fresh = true
            scroll.stop()
            rows.clear()
            const found = JSON.parse(backend.results || "[]")
            window.before = input.text.trim() === ""
            for (let i = 0; i < found.length; i++) rows.append(found[i])
            const keep = Math.max(0, Math.min(held, rows.count - 1))
            window.chosen = window.before ? keep : 0
            list.currentIndex = !window.before && rows.count ? keep : -1
            list.positionViewAtBeginning()
            if (keep > 0 && !window.before) window.reveal(false)
            Qt.callLater(() => window.fresh = false)
        }
    }

    function open(index) {
        if (index < 0 || index >= rows.count) return
        const row = rows.get(index)
        if (row.kind === "Answer") {
            clipboard.text = row.copy
            clipboard.selectAll()
            clipboard.copy()
            copied.start()
        } else if (backend.activate(index)) Qt.quit()
    }
    TextEdit { id: clipboard; visible: false }
    // A moment for the clipboard to be taken over before the box goes
    Timer { id: copied; interval: 450; onTriggered: if (!backend.keepOpen) Qt.quit() }

    function step(by) {
        if (window.before) window.chosen = Math.max(0, Math.min(rows.count - 1, window.chosen + by))
        else {
            list.currentIndex = Math.max(0, Math.min(rows.count - 1, list.currentIndex + by))
            reveal(window.motion)
        }
    }

    // Scrolls until the chosen row is in view, gliding rather than jumping
    function reveal(glide) {
        const item = list.currentItem
        if (!item) return
        const from = scroll.running ? scroll.to : list.contentY
        const to = item.y < from ? item.y : Math.max(from, item.y + item.height - list.height)
        scroll.stop()
        if (to === list.contentY) return
        if (!glide) { list.contentY = to; return }
        scroll.from = list.contentY
        scroll.to = to
        scroll.start()
    }
    NumberAnimation { id: scroll; target: list; property: "contentY"; duration: 180; easing.type: Easing.OutCubic }

    // The name with what was typed picked out in it
    function marked(name) {
        const safe = t => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
        const words = input.text.trim().toLowerCase().split(/\s+/).filter(w => w !== "")
        const low = name.toLowerCase()
        const hit = new Array(name.length).fill(false)
        for (const word of words) {
            const at = low.indexOf(word)
            for (let i = 0; at >= 0 && i < word.length; i++) hit[at + i] = true
        }
        let out = ""
        for (let i = 0; i < name.length;) {
            let end = i
            while (end < name.length && hit[end] === hit[i]) end++
            const part = safe(name.slice(i, end))
            out += hit[i] ? "<font color=\"" + window.accent + "\">" + part + "</font>" : part
            i = end
        }
        return out
    }

    Image { anchors.fill: parent; source: window.staged; fillMode: Image.PreserveAspectCrop; visible: window.staged !== "" }

    // The same glass as the deck and Quick Settings: it bends its own copy of the
    // wallpaper. A window cannot ask where it is, but the desktop puts this one in
    // the middle of the screen.
    Loader {
        id: pane
        x: card.x
        y: card.y
        width: card.width
        height: card.height
        opacity: card.opacity
        scale: card.scale
        transformOrigin: Item.Top
        active: backend.glass
        source: active ? backend.glassPane : ""
        onLoaded: {
            item.corner = card.radius
            item.frost = 14
            item.thicken = 0.24
            item.light = Qt.binding(() => !window.night)
            item.wallpaper = Qt.binding(() => backend.wallpaper)
            item.screenSize = Qt.binding(() => window.staged ? Qt.size(window.width, window.height) : Qt.size(window.Screen.width, window.Screen.height))
            item.origin = Qt.binding(() => window.staged ? Qt.point(card.x, card.y)
                : Qt.point((window.Screen.width - window.width) / 2 + card.x, (window.Screen.height - window.height) / 2 + card.y))
        }
    }

    // Soft shadow under the card; the glass brings its own
    Repeater {
        model: window.glassy ? 0 : 5
        Rectangle {
            required property int index
            x: card.x - index * 2
            y: card.y - index * 2 + 5
            width: card.width + index * 4
            height: card.height + index * 4
            radius: card.radius + index * 2
            color: "transparent"
            border.width: 2
            border.color: Qt.rgba(0, 0, 0, 0.13 - index * 0.025)
        }
    }

    Rectangle {
        id: card
        x: 32
        y: 32
        width: parent.width - 64
        readonly property real wanted: field.height
            + (window.before ? (rows.count ? 80 : 0) : list.height + 12)
            + (note.visible ? note.height + 10 : 0)
        height: wanted
        radius: 14
        color: window.glassy ? "transparent" : window.paper
        border.width: window.glassy ? 0 : 1
        border.color: window.edge
        clip: true
        // Stretches to fit what arrives rather than jumping
        Behavior on height { enabled: window.motion; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }

        opacity: 0
        scale: window.motion ? 0.97 : 1
        transformOrigin: Item.Top
        Component.onCompleted: { opacity = 1; scale = 1 }
        Behavior on opacity { NumberAnimation { duration: window.motion ? 160 : 80 } }
        Behavior on scale { NumberAnimation { duration: 220; easing.type: Easing.OutBack } }

        // So that a click on the card is not a click beside it
        MouseArea { anchors.fill: parent }
        // Light caught along the top of the glass
        Rectangle { visible: !window.glassy; anchors.horizontalCenter: parent.horizontalCenter; y: 1; width: parent.width - 2 * card.radius; height: 1; color: window.night ? "#2AFFFFFF" : "#FFFFFF" }

        Item {
            id: field
            width: parent.width
            height: 48

            // Magnifying glass, drawn so it does not depend on an icon theme
            Item {
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                width: 17
                height: 17
                Rectangle { width: 12; height: 12; radius: 6; color: "transparent"; border.width: 2; border.color: window.muted }
                Rectangle { x: 9; y: 11.5; width: 7; height: 2; radius: 1; rotation: 45; color: window.muted }
            }
            Text {
                x: 54
                anchors.verticalCenter: parent.verticalCenter
                visible: input.text === ""
                text: "Search, or type a sum"
                color: window.muted
                font.family: "Inter"
                font.pixelSize: 16
            }
            TextInput {
                id: input
                anchors { left: parent.left; leftMargin: 54; right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
                color: window.ink
                selectionColor: "#FFCC00"
                selectedTextColor: "#14151A"
                font.family: "Inter"
                font.pixelSize: 16
                clip: true
                focus: true
                Accessible.role: Accessible.EditableText
                Accessible.name: "Search"
                onTextChanged: backend.search(text)
                Keys.onDownPressed: window.step(1)
                Keys.onUpPressed: window.step(-1)
                Keys.onLeftPressed: event => { if (window.before) window.step(-1); else event.accepted = false }
                Keys.onRightPressed: event => { if (window.before) window.step(1); else event.accepted = false }
                Keys.onReturnPressed: window.open(window.before ? window.chosen : list.currentIndex)
                Keys.onEnterPressed: window.open(window.before ? window.chosen : list.currentIndex)
                Keys.onEscapePressed: Qt.quit()
            }
        }

        Rectangle { y: field.height; width: parent.width; height: 1; color: window.line; visible: rows.count > 0 }

        // ---- before anything is typed
        Item {
            id: lately
            visible: window.before && rows.count > 0
            x: 6
            y: field.height + 7
            width: parent.width - 12
            height: 68
            readonly property real cell: width / 6
            Bead {
                x: window.chosen * lately.cell
                width: lately.cell
                height: parent.height
                Behavior on x { enabled: window.motion; NumberAnimation { duration: 320; easing.type: Easing.OutBack; easing.overshoot: 0.8 } }
            }
            Repeater {
                model: window.before ? rows : null
                Item {
                    id: app
                    required property int index
                    required property string name
                    required property string icon
                    x: index * lately.cell
                    width: lately.cell
                    height: lately.height
                    Accessible.role: Accessible.Button
                    Accessible.name: name
                    Picture { anchors.horizontalCenter: parent.horizontalCenter; y: 8; size: 32; icon: app.icon; name: app.name }
                    Text {
                        x: 4
                        y: 46
                        width: parent.width - 8
                        horizontalAlignment: Text.AlignHCenter
                        elide: Text.ElideRight
                        text: app.name
                        textFormat: Text.PlainText
                        color: window.chosen === app.index ? window.ink : window.muted
                        font.family: "Inter"
                        font.pixelSize: 12
                    }
                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        onPositionChanged: mouse => { if (window.pointed(this, mouse)) window.chosen = app.index }
                        onClicked: window.open(app.index)
                    }
                }
            }
        }

        // ---- what was found
        ListView {
            id: list
            visible: !window.before
            x: 6
            y: field.height + 6
            width: parent.width - 12
            // The best match and eight more: never half a row
            height: window.before ? 0 : Math.min(contentHeight, 52 + 8 * 34)
            clip: true
            model: window.before ? null : rows
            boundsBehavior: Flickable.StopAtBounds
            highlightFollowsCurrentItem: false

            // The drop of water. Its leading edge runs ahead of the other, so it
            // stretches on the way and gathers itself on arriving
            Bead {
                id: water
                // Among the rows, so that it scrolls with them and lies under them
                parent: list.contentItem
                property bool down: true
                property real upper: 0
                property real lower: 0
                property real goal: 0
                function go() {
                    const item = list.currentItem
                    if (!item) return
                    if (item.y !== goal) down = item.y > goal
                    goal = item.y
                    upper = item.y
                    lower = item.y + item.height
                }
                visible: list.currentItem !== null
                z: 1
                width: list.width
                y: upper
                height: Math.max(0, lower - upper)
                Behavior on upper { enabled: window.motion && !window.fresh; NumberAnimation { duration: water.down ? 260 : 170; easing.type: Easing.OutBack; easing.overshoot: 0.7 } }
                Behavior on lower { enabled: window.motion && !window.fresh; NumberAnimation { duration: water.down ? 170 : 260; easing.type: Easing.OutBack; easing.overshoot: 0.7 } }
            }
            onCurrentItemChanged: water.go()
            // A row may settle into its place after it is first chosen
            Connections {
                target: list.currentItem
                ignoreUnknownSignals: true
                function onYChanged() { water.go() }
                function onHeightChanged() { water.go() }
            }

            delegate: Item {
                id: row
                required property int index
                required property string kind
                required property string name
                required property string detail
                required property string icon
                readonly property bool first: index === 0
                readonly property bool sum: kind === "Answer"
                readonly property bool current: list.currentIndex === index
                width: list.width
                z: 2        // above the drop
                height: first && kind !== "Web" ? 52 : 34
                readonly property bool large: height > 34
                Accessible.role: Accessible.ListItem
                Accessible.name: name + ", " + (sum ? "answer" : kind)

                Picture {
                    visible: !row.sum
                    x: 22 - width / 2
                    anchors.verticalCenter: parent.verticalCenter
                    size: row.large ? 32 : 20
                    icon: row.icon
                    name: row.kind === "Web" ? "@" : row.name
                }
                Rectangle {
                    visible: row.sum
                    x: 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 32
                    height: 32
                    radius: 8
                    color: window.tile
                    Text { anchors.centerIn: parent; text: "="; color: window.accent; font.family: "Inter"; font.pixelSize: 17; font.weight: Font.DemiBold }
                }

                // The best match: its name large, with what it is under it
                Column {
                    visible: row.large
                    x: 48
                    width: parent.width - 48 - 96
                    anchors.verticalCenter: parent.verticalCenter
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        text: row.sum || row.kind === "Web" ? row.name : window.marked(row.name)
                        textFormat: row.sum || row.kind === "Web" ? Text.PlainText : Text.StyledText
                        color: window.ink
                        font.family: "Inter"
                        font.pixelSize: row.sum ? 20 : 14
                        font.weight: Font.DemiBold
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideMiddle
                        visible: text !== ""
                        text: row.sum ? row.detail : row.kind === "Setting" ? "Settings page" : row.detail
                        textFormat: Text.PlainText
                        color: window.muted
                        font.family: "Inter"
                        font.pixelSize: 12
                    }
                }
                // Every other: one line
                Text {
                    id: title
                    visible: !row.large
                    x: 48
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, parent.width - 48 - 68)
                    elide: Text.ElideRight
                    // The web row only repeats what was typed: nothing to pick out
                    text: row.kind === "Web" ? row.name : window.marked(row.name)
                    textFormat: row.kind === "Web" ? Text.PlainText : Text.StyledText
                    color: window.ink
                    font.family: "Inter"
                    font.pixelSize: 13
                    font.weight: Font.Medium
                }
                Text {
                    visible: !row.large && row.kind !== "Setting" && row.kind !== "Web"
                    anchors { left: title.right; leftMargin: 8; right: parent.right; rightMargin: 68; baseline: title.baseline }
                    elide: Text.ElideMiddle
                    text: row.detail
                    textFormat: Text.PlainText
                    color: window.muted
                    font.family: "Inter"
                    font.pixelSize: 12
                }
                Text {
                    anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                    text: row.large && row.current ? (row.sum ? (copied.running ? "Copied" : "Enter to copy") : "Enter to open") : row.sum ? "Answer" : row.kind
                    color: window.muted
                    font.family: "Inter"
                    font.pixelSize: 12
                }
                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    onPositionChanged: mouse => { if (window.pointed(this, mouse)) list.currentIndex = row.index }
                    onClicked: { list.currentIndex = row.index; window.open(row.index) }
                }
            }
        }

        Text {
            id: note
            x: 54
            y: card.wanted - height - 8
            width: parent.width - 74
            visible: text !== ""
            text: backend.message || (backend.indexing && input.text !== "" ? "Still looking through your files…" : "")
            wrapMode: Text.WordWrap
            color: window.muted
            font.family: "Inter"
            font.pixelSize: 12
        }
    }

    // A raised bead of glass, under what is chosen
    component Bead: Rectangle {
        radius: 8
        gradient: Gradient {
            GradientStop { position: 0; color: window.night ? "#2BFFFFFF" : "#FFFFFFFF" }
            GradientStop { position: 1; color: window.night ? "#14FFFFFF" : "#F2EDEFF3" }
        }
        border.width: 1
        border.color: window.night ? "#26FFFFFF" : "#1814151A"
        Rectangle { x: 10; y: 1; width: parent.width - 20; height: 1; color: window.night ? "#22FFFFFF" : "#FFFFFF" }
    }

    // An app's own icon, or its first letter where the icon theme has none
    component Picture: Item {
        id: pic
        property string icon: ""
        property string name: ""
        property int size: 24
        width: size
        height: size
        Rectangle {
            anchors.fill: parent
            radius: pic.size * 0.28
            visible: picture.status !== Image.Ready
            color: window.tile
            Text { anchors.centerIn: parent; text: pic.name.charAt(0).toUpperCase(); color: window.ink; font.family: "Inter"; font.pixelSize: Math.max(12, pic.size * 0.42); font.weight: Font.DemiBold }
        }
        IconImage {
            id: picture
            anchors.fill: parent
            sourceSize: Qt.size(pic.size, pic.size)
            name: pic.icon.startsWith("/") ? "" : pic.icon
            source: pic.icon.startsWith("/") ? "file://" + pic.icon : ""
        }
    }
}
