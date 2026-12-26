import QtQuick

// The dates on the drive, what one of them holds, and bringing it back
Item {
    id: page
    // Each look at the drives brings the whole state again. Through a string, a
    // list is rebuilt only when what it shows changes, and so keeps its place
    readonly property string dated: JSON.stringify(window.reading.dates || [])
    readonly property var dates: JSON.parse(dated)
    readonly property var open: window.reading.open || null
    readonly property string listed: JSON.stringify(open ? open.files : [])
    readonly property var files: JSON.parse(listed)
    readonly property string folder: open ? open.folder : ""
    readonly property int index: open ? open.index : -1
    readonly property bool idle: window.working === ""
    readonly property bool restoring: window.working === "restore"

    function inside(name) { return folder ? folder + "/" + name : name }
    function up() { window.browse(index, folder.indexOf("/") < 0 ? "" : folder.slice(0, folder.lastIndexOf("/"))) }

    Button { id: back; text: "Back"; enabled: !page.restoring; onClicked: window.home() }

    Panel {
        y: 42
        width: 200
        Item {
            width: parent.width
            height: Math.min(page.height - 42, page.dates.length * 36 + 12)
            ListView {
                anchors { fill: parent; margins: 6 }
                clip: true
                model: page.dates
                boundsBehavior: Flickable.StopAtBounds
                delegate: Rectangle {
                    id: date
                    required property string modelData
                    required property int index
                    width: ListView.view.width
                    height: 36
                    radius: 10
                    color: page.index === index ? window.tonal : "transparent"
                    border.width: activeFocus ? 2 : 0
                    border.color: window.ink
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: window.when(modelData)
                    function pick() { if (page.idle) window.browse(index, "") }
                    Keys.onReturnPressed: pick()
                    Keys.onSpacePressed: pick()
                    Txt { x: 10; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 20; text: window.when(date.modelData); font.weight: page.index === date.index ? Font.DemiBold : Font.Normal }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: date.pick() }
                }
            }
        }
    }

    Rectangle {
        x: 212
        y: 0
        width: parent.width - x
        height: parent.height - (page.restoring ? 78 : 0)
        radius: 14
        color: window.card
        border.color: window.edge

        Item {
            id: top
            width: parent.width
            height: 52
            Button { id: upper; x: 12; anchors.verticalCenter: parent.verticalCenter; text: "Up"; implicitWidth: 56; visible: page.folder !== ""; enabled: page.idle; onClicked: page.up() }
            Txt {
                anchors { left: parent.left; leftMargin: page.folder ? 80 : 16; right: all.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: page.folder ? "Home › " + page.folder.split("/").join(" › ") : "Home"
                font.weight: Font.DemiBold
                elide: Text.ElideMiddle
            }
            Button {
                id: all
                anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: page.folder ? "Bring back this folder" : "Bring back everything"
                main: true
                enabled: page.idle && !!page.open
                onClicked: window.bringBack(page.folder)
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: window.line }
        }
        ListView {
            id: list
            anchors { top: top.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; margins: 6 }
            clip: true
            model: page.files
            boundsBehavior: Flickable.StopAtBounds
            delegate: Item {
                id: entry
                required property var modelData
                required property int index
                width: list.width
                height: 40
                activeFocusOnTab: true
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData.name
                function enter() { if (modelData.folder && page.idle) window.browse(page.index, page.inside(modelData.name)) }
                Keys.onReturnPressed: enter()
                HoverHandler { id: hover }
                Rectangle { anchors.fill: parent; radius: 10; color: !hover.hovered ? "transparent" : window.night ? "#0BFFFFFF" : "#0814151A"; border.width: entry.activeFocus ? 2 : 0; border.color: window.ink }
                MouseArea { anchors.fill: parent; cursorShape: entry.modelData.folder ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: entry.enter() }
                Txt { x: 12; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 260; text: entry.modelData.name + (entry.modelData.folder ? "  ›" : ""); font.weight: entry.modelData.folder ? Font.DemiBold : Font.Normal }
                Txt { anchors { right: parent.right; rightMargin: 130; verticalCenter: parent.verticalCenter } text: entry.modelData.size; color: window.muted; font.pixelSize: 12 }
                Button {
                    anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    text: "Bring back"
                    // Shown where one is looking, and reached by Tab
                    opacity: hover.hovered || entry.activeFocus || activeFocus ? (enabled ? 1 : 0.4) : 0
                    enabled: page.idle
                    onClicked: window.bringBack(page.inside(entry.modelData.name))
                }
            }
        }
        Txt {
            anchors.centerIn: parent
            visible: list.count === 0
            color: window.muted
            text: window.working === "open" ? "Opening…" : !page.open ? "Choose a date" : "This folder is empty"
        }
    }

    Bar { visible: page.restoring; x: 212; anchors.bottom: parent.bottom; width: parent.width - 212; title: "Bringing back" }
}
