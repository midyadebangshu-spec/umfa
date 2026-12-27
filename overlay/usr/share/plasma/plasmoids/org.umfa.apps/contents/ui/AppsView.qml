// The apps menu: a search box over every installed app, on the deck's glass.
// Plain QtQuick, so that the preview runs the same code as Plasma; the host
// gives the apps, draws their icons and starts them.
import QtQuick
import "../../../org.umfa.deckglass/contents/ui" as Deck

FocusScope {
    id: view
    property var apps: []           // { name, icon, file, words }, A to Z
    property bool dark: true
    property bool motion: true
    property Component picture: null    // draws an icon from its `name`
    signal open(var app)
    signal help(var app)
    signal uninstall(var app)
    signal dismissed()

    readonly property int columns: 7
    implicitWidth: 640
    implicitHeight: 440

    readonly property color ink: dark ? "#F1F3F6" : "#22252B"
    readonly property color faint: dark ? "#9AA0A8" : "#6A7079"
    readonly property color line: dark ? Qt.rgba(1, 1, 1, 0.14) : Qt.rgba(0, 0, 0, 0.10)

    // What the box shows: names that begin with the words typed, then names that
    // hold them, then apps that only mention them
    readonly property var shown: {
        const typed = input.text.trim().toLowerCase()
        if (!typed) return apps
        const ranked = []
        for (let i = 0; i < apps.length; i++) {
            const name = apps[i].name.toLowerCase()
            const rank = name.startsWith(typed) || name.indexOf(" " + typed) >= 0 ? 0
                : name.indexOf(typed) >= 0 ? 1
                : String(apps[i].words || "").indexOf(typed) >= 0 ? 2 : -1
            if (rank >= 0) ranked.push({ app: apps[i], rank: rank, at: i })
        }
        ranked.sort((a, b) => a.rank - b.rank || a.at - b.at)
        return ranked.map(r => r.app)
    }
    onShownChanged: {
        grid.currentIndex = shown.length ? 0 : -1
        grid.positionViewAtBeginning()
        bead.go(false)
    }

    readonly property alias typed: input.text
    readonly property alias selected: grid.currentIndex
    readonly property alias scrolled: grid.contentY
    readonly property alias list: grid

    // As it should be each time it opens
    function reset() {
        menu.close()
        input.text = ""
        grid.currentIndex = apps.length ? 0 : -1
        grid.positionViewAtBeginning()
        bead.go(false)
        input.forceActiveFocus()
    }
    function select(index) {
        if (!shown.length) return
        grid.currentIndex = Math.max(0, Math.min(shown.length - 1, index))
        // The first and last rows show the space beyond them too
        if (grid.currentIndex < columns) grid.positionViewAtBeginning()
        else if (Math.floor(grid.currentIndex / columns) === Math.floor((shown.length - 1) / columns)) grid.positionViewAtEnd()
        else grid.positionViewAtIndex(grid.currentIndex, GridView.Contain)
        bead.go(true)
    }
    function launch(index) {
        if (index >= 0 && index < shown.length) view.open(shown[index])
    }
    // The right click's menu for an app, also on the keyboard's menu key
    function offer(index, item, x, y) {
        if (index < 0 || index >= shown.length) return
        select(index)
        const entries = [["open", "Open"], ["help", "Get help"]]
        if (shown[index].removable) entries.push(["uninstall", "Uninstall"])
        menu.open(item, x, y, entries, shown[index])
    }

    // Only a pointer that has moved takes the selection: a list scrolling under a
    // still one does not
    property point pointer: Qt.point(-1, -1)
    function pointed(item, mouse, index) {
        const at = item.mapToItem(view, mouse.x, mouse.y)
        const moved = pointer.x >= 0 && (Math.abs(at.x - pointer.x) > 0.5 || Math.abs(at.y - pointer.y) > 0.5)
        pointer = at
        if (moved && grid.currentIndex !== index) {
            grid.currentIndex = index
            bead.go(true)
        }
    }

    // The magnifying glass
    Rectangle { x: 37; y: 15; width: 11; height: 11; radius: 5.5; color: "transparent"; border.width: 2; border.color: view.faint }
    Rectangle { x: 45; y: 26; width: 6; height: 2; rotation: 45; color: view.faint }
    Text {
        x: 58; y: 0; height: 43; verticalAlignment: Text.AlignVCenter
        visible: input.text === ""
        text: "Search apps"
        color: view.faint
        font.family: "Inter"; font.pixelSize: 13
    }
    TextInput {
        id: input
        x: 58; y: 0; width: view.width - 82; height: 43
        verticalAlignment: TextInput.AlignVCenter
        focus: true
        clip: true
        color: view.ink
        selectionColor: view.dark ? "#4A505C" : "#C9CED8"
        selectedTextColor: view.ink
        font.family: "Inter"; font.pixelSize: 13
        Keys.onPressed: event => {
            const row = view.columns, page = view.columns * 4, at = grid.currentIndex
            const atEnd = cursorPosition === text.length
            event.accepted = true
            if (event.key === Qt.Key_Down) view.select(at + row)
            else if (event.key === Qt.Key_Up) view.select(at - row >= 0 ? at - row : at)
            else if (event.key === Qt.Key_Right && atEnd) view.select(at + 1)
            else if (event.key === Qt.Key_Left && (text === "" || cursorPosition === 0)) view.select(at - 1)
            else if (event.key === Qt.Key_Tab) view.select((at + 1) % Math.max(1, view.shown.length))
            else if (event.key === Qt.Key_Backtab) view.select((at - 1 + view.shown.length) % Math.max(1, view.shown.length))
            else if (event.key === Qt.Key_PageDown) view.select(at + page)
            else if (event.key === Qt.Key_PageUp) view.select(at - page)
            else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) view.launch(at)
            else if (event.key === Qt.Key_Menu && grid.currentItem) view.offer(at, grid.currentItem, grid.cellWidth / 2, grid.cellHeight / 2)
            else if (event.key === Qt.Key_Escape) { if (text) text = ""; else view.dismissed() }
            else event.accepted = false
        }
    }
    Rectangle { y: 43; width: view.width; height: 1; color: view.line }

    GridView {
        id: grid
        x: 12; y: 44
        width: view.columns * cellWidth
        height: view.height - 52
        cellWidth: 88
        cellHeight: 92
        header: Item { width: 1; height: 8 }
        footer: Item { width: 1; height: 8 }
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: view.shown
        keyNavigationEnabled: false
        highlightFollowsCurrentItem: false
        delegate: Item {
            id: cell
            required property var modelData
            required property int index
            width: grid.cellWidth
            height: grid.cellHeight
            z: 2
            Accessible.role: Accessible.Button
            Accessible.name: modelData.name
            Loader {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 11
                width: 44
                height: 44
                sourceComponent: view.picture
                onLoaded: item.name = Qt.binding(() => cell.modelData.icon)
            }
            Text {
                x: 4; y: 61; width: parent.width - 8
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                lineHeight: 0.95
                elide: Text.ElideRight
                text: cell.modelData.name
                textFormat: Text.PlainText
                color: view.ink
                font.family: "Inter"; font.pixelSize: 12
            }
            MouseArea {
                id: spot
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onPositionChanged: mouse => view.pointed(spot, mouse, cell.index)
                onClicked: mouse => {
                    if (mouse.button === Qt.RightButton) view.offer(cell.index, spot, mouse.x, mouse.y)
                    else view.launch(cell.index)
                }
            }
        }

        // The drop behind the chosen app: the side in front runs faster, so it
        // stretches as it goes
        Item {
            id: bead
            parent: grid.contentItem
            z: 1
            visible: grid.currentIndex >= 0
            property real fromX: 0
            property real toX: 0
            property real fromY: 0
            property real toY: 0
            property bool gliding: false
            property bool rightwards: true
            property bool downwards: true
            readonly property int time: 190
            x: Math.min(fromX, toX) + 2
            y: Math.min(fromY, toY) + 2
            width: Math.abs(toX - fromX) - 4
            height: Math.abs(toY - fromY) - 4
            function go(glide) {
                const index = grid.currentIndex
                if (index < 0) return
                const left = (index % view.columns) * grid.cellWidth, above = Math.floor(index / view.columns) * grid.cellHeight
                gliding = glide && view.motion
                rightwards = left >= fromX
                downwards = above >= fromY
                fromX = left; toX = left + grid.cellWidth
                fromY = above; toY = above + grid.cellHeight
            }
            Behavior on fromX { enabled: bead.gliding; NumberAnimation { duration: bead.time * (bead.rightwards ? 1.4 : 0.8); easing.type: Easing.OutCubic } }
            Behavior on toX { enabled: bead.gliding; NumberAnimation { duration: bead.time * (bead.rightwards ? 0.8 : 1.4); easing.type: Easing.OutCubic } }
            Behavior on fromY { enabled: bead.gliding; NumberAnimation { duration: bead.time * (bead.downwards ? 1.4 : 0.8); easing.type: Easing.OutCubic } }
            Behavior on toY { enabled: bead.gliding; NumberAnimation { duration: bead.time * (bead.downwards ? 0.8 : 1.4); easing.type: Easing.OutCubic } }
            Rectangle {
                anchors.fill: parent
                radius: 8
                gradient: Gradient {
                    GradientStop { position: 0; color: view.dark ? Qt.rgba(1, 1, 1, 0.17) : Qt.rgba(1, 1, 1, 0.85) }
                    GradientStop { position: 1; color: view.dark ? Qt.rgba(1, 1, 1, 0.09) : Qt.rgba(1, 1, 1, 0.62) }
                }
                Rectangle { x: 8; y: 1; width: parent.width - 16; height: 1; color: Qt.rgba(1, 1, 1, view.dark ? 0.22 : 0.9) }
            }
        }
    }

    // How far down the list is; it can be dragged
    Item {
        x: view.width - 12; y: 50; width: 12; height: grid.height - 12
        visible: grid.visibleArea.heightRatio < 1
        Rectangle {
            x: 4; width: 4; radius: 2
            y: grid.visibleArea.yPosition * parent.height
            height: grid.visibleArea.heightRatio * parent.height
            color: view.dark ? Qt.rgba(1, 1, 1, drag.containsMouse ? 0.6 : 0.4) : Qt.rgba(0, 0, 0, drag.containsMouse ? 0.45 : 0.28)
        }
        MouseArea {
            id: drag
            anchors.fill: parent
            hoverEnabled: true
            preventStealing: true
            function follow(at) {
                const room = grid.contentHeight - grid.height
                const part = (at / height - grid.visibleArea.heightRatio / 2) / Math.max(0.001, 1 - grid.visibleArea.heightRatio)
                grid.contentY = grid.originY + room * Math.max(0, Math.min(1, part))
            }
            onPressed: mouse => follow(mouse.y)
            onPositionChanged: mouse => { if (pressed) follow(mouse.y) }
        }
    }

    Text {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 120
        visible: view.shown.length === 0 && view.apps.length > 0
        text: "No app called “" + input.text.trim() + "”"
        textFormat: Text.PlainText
        color: view.faint
        font.family: "Inter"; font.pixelSize: 13
    }

    Deck.RightMenu {
        id: menu
        dark: view.dark
        onClosed: input.forceActiveFocus()
        onChosen: (key, app) => key === "help" ? view.help(app) : key === "uninstall" ? view.uninstall(app) : view.open(app)
    }
}
