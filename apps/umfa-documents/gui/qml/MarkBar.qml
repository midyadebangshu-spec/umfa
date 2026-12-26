import QtQuick

// The pens: what to mark with, its colour, undo and save
Rectangle {
    id: bar
    color: window.card
    readonly property var tools: [["highlight", "Highlight"], ["underline", "Underline"], ["strike", "Strike through"], ["note", "Note"], ["draw", "Draw"], ["erase", "Erase a mark"]]
    readonly property var colours: [["#FFD600", "Yellow"], ["#3FB950", "Green"], ["#3D8BFD", "Blue"], ["#E5484D", "Red"]]
    Row {
        anchors.centerIn: parent
        spacing: 4
        Repeater {
            model: bar.tools
            Tool {
                required property var modelData
                icon: modelData[0]
                name: modelData[1]
                lit: window.tool === modelData[0]
                onClicked: window.pick(modelData[0])
            }
        }
        Item { width: 16; height: 1 }
        Repeater {
            model: bar.colours
            Item {
                id: dot
                required property var modelData
                readonly property bool here: window.paint === modelData[0]
                width: 28
                height: 32
                enabled: window.tool !== "erase" && window.tool !== ""
                opacity: enabled ? 1 : 0.35
                activeFocusOnTab: enabled
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData[1]
                Accessible.checked: here
                Keys.onSpacePressed: window.colour(modelData[0])
                Rectangle {
                    anchors.centerIn: parent
                    width: 24; height: 24; radius: 12
                    color: "transparent"
                    border.width: dot.here || dot.activeFocus ? 2 : 0
                    border.color: window.ink
                }
                Rectangle { anchors.centerIn: parent; width: 16; height: 16; radius: 8; color: dot.modelData[0] }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.colour(dot.modelData[0]) }
            }
        }
        Item { width: 16; height: 1 }
        Tool { icon: "undo"; name: "Undo"; enabled: window.unsaved; onClicked: window.undo() }
        Item { width: 8; height: 1 }
        Button { anchors.verticalCenter: parent.verticalCenter; text: "Save"; main: true; enabled: window.unsaved; onClicked: window.save() }
    }
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: window.line }
}
