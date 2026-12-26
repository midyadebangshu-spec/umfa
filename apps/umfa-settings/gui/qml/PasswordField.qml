import QtQuick

// A box for a password, which shows dots
Rectangle {
    id: field
    property alias text: input.text
    property alias input: input
    property string name: ""
    property bool invalid: false
    signal edited()
    signal accepted()
    width: 240
    height: 28
    radius: 8
    color: window.tonal
    border.width: input.activeFocus ? 2 : invalid ? 1 : 0
    border.color: input.activeFocus ? window.muted : window.ink
    TextInput {
        id: input
        anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
        verticalAlignment: TextInput.AlignVCenter
        echoMode: TextInput.Password
        passwordCharacter: "•"
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
        color: window.ink
        selectionColor: window.accent
        selectedTextColor: "#14151A"
        font.family: "Inter"
        font.pixelSize: 13
        clip: true
        activeFocusOnTab: true
        Accessible.name: field.name
        onTextEdited: field.edited()
        onAccepted: field.accepted()
    }
}
