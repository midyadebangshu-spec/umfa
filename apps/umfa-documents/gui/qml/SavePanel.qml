import QtQuick

// Where the marks go. The original is never written over without this being
// asked
Rectangle {
    id: panel
    color: "#99000000"
    /// What is waiting to be done once this is settled
    property var after: null
    function ask(then) { after = then || null; visible = true; forceActiveFocus() }
    function close() { visible = false }
    function cancel() { visible = false; after = null }
    MouseArea { anchors.fill: parent; onWheel: event => event.accepted = true }
    Keys.onEscapePressed: cancel()

    Rectangle {
        anchors.centerIn: parent
        width: 500
        height: column.height + 40
        radius: 16
        color: window.card
        border.color: window.edge
        MouseArea { anchors.fill: parent }
        Column {
            id: column
            x: 20; y: 20
            width: parent.width - 40
            spacing: 12
            Txt { text: window.reading.form ? "Save your changes?" : "Save your marks?"; font.pixelSize: 22; font.weight: Font.DemiBold }
            Txt {
                width: parent.width
                wrapMode: Text.WordWrap
                color: window.muted
                text: window.reading.askWhere ? "A copy keeps the original as it is." : "They are not yet in " + (window.reading.name || "the file") + "."
            }
            Item {
                width: parent.width
                height: 30
                // Apart from the others: it is the one that loses work
                Button {
                    visible: panel.after !== null
                    text: "Don't save"
                    onClicked: { const then = panel.after; panel.cancel(); then() }
                }
                Row {
                    anchors.right: parent.right
                    spacing: 8
                    Button { text: "Cancel"; onClicked: panel.cancel() }
                    Button { visible: window.reading.askWhere === true; text: "Replace the original"; onClicked: { panel.close(); window.write(true) } }
                    Button {
                        text: window.reading.askWhere ? "Save a copy" : "Save"
                        main: true
                        onClicked: { panel.close(); window.write(!window.reading.askWhere) }
                    }
                }
            }
        }
    }
}
