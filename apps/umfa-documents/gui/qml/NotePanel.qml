import QtQuick

// A note's words, new or already on the page
Rectangle {
    id: panel
    color: "#99000000"
    property int page: 0
    property int number: -1
    property real atX: 0
    property real atY: 0
    function ask(onPage, x, y) { page = onPage; number = -1; atX = x; atY = y; show("") }
    function edit(onPage, mark) { page = onPage; number = mark.number; show(mark.words) }
    function show(words) {
        body.text = words
        visible = true
        body.forceActiveFocus()
        body.cursorPosition = body.length
    }
    function keep() {
        const words = body.text.trim()
        visible = false
        if (number >= 0) window.reword(page, number, words)
        else if (words !== "") window.addNote(page, atX, atY, words)
    }
    MouseArea { anchors.fill: parent; onWheel: event => event.accepted = true }

    Rectangle {
        anchors.centerIn: parent
        width: 420
        height: column.height + 40
        radius: 16
        color: window.card
        border.color: window.edge
        MouseArea { anchors.fill: parent }
        Column {
            id: column
            x: 20; y: 20
            width: parent.width - 40
            spacing: 14
            Txt { text: "Note"; font.pixelSize: 22; font.weight: Font.DemiBold }
            Rectangle {
                width: parent.width
                height: 132
                radius: 10
                color: window.tonal
                Flickable {
                    id: scroll
                    anchors { fill: parent; margins: 10 }
                    contentHeight: body.height
                    clip: true
                    function follow(r) {
                        if (r.y < contentY) contentY = r.y
                        else if (r.y + r.height > contentY + height) contentY = r.y + r.height - height
                    }
                    TextEdit {
                        id: body
                        width: scroll.width
                        height: Math.max(implicitHeight, scroll.height)
                        wrapMode: TextEdit.Wrap
                        textFormat: TextEdit.PlainText
                        color: window.ink
                        font.family: "Inter"; font.pixelSize: 13
                        selectByMouse: true
                        activeFocusOnTab: true
                        Accessible.name: "Note"
                        onCursorRectangleChanged: scroll.follow(cursorRectangle)
                        Keys.onEscapePressed: panel.visible = false
                        Keys.onPressed: event => {
                            if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                                event.accepted = true
                                panel.keep()
                            }
                        }
                    }
                }
            }
            Item {
                width: parent.width
                height: 30
                Button { visible: panel.number >= 0; text: "Delete"; onClicked: { panel.visible = false; window.erase(panel.page, panel.number) } }
                Row {
                    anchors.right: parent.right
                    spacing: 8
                    Button { text: "Cancel"; onClicked: panel.visible = false }
                    Button { text: "Keep note"; main: true; enabled: panel.number >= 0 || body.text.trim() !== ""; onClicked: panel.keep() }
                }
            }
        }
    }
}
