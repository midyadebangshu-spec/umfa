import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Window
import org.umfa.welcome

// One centred column: every control shares its left and right edge.
// Spacing is on an 8 px grid; type is 28 / 16 / 14 px in two weights.
Window {
    id: window
    visible: true
    visibility: Window.FullScreen
    color: "#000000"
    title: "Welcome to Umfa"

    readonly property color accent: "#FFCC00"
    readonly property color accentInk: "#14151A"
    readonly property color ink: "#F1F3F6"
    readonly property color muted: "#9BA3AF"
    readonly property color surface: "#15181E"
    readonly property color raised: "#1E222A"
    readonly property color edge: "#2A2F3A"
    readonly property int column: 360
    readonly property int control: 44

    Backend { id: backend }
    Component.onCompleted: backend.start()
    Timer { interval: 500; running: true; repeat: true; onTriggered: backend.poll() }

    component Caption: Text {
        color: window.muted
        font.pixelSize: 14
    }

    component Surface: Rectangle {
        radius: 8
        color: window.surface
        border.width: 1
        border.color: window.edge
    }

    // Shown only for keyboard focus, outside the control so it reads on any fill
    component FocusRing: Rectangle {
        anchors.fill: parent
        anchors.margins: -4
        radius: 12
        color: "transparent"
        border.width: 2
        border.color: window.accent
    }

    component Picker: ComboBox {
        id: picker
        width: window.column
        height: window.control
        enabled: !backend.busy
        font.pixelSize: 16
        leftPadding: 4
        palette.text: window.ink
        palette.buttonText: window.ink
        palette.window: window.surface
        palette.base: window.surface
        palette.light: window.raised
        palette.midlight: window.raised
        palette.mid: window.edge
        palette.dark: window.muted
        palette.highlight: window.accent
        palette.highlightedText: window.accentInk
        background: Surface {
            color: picker.hovered ? window.raised : window.surface
            FocusRing { visible: picker.visualFocus }
        }
    }

    component Action: Button {
        id: action
        property bool primary: false
        height: window.control
        width: (window.column - 16) / 2
        font.pixelSize: 16
        font.weight: Font.DemiBold
        Keys.onReturnPressed: clicked()
        Keys.onEnterPressed: clicked()
        contentItem: Text {
            text: action.text
            font: action.font
            color: action.primary ? window.accentInk : window.ink
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
        }
        background: Surface {
            radius: height / 2
            color: action.primary ? (action.hovered ? "#FFD633" : window.accent)
                                  : (action.hovered ? window.raised : window.surface)
            border.color: action.primary ? window.accent : window.edge
            opacity: !action.enabled ? 0.5 : action.down ? 0.8 : 1
            FocusRing { visible: action.visualFocus; radius: height / 2 }
        }
    }

    Column {
        anchors.centerIn: parent
        width: window.column

        Image {
            source: "file:///usr/share/plymouth/themes/umfa/logo.png"
            anchors.horizontalCenter: parent.horizontalCenter
            height: 72
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
        Item { width: 1; height: 24 }
        Text {
            width: parent.width
            text: "Welcome to Umfa"
            color: window.ink
            font.pixelSize: 28
            font.weight: Font.DemiBold
            horizontalAlignment: Text.AlignHCenter
        }
        Item { width: 1; height: 40 }

        Caption { text: "Language" }
        Item { width: 1; height: 8 }
        Picker {
            model: backend.languages
            Accessible.name: "Language"
            onActivated: index => backend.chooseLanguage(index)
        }
        Item { width: 1; height: 16 }
        Caption { text: "Network" }
        Item { width: 1; height: 8 }
        Picker {
            model: backend.networks
            Accessible.name: "Network"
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

        Item { width: 1; height: 32 }
        Row {
            spacing: 16
            Action {
                text: "Try Umfa"
                enabled: !backend.busy
                onClicked: backend.tryLive()
            }
            Action {
                text: "Install Umfa"
                primary: true
                focus: true
                enabled: !backend.busy
                onClicked: backend.install()
            }
        }
        Item { width: 1; height: 16 }
        // Fixed height, so a message never moves the buttons
        Caption {
            width: parent.width
            height: 40
            text: backend.message
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignHCenter
        }
    }

    Dialog {
        id: passwordDialog
        property int index: -1
        anchors.centerIn: parent
        width: window.column + 48
        padding: 24
        modal: true
        onOpened: { field.text = ""; field.forceActiveFocus() }
        onAccepted: backend.chooseNetwork(index, field.text)
        background: Surface { radius: 16 }
        contentItem: Column {
            spacing: 8
            Caption { text: "Wi-Fi password" }
            TextField {
                id: field
                width: parent.width
                height: window.control
                font.pixelSize: 16
                color: window.ink
                echoMode: TextInput.Password
                onAccepted: passwordDialog.accept()
                background: Surface {
                    color: "#000000"
                    border.color: field.activeFocus ? window.accent : window.edge
                }
            }
            Item { width: 1; height: 8 }
            Row {
                anchors.right: parent.right
                spacing: 16
                Action { text: "Cancel"; width: 120; onClicked: passwordDialog.reject() }
                Action { text: "Connect"; width: 120; primary: true; onClicked: passwordDialog.accept() }
            }
        }
    }
}
