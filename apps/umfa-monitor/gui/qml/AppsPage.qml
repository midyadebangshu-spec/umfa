import QtQuick
import QtQuick.Controls.impl

// What is running, the heaviest first, and a way to end what will not
Item {
    id: page
    property string by: "memory"       // or "cpu" or "name"
    property string words: ""
    property int chosen: -1
    property var picked: null          // the chosen app, as last read
    property var closing: null         // one asked to close, until it has gone
    property bool stubborn: false      // it has not gone: offer to force it
    readonly property real most: Math.max(1, ...(window.reading.apps || []).map(a => a.memory))

    // The rows hold still while the pointer is among them, or they move under the hand
    function sync(reorder) {
        const all = window.reading.apps || []
        const wanted = words.trim().toLowerCase()
        const apps = all.filter(a => wanted === "" || a.name.toLowerCase().includes(wanted) || a.program.toLowerCase().includes(wanted))
        apps.sort((a, b) => by === "name" ? a.name.localeCompare(b.name) : b[by] - a[by] || b.memory - a.memory)
        const here = new Set(apps.map(a => a.pid))
        for (let i = rows.count - 1; i >= 0; i--)
            if (!here.has(rows.get(i).pid)) rows.remove(i)
        const hold = !reorder && over.hovered
        for (let i = 0; i < apps.length; i++) {
            let at = -1
            for (let j = 0; j < rows.count && at < 0; j++)
                if (rows.get(j).pid === apps[i].pid) at = j
            if (at < 0) rows.insert(hold ? rows.count : Math.min(i, rows.count), apps[i])
            else {
                if (!hold && at !== i) { rows.move(at, i, 1); at = i }
                rows.set(at, apps[i])
            }
        }
        picked = all.find(a => a.pid === chosen) || null
        if (closing && !all.some(a => a.pid === closing.pid && a.start === closing.start)) { stubborn = false; closing = null; insist.stop() }
    }
    onByChanged: sync(true)
    onWordsChanged: sync(true)
    onChosenChanged: picked = (window.reading.apps || []).find(a => a.pid === chosen) || null
    Connections { target: window; function onReadingChanged() { if (rows.count === 0 || window.reading.turn % 2 === 0) page.sync(false) } }
    ListModel { id: rows }
    Timer { id: insist; interval: 4000; onTriggered: page.stubborn = page.closing !== null }

    Rectangle {
        id: search
        width: 240
        height: 32
        radius: 16
        color: window.card
        border.width: entry.activeFocus ? 2 : 1
        border.color: entry.activeFocus ? window.muted : window.edge
        IconImage { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 14; sourceSize: Qt.size(14, 14); source: "icons/search.svg"; color: window.muted }
        Txt { x: 32; anchors.verticalCenter: parent.verticalCenter; text: "Search apps"; color: window.muted; visible: entry.text === "" }
        TextInput {
            id: entry
            anchors { fill: parent; leftMargin: 32; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            color: window.ink
            font.family: "Inter"
            font.pixelSize: 13
            clip: true
            activeFocusOnTab: true
            Accessible.name: "Search apps"
            onTextEdited: page.words = text
            Keys.onEscapePressed: { text = ""; page.words = "" }
        }
    }

    Surface {
        anchors { top: search.bottom; topMargin: 10; left: parent.left; right: parent.right; bottom: bar.top; bottomMargin: 10 }

        // The column names; a press sorts by one
        Item {
            id: heads
            width: parent.width
            height: 32
            Head { x: 54; width: 120; by: "name"; text: "Name" }
            Head { anchors.right: parent.right; anchors.rightMargin: 160; width: 90; by: "cpu"; text: "Processor"; flush: true }
            Head { anchors.right: parent.right; anchors.rightMargin: 20; width: 110; by: "memory"; text: "Memory"; flush: true }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: window.line }
        }
        ListView {
            id: list
            anchors { fill: parent; topMargin: 35; bottomMargin: 4; leftMargin: 4; rightMargin: 4 }
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: rows
            activeFocusOnTab: true
            keyNavigationEnabled: true
            move: Transition { NumberAnimation { properties: "y"; duration: 260 * window.motion; easing.type: Easing.OutCubic } }
            displaced: Transition { NumberAnimation { properties: "y"; duration: 260 * window.motion; easing.type: Easing.OutCubic } }
            onCurrentIndexChanged: if (activeFocus && currentIndex >= 0 && currentIndex < rows.count) page.chosen = rows.get(currentIndex).pid
            HoverHandler { id: over }
            delegate: Item {
                id: row
                required property int index
                required property int pid
                required property string name
                required property int processes
                required property real cpu
                required property real memory
                required property string why
                readonly property bool current: page.chosen === pid
                width: list.width
                height: 40
                Accessible.role: Accessible.ListItem
                Accessible.name: name
                Rectangle {
                    anchors { fill: parent; topMargin: 1; bottomMargin: 1 }
                    radius: 9
                    color: row.current ? window.tonal : touch.containsMouse ? (window.night ? "#0DFFFFFF" : "#0A14151A") : "transparent"
                    border.width: row.current ? 1 : 0
                    border.color: window.edge
                }
                Rectangle { x: 2; anchors.verticalCenter: parent.verticalCenter; width: 3; height: 14; radius: 1.5; color: window.accent; visible: row.current }
                Rectangle {
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: 26
                    height: 26
                    radius: 8
                    color: row.current ? window.card : window.tonal
                    Txt { anchors.centerIn: parent; text: row.name.charAt(0).toUpperCase(); font.weight: Font.DemiBold }
                }
                Column {
                    x: 50
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 50 - 280
                    spacing: 0
                    Txt { width: parent.width; text: row.name; font.weight: Font.DemiBold }
                    Txt {
                        width: parent.width
                        visible: text !== ""
                        text: row.why !== "" ? row.why : row.processes > 1 ? row.processes + " processes" : ""
                        color: window.muted
                        font.pixelSize: 12
                    }
                }
                Txt {
                    anchors { right: parent.right; rightMargin: 156; verticalCenter: parent.verticalCenter }
                    text: row.cpu.toFixed(1) + "%"
                    color: row.cpu >= 1 ? window.ink : window.muted
                }
                Column {
                    anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                    spacing: 3
                    Txt { anchors.right: parent.right; text: window.amount(row.memory) }
                    Rectangle {
                        width: 100
                        height: 3
                        radius: 1.5
                        color: window.night ? "#14FFFFFF" : "#1014151A"
                        Rectangle { anchors.right: parent.right; width: Math.max(3, parent.width * row.memory / page.most); height: 3; radius: 1.5; color: window.muted }
                    }
                }
                MouseArea {
                    id: touch
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: { page.chosen = row.pid; list.currentIndex = row.index }
                }
            }
        }
        Txt { anchors.centerIn: list; visible: rows.count === 0 && page.words !== ""; text: "No app by that name. Try another word."; color: window.muted }
    }

    Item {
        id: bar
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 28
        Txt {
            anchors { left: parent.left; leftMargin: 4; verticalCenter: parent.verticalCenter; right: actions.left; rightMargin: 16 }
            color: window.muted
            font.pixelSize: 13
            text: page.stubborn ? page.closing.name + " has not closed. It may be waiting for you to save."
                : !page.picked ? "Choose an app to end it."
                : page.picked.why !== "" ? page.picked.name + ": " + page.picked.why.charAt(0).toLowerCase() + page.picked.why.slice(1) + "."
                : page.picked.name + " is chosen."
        }
        Row {
            id: actions
            anchors.right: parent.right
            spacing: 10
            Pill { visible: page.stubborn; text: "Force quit"; onClicked: { confirm.force = true; confirm.ask(page.closing) } }
            Pill { text: "End app"; enabled: !!page.picked && page.picked.why === ""; onClicked: { confirm.force = false; confirm.ask(page.picked) } }
        }
    }

    // Nothing is ended without a second yes
    Item {
        id: confirm
        property var app: null
        property bool force: false
        function ask(which) { app = which; keep.forceActiveFocus() }
        parent: window.contentItem
        anchors.fill: parent
        visible: app !== null
        z: 10
        Rectangle { anchors.fill: parent; color: "#8C000000" }
        MouseArea { anchors.fill: parent; hoverEnabled: true; onClicked: confirm.app = null }
        Surface {
            anchors.centerIn: parent
            width: 340
            height: asking.height + 82
            Keys.onEscapePressed: confirm.app = null
            MouseArea { anchors.fill: parent }
            Column {
                id: asking
                x: 20
                y: 18
                width: parent.width - 40
                spacing: 6
                Txt { width: parent.width; text: confirm.app ? (confirm.force ? "Force " : "End ") + confirm.app.name + (confirm.force ? " to quit?" : "?") : ""; font.pixelSize: 17; font.weight: Font.DemiBold }
                Txt {
                    width: parent.width
                    wrapMode: Text.Wrap
                    color: window.muted
                    text: confirm.force ? "It is stopped at once. Anything not saved in it is lost." : "It is asked to close. Anything not saved in it may be lost."
                }
            }
            Row {
                anchors { right: parent.right; bottom: parent.bottom; margins: 16 }
                spacing: 8
                Pill { id: keep; text: "Keep open"; onClicked: confirm.app = null }
                Pill {
                    text: confirm.force ? "Force quit" : "End app"
                    color: "#C93C42"
                    lettering: "#FFFFFF"
                    onClicked: {
                        backend.endApp(confirm.app.pid, confirm.app.start, confirm.force)
                        page.closing = confirm.force ? null : confirm.app
                        page.stubborn = false
                        if (!confirm.force) insist.restart()
                        confirm.app = null
                    }
                }
            }
        }
    }

    component Head: Txt {
        property string by: ""
        property bool flush: false
        anchors.verticalCenter: parent.verticalCenter
        horizontalAlignment: flush ? Text.AlignRight : Text.AlignLeft
        color: page.by === by ? window.ink : window.muted
        font.pixelSize: 12
        font.weight: page.by === by ? Font.DemiBold : Font.Normal
        activeFocusOnTab: true
        font.underline: activeFocus
        Accessible.role: Accessible.Button
        Accessible.name: "Sort by " + text
        Keys.onReturnPressed: page.by = by
        MouseArea { anchors.fill: parent; anchors.margins: -10; cursorShape: Qt.PointingHandCursor; onClicked: page.by = parent.by }
    }
}
