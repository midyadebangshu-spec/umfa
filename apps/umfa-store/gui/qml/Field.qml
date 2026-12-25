import QtQuick

Rectangle {
    id: box
    property alias text: entry.text
    property string label: ""
    property string hint: ""
    signal accepted()
    implicitHeight: 38
    radius: 10
    color: window.paper
    border.width: entry.activeFocus ? 2 : 1
    border.color: entry.activeFocus ? window.muted : window.line
    Txt { x: 14; width: parent.width - 28; anchors.verticalCenter: parent.verticalCenter; text: box.hint; color: window.muted; visible: entry.text === "" }
    TextInput {
        id: entry
        anchors { fill: parent; leftMargin: 14; rightMargin: 14 }
        verticalAlignment: TextInput.AlignVCenter
        color: window.ink
        selectionColor: "#FFCC00"
        selectedTextColor: "#14151A"
        font.family: "Inter"
        font.pixelSize: 14
        clip: true
        activeFocusOnTab: true
        Accessible.name: box.label
        onAccepted: box.accepted()
    }
}
