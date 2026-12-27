// A right click's menu, inside whatever box it was clicked in. Plain QtQuick, so
// that the previews run the same code as Plasma. It fills its parent and shows
// nothing until opened.
import QtQuick

Item {
    id: menu
    property bool dark: true
    property var entries: []        // [key, label]
    // What was right-clicked, handed back with the choice
    property var subject: null
    signal chosen(string key, var subject)
    signal closed()

    anchors.fill: parent
    visible: false
    z: 100

    // At the pointer, moved back inside when there is no room
    function open(item, x, y, entries, subject) {
        const at = item.mapToItem(menu, x, y)
        menu.entries = entries
        menu.subject = subject === undefined ? null : subject
        card.x = Math.max(4, Math.min(menu.width - card.width - 4, at.x))
        card.y = Math.max(4, Math.min(menu.height - card.height - 4, at.y))
        rows.current = -1
        visible = true
        card.forceActiveFocus()
    }
    function close() {
        if (!visible) return
        visible = false
        closed()
    }
    function choose(at) {
        if (at < 0 || at >= entries.length) return
        const key = entries[at][0], about = subject
        close()
        chosen(key, about)
    }

    // A click anywhere else only closes it
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; hoverEnabled: true; onPressed: menu.close(); onWheel: wheel => menu.close() }

    Rectangle {
        id: card
        width: 184
        height: menu.entries.length * 30 + 10
        radius: 10
        // Nearly solid: words over glass over a picture are hard to read
        color: menu.dark ? "#FA1B1E26" : "#FCFFFFFF"
        border.width: 1
        border.color: menu.dark ? "#2EFFFFFF" : "#2614151A"
        Keys.onUpPressed: rows.current = rows.current <= 0 ? menu.entries.length - 1 : rows.current - 1
        Keys.onDownPressed: rows.current = (rows.current + 1) % menu.entries.length
        Keys.onReturnPressed: menu.choose(rows.current)
        Keys.onEnterPressed: menu.choose(rows.current)
        Keys.onEscapePressed: menu.close()

        Column {
            id: rows
            property int current: -1
            x: 5; y: 5; width: parent.width - 10
            Repeater {
                model: menu.entries
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    width: rows.width
                    height: 30
                    radius: 6
                    color: rows.current === index ? (menu.dark ? "#24FFFFFF" : "#1214151A") : "transparent"
                    Accessible.role: Accessible.MenuItem
                    Accessible.name: modelData[1]
                    Text {
                        x: 10
                        anchors.verticalCenter: parent.verticalCenter
                        text: parent.modelData[1]
                        // What cannot be taken back reads as a warning
                        color: parent.modelData[0] === "uninstall" ? (menu.dark ? "#FF8A8A" : "#C62828") : menu.dark ? "#F1F3F6" : "#14151A"
                        font.family: "Inter"
                        font.pixelSize: 13
                    }
                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        onEntered: rows.current = parent.index
                        onClicked: menu.choose(parent.index)
                    }
                }
            }
        }
    }
}
