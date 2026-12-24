import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Window
import org.umfa.welcome

Window {
    id: window
    visible: true
    visibility: Window.FullScreen
    color: "#000000"
    title: "Welcome to Umfa"

    readonly property color accent: "#FFCC00"
    readonly property color ink: "#F1F3F6"
    readonly property color muted: "#9BA3AF"
    readonly property color surface: "#15181E"

    Backend { id: backend }
    Component.onCompleted: backend.start()
    Timer { interval: 500; running: true; repeat: true; onTriggered: backend.poll() }

    component Label_: Text {
        color: window.ink
        font.family: "Inter"
        font.pixelSize: 18
    }

    component Picker: ComboBox {
        id: picker
        width: 420
        height: 52
        enabled: !backend.busy
        font.family: "Inter"
        font.pixelSize: 17
        palette.text: window.ink
        palette.buttonText: window.ink
        palette.button: window.surface
        palette.window: window.surface
        palette.base: window.surface
        palette.highlight: window.accent
        palette.highlightedText: "#14151A"
        palette.light: "#2A2F3A"
        background: Rectangle {
            radius: 12
            color: window.surface
            border.width: picker.activeFocus ? 2 : 1
            border.color: picker.activeFocus ? window.accent : "#2A2F3A"
        }
    }

    component Choice: Button {
        id: choice
        property bool primary: false
        width: 340
        height: 84
        enabled: !backend.busy
        font.family: "Inter"
        font.pixelSize: 24
        font.weight: Font.DemiBold
        contentItem: Text {
            text: choice.text
            font: choice.font
            color: choice.primary ? "#14151A" : window.ink
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: 42
            color: choice.primary ? window.accent : window.surface
            opacity: choice.down ? 0.8 : choice.enabled ? 1 : 0.5
            border.width: choice.activeFocus ? 3 : 0
            border.color: window.ink
        }
    }

    Image {
        source: "file:///usr/share/plymouth/themes/umfa/logo.png"
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.08
        width: 150
        fillMode: Image.PreserveAspectFit
    }

    Label_ {
        text: "Welcome to Umfa"
        font.pixelSize: 40
        font.weight: Font.DemiBold
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.36
    }

    Column {
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.46
        spacing: 16

        Label_ { text: "Language"; color: window.muted; font.pixelSize: 14 }
        Picker {
            model: backend.languages
            onActivated: index => backend.chooseLanguage(index)
        }
        Label_ { text: "Network"; color: window.muted; font.pixelSize: 14 }
        Picker {
            model: backend.networks
            currentIndex: backend.network
            displayText: currentIndex < 0 ? "Not connected" : currentText
            onActivated: index => {
                if (backend.needsPassword(index)) {
                    passwordDialog.index = index
                    passwordDialog.open()
                } else {
                    backend.chooseNetwork(index, "")
                }
            }
        }
    }

    // Button centres sit at 80% of the height, 290 px either side of the middle
    Choice {
        text: "Try Umfa"
        x: window.width / 2 - 290 - width / 2
        y: window.height * 0.8 - height / 2
        onClicked: backend.tryLive()
    }
    Choice {
        text: "Install Umfa"
        primary: true
        focus: true
        x: window.width / 2 + 260 - width / 2
        y: window.height * 0.8 - height / 2
        onClicked: backend.install()
    }

    Label_ {
        text: backend.message
        color: window.muted
        anchors.horizontalCenter: parent.horizontalCenter
        y: window.height * 0.91
    }

    Dialog {
        id: passwordDialog
        property int index: -1
        anchors.centerIn: parent
        modal: true
        title: "Wi-Fi password"
        standardButtons: Dialog.Ok | Dialog.Cancel
        onOpened: { field.text = ""; field.forceActiveFocus() }
        onAccepted: backend.chooseNetwork(index, field.text)
        TextField {
            id: field
            width: 320
            echoMode: TextInput.Password
            onAccepted: passwordDialog.accept()
        }
    }
}
