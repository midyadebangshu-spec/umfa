import QtQuick

// What to copy: a person's kinds are ticked to begin with, other drives' folders
// are not, since they can be very large
Item {
    id: page

    // Rebuilt only when what was found changes, so ticks stay
    readonly property string listed: JSON.stringify(window.reading.parts || [])
    readonly property var parts: JSON.parse(listed)
    property var ticks: ({})
    onListedChanged: ticks = ({})

    function ticked(part) { return ticks[part.id] !== undefined ? ticks[part.id] : part.ticked }
    function flip(part) {
        const next = Object.assign({}, ticks)
        next[part.id] = !ticked(part)
        ticks = next
    }

    readonly property var chosen: parts.filter(p => ticks && ticked(p))
    readonly property real total: chosen.reduce((sum, p) => sum + p.bytes, 0)
    readonly property real free: window.reading.free || 0
    readonly property bool fits: total < free

    // The person's own first, then their browsers, then each other drive
    readonly property var groups: {
        const found = []
        for (const part of parts) {
            let group = found.find(g => g.title === part.group)
            if (!group) found.push(group = { title: part.group, rows: [] })
            group.rows.push(part)
        }
        return found
    }

    Flickable {
        id: list
        anchors { fill: parent; bottomMargin: 52 }
        contentHeight: column.height
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column
            width: Math.min(list.width, 600)
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 8

            Repeater {
                model: page.groups
                Column {
                    id: group
                    required property var modelData
                    width: column.width
                    spacing: 8
                    Txt { x: 4; visible: group.modelData.title !== ""; topPadding: 6; text: group.modelData.title; font.weight: Font.DemiBold }
                    Panel {
                        width: parent.width
                        Repeater {
                            model: group.modelData.rows
                            Item {
                                id: row
                                required property var modelData
                                required property int index
                                width: parent.width
                                height: 40
                                activeFocusOnTab: true
                                Accessible.role: Accessible.CheckBox
                                Accessible.name: modelData.name
                                Accessible.checked: box.on
                                Keys.onSpacePressed: page.flip(modelData)
                                Keys.onReturnPressed: page.flip(modelData)
                                // Keeps the row the keyboard is on in sight
                                onActiveFocusChanged: if (activeFocus) {
                                    const at = row.mapToItem(column, 0, 0).y
                                    list.contentY = Math.max(Math.min(list.contentY, at), at + height - list.height)
                                }
                                Rectangle { x: 14; width: parent.width - 28; height: 1; color: window.line; visible: row.index > 0 }
                                Rectangle { anchors { fill: parent; margins: 3 } radius: 9; color: "transparent"; border.width: row.activeFocus ? 2 : 0; border.color: window.ink }
                                Tick { id: box; x: 18; anchors.verticalCenter: parent.verticalCenter; on: !!page.ticks && page.ticked(row.modelData) }
                                Txt { x: 48; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 260; text: row.modelData.name }
                                Txt { anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } text: row.modelData.about; color: window.muted; font.pixelSize: 12 }
                                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: page.flip(row.modelData) }
                            }
                        }
                    }
                }
            }
        }
    }

    Item {
        width: Math.min(parent.width, 600)
        height: 32
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
        Button { id: previous; text: "Back"; enabled: window.working === ""; onClicked: window.back() }
        Txt {
            anchors { left: previous.right; leftMargin: 16; right: go.left; rightMargin: 16; verticalCenter: parent.verticalCenter }
            font.pixelSize: 12
            color: page.fits ? window.muted : window.ink
            font.weight: page.fits ? Font.Normal : Font.DemiBold
            text: page.fits ? window.size(page.total) + " ticked, " + window.size(page.free) + " free"
                : window.size(page.total) + " ticked: more than the " + window.size(page.free) + " free"
        }
        Button { id: go; anchors.right: parent.right; text: "Copy"; main: true; enabled: page.chosen.length > 0 && page.fits && window.working === ""; onClicked: window.copyTicked(page.chosen.map(p => p.id)) }
    }
}
