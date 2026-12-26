import QtQuick

// Which printer, and how many
Rectangle {
    id: panel
    color: "#99000000"
    property var names: []
    property string printer: ""
    property int copies: 1
    function prepare(list) {
        names = list.all
        if (names.indexOf(printer) < 0) printer = list.usual || names[0] || ""
    }
    function send() {
        app.printPhoto(printer, copies)
        visible = false
    }
    MouseArea { anchors.fill: parent; onWheel: event => event.accepted = true }
    Keys.onEscapePressed: visible = false

    Rectangle {
        anchors.centerIn: parent
        width: 400
        height: column.height + 40
        radius: 16
        color: app.card
        MouseArea { anchors.fill: parent }
        Column {
            id: column
            x: 20; y: 20
            width: parent.width - 40
            spacing: 14
            Txt { text: "Print"; font.pixelSize: 22; font.weight: Font.DemiBold }
            Txt { visible: panel.names.length === 0; width: parent.width; wrapMode: Text.WordWrap; color: app.muted; text: "No printer is set up. Add one in Settings, then try again." }
            Column {
                width: parent.width
                Repeater {
                    model: panel.names
                    Rectangle {
                        id: choice
                        required property string modelData
                        width: parent.width
                        height: 34
                        radius: 10
                        color: panel.printer === modelData ? app.tonal : "transparent"
                        border.width: activeFocus ? 2 : 0
                        border.color: app.ink
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: modelData
                        Accessible.checked: panel.printer === modelData
                        Keys.onSpacePressed: panel.printer = modelData
                        Txt { x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter; text: choice.modelData.replace(/_/g, " ") }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: panel.printer = choice.modelData }
                    }
                }
            }
            Item {
                width: parent.width; height: 32
                Txt { anchors.verticalCenter: parent.verticalCenter; text: "Copies" }
                Row {
                    anchors.right: parent.right
                    spacing: 8
                    Tool { icon: "minus"; name: "Fewer"; enabled: panel.copies > 1; onClicked: panel.copies-- }
                    Txt { width: 24; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignHCenter; text: panel.copies }
                    Tool { icon: "plus"; name: "More"; enabled: panel.copies < 99; onClicked: panel.copies++ }
                }
            }
            Row {
                anchors.right: parent.right
                spacing: 8
                Button { text: "Cancel"; onClicked: panel.visible = false }
                Button { text: "Print"; main: true; enabled: panel.printer !== "" && panel.names.length > 0; onClicked: panel.send() }
            }
        }
    }
}
