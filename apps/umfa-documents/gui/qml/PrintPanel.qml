import QtQuick

// Which printer, how many, which pages, one side or two
Rectangle {
    id: panel
    color: "#99000000"
    property var names: []
    property string printer: ""
    property int copies: 1
    property string which: "all"
    property bool bothSides: false
    function prepare(list) {
        names = list.all
        if (names.indexOf(printer) < 0) printer = list.usual || names[0] || ""
    }
    function send() {
        const pages = which === "this" ? String(window.page + 1) : which === "some" ? range.text : ""
        if (which === "some" && range.text.trim() === "") { range.forceActiveFocus(); return }
        window.printFile(printer, copies, pages, bothSides)
        visible = false
    }
    MouseArea { anchors.fill: parent; onWheel: event => event.accepted = true }
    Keys.onEscapePressed: visible = false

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
            Txt { text: "Print"; font.pixelSize: 22; font.weight: Font.DemiBold }
            Txt { visible: panel.names.length === 0; width: parent.width; wrapMode: Text.WordWrap; color: window.muted; text: "No printer is set up. Add one in Settings, then try again." }
            Column {
                width: parent.width
                Repeater {
                    model: panel.names
                    Rectangle {
                        id: row
                        required property string modelData
                        width: parent.width
                        height: 34
                        radius: 10
                        color: panel.printer === modelData ? window.tonal : "transparent"
                        border.width: activeFocus ? 2 : 0
                        border.color: window.ink
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: modelData
                        Accessible.checked: panel.printer === modelData
                        Keys.onSpacePressed: panel.printer = modelData
                        Txt { x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter; text: row.modelData.replace(/_/g, " ") }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: panel.printer = row.modelData }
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
            Segmented { width: parent.width; options: [["all", "All pages"], ["this", "This page"], ["some", "Some"]]; current: panel.which; onChosen: value => panel.which = value }
            Rectangle {
                visible: panel.which === "some"
                width: parent.width; height: 30; radius: 8
                color: window.tonal
                TextInput {
                    id: range
                    anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                    verticalAlignment: TextInput.AlignVCenter
                    color: window.ink
                    font.family: "Inter"; font.pixelSize: 13
                    clip: true
                    activeFocusOnTab: true
                    Accessible.name: "Pages"
                    onAccepted: panel.send()
                    Txt { anchors.verticalCenter: parent.verticalCenter; text: "For example 1-3,5"; color: window.muted; visible: range.text === "" }
                }
            }
            Item {
                width: parent.width; height: 24
                Txt { anchors.verticalCenter: parent.verticalCenter; text: "Print on both sides" }
                Toggle { anchors.right: parent.right; Accessible.name: "Print on both sides"; on: panel.bothSides; onFlipped: on => panel.bothSides = on }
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
