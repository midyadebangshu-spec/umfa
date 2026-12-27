import QtQuick

// What could go from the disk. Only what is ticked goes, after asking once more
Item {
    id: page
    property var found: ({})
    property bool busy: false
    signal asked(string what)

    // What the person ticked or unticked; the rest is as offered
    property var chosen: ({})
    function ticked(item) { return chosen[item.key] === undefined ? item.ticked : chosen[item.key] }
    function toggle(item) {
        const next = Object.assign({}, chosen)
        next[item.key] = !ticked(item)
        chosen = next
    }
    // What goes is forgotten, so it is never ticked already if it comes back; the rest stays as the person left it
    function remove() {
        const keys = picked.map(item => item.key), next = Object.assign({}, chosen)
        keys.forEach(key => delete next[key])
        view = "list"
        asked("free:" + keys.join(","))
        chosen = next
    }
    readonly property var items: found.items || []
    readonly property var picked: items.filter(item => chosen[item.key] === undefined ? item.ticked : chosen[item.key])
    readonly property real back: picked.reduce((sum, item) => sum + item.bytes, 0)
    property string view: "list"        // "list", "sure" or "biggest"
    onVisibleChanged: view = "list"

    Txt { visible: !page.found.checked; anchors.centerIn: parent; text: "Measuring…"; color: window.muted }

    Item {
        anchors.fill: parent
        visible: !!page.found.checked
        Txt { width: parent.width - 130; text: page.view === "biggest" ? "Your biggest files" : page.found.title || ""; font.pixelSize: 22; font.weight: Font.DemiBold; wrapMode: Text.NoWrap; elide: Text.ElideRight }
        Button { anchors.right: parent.right; visible: page.view !== "biggest"; label: "Check again"; enabled: !page.busy; onChosen: page.asked("check:space") }
        Txt { y: 34; text: page.view === "biggest" ? "Hidden folders are left out. Nothing is removed from here." : page.found.head || ""; color: window.muted }

        Item {
            anchors.fill: parent
            visible: page.view !== "biggest"
            Item {
                id: bar
                y: 68; width: parent.width; height: 38
                readonly property real total: Math.max(1, page.found.total || 1)
                readonly property real used: width * (total - (page.found.free || 0)) / total
                readonly property real gone: Math.min(used, width * page.back / total)
                Rectangle { width: parent.width; height: 10; radius: 3; color: window.tonal }
                Rectangle { width: bar.used; height: 10; radius: 3; color: window.muted }
                Rectangle { x: bar.used - bar.gone; width: bar.gone; height: 10; color: window.accent }
                Row {
                    y: 20; spacing: 20
                    Repeater {
                        model: [["used", "In use"], ["free", "Free"]].concat(page.back > 0 ? [["back", "You would get back " + window.amount(page.back)]] : [])
                        delegate: Row {
                            id: key
                            required property var modelData
                            spacing: 6
                            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 2
                                        color: key.modelData[0] === "used" ? window.muted : key.modelData[0] === "back" ? window.accent : window.tonal }
                            Txt { text: key.modelData[1]; font.pixelSize: 12; color: window.muted }
                        }
                    }
                }
            }
            Panel {
                id: list
                y: 130; width: parent.width; height: Math.max(1, page.items.length) * 44 + 2
                Txt { visible: page.items.length === 0; anchors.centerIn: parent; text: "There is nothing here that could go."; color: window.muted }
                Column {
                    y: 1; width: parent.width
                    Repeater {
                        model: page.items
                        delegate: Item {
                            id: row
                            required property var modelData
                            required property int index
                            readonly property bool on: page.chosen[modelData.key] === undefined ? modelData.ticked : page.chosen[modelData.key]
                            width: parent.width; height: 44
                            activeFocusOnTab: true
                            Keys.onSpacePressed: page.toggle(modelData)
                            Rectangle { visible: row.index > 0; x: 1; width: parent.width - 2; height: 1; color: window.line }
                            Rectangle {
                                x: 14; anchors.verticalCenter: parent.verticalCenter; width: 18; height: 18; radius: 4
                                color: row.on ? window.accent : "transparent"
                                border.width: row.activeFocus ? 2 : row.on ? 0 : 2
                                border.color: row.activeFocus ? window.ink : window.muted
                                Glyph { visible: row.on; anchors.centerIn: parent; pic: "tick"; color: "#14151A" }
                            }
                            Txt { x: 44; y: 5; text: row.modelData.name; font.weight: Font.DemiBold }
                            Txt { x: 44; y: 23; width: parent.width - 44 - 100; text: row.modelData.about; font.pixelSize: 12; color: window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Txt { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; text: window.amount(row.modelData.bytes) }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: page.toggle(row.modelData) }
                        }
                    }
                }
            }
            Row {
                id: buttons
                y: list.y + list.height + 14; spacing: 8
                Button { label: page.back > 0 ? "Free up " + window.amount(page.back) : "Free up space"; main: true; enabled: page.picked.length > 0 && !page.busy; onChosen: page.view = "sure" }
                Button { label: "Show my biggest files"; enabled: !page.busy; onChosen: { page.view = "biggest"; page.asked("biggest") } }
            }
            Txt { y: buttons.y + 42; text: page.busy ? "One moment…" : page.found.note || "What is removed here cannot be brought back."; font.pixelSize: 12; color: window.muted }
        }

        // Asked once more, as there is no taking it back
        Item {
            anchors.fill: parent
            visible: page.view === "sure"
            Rectangle { anchors.fill: parent; anchors.margins: -32; color: window.paper; opacity: 0.85 }
            MouseArea { anchors.fill: parent; anchors.margins: -32 }
            Rectangle {
                anchors.centerIn: parent; width: 440; height: sure.height + 44; radius: 8; color: window.card; border.color: window.line
                Column {
                    id: sure
                    x: 22; y: 22; width: parent.width - 44; spacing: 10
                    Txt { text: "Remove these for good?"; font.pixelSize: 16; font.weight: Font.DemiBold }
                    Repeater {
                        model: page.picked
                        delegate: Item {
                            id: line
                            required property var modelData
                            width: sure.width; height: 18
                            Txt { text: line.modelData.name }
                            Txt { anchors.right: parent.right; text: window.amount(line.modelData.bytes); color: window.muted }
                        }
                    }
                    Txt { width: parent.width; text: "They cannot be brought back."; font.pixelSize: 12; color: window.muted }
                    Row {
                        spacing: 10; topPadding: 6
                        Button {
                            label: "Remove"; main: true; enabled: !page.busy
                            onChosen: page.remove()
                        }
                        Button { label: "Cancel"; onChosen: page.view = "list" }
                    }
                }
            }
        }

        Item {
            anchors.fill: parent
            visible: page.view === "biggest"
            Panel {
                id: files
                y: 68; width: parent.width; height: Math.max(1, (page.found.biggest || []).length) * 44 + 2
                Txt { visible: (page.found.biggest || []).length === 0; anchors.centerIn: parent; text: page.busy ? "Looking…" : "No files found."; color: window.muted }
                Column {
                    y: 1; width: parent.width
                    Repeater {
                        model: page.found.biggest || []
                        delegate: Item {
                            id: file
                            required property var modelData
                            required property int index
                            width: parent.width; height: 44
                            Rectangle { visible: file.index > 0; x: 1; width: parent.width - 2; height: 1; color: window.line }
                            Txt { x: 14; y: 5; width: parent.width - 220; text: file.modelData.name; font.weight: Font.DemiBold; wrapMode: Text.NoWrap; elide: Text.ElideMiddle }
                            Txt { x: 14; y: 23; text: "In " + file.modelData.folder; font.pixelSize: 12; color: window.muted }
                            Txt { anchors.right: parent.right; anchors.rightMargin: 100; anchors.verticalCenter: parent.verticalCenter; text: window.amount(file.modelData.bytes) }
                            Button { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; label: "Show"; onChosen: page.asked("show:" + file.modelData.path) }
                        }
                    }
                }
            }
            Button { y: files.y + files.height + 16; label: "Back"; onChosen: page.view = "list" }
        }
    }
}
