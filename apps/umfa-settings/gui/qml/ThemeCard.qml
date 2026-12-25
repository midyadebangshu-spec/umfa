import QtQuick
import QtQuick.Controls.impl

// A small picture of a theme, and its name
Column {
    id: card
    // "light", "dark" or "automatic"
    property string which: ""
    property string title: ""
    property string detail: ""
    readonly property bool current: window.system.theme === which
    spacing: 4

    Rectangle {
        id: frame
        width: card.width
        height: 88
        radius: 12
        color: "transparent"
        activeFocusOnTab: true
        Accessible.role: Accessible.RadioButton
        Accessible.name: card.title
        Accessible.checked: card.current
        Keys.onReturnPressed: window.change("theme", card.which)
        Keys.onSpacePressed: window.change("theme", card.which)

        // Light in full; dark over all of it, or over its right half
        Repeater {
            model: [false, true]
            Item {
                id: half
                required property bool modelData
                readonly property bool dim: modelData
                visible: card.which === "automatic" || (card.which === "dark") === dim
                x: card.which === "automatic" && dim ? frame.width / 2 : 0
                width: card.which === "automatic" && dim ? frame.width / 2 : frame.width
                height: frame.height
                clip: true
                Item {
                    x: -half.x
                    width: frame.width
                    height: frame.height
                    Rectangle {
                        anchors.fill: parent
                        gradient: Gradient {
                            orientation: Gradient.Horizontal
                            GradientStop { position: 0; color: half.dim ? "#000000" : "#F7F8FA" }
                            GradientStop { position: 1; color: half.dim ? "#171A21" : "#DFE3E9" }
                        }
                    }
                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: 13
                        width: 116
                        height: 50
                        radius: 7
                        color: half.dim ? "#15181E" : "#FFFFFF"
                        Rectangle { x: 9; y: 9; width: 42; height: 5; radius: 2.5; color: half.dim ? "#6A7180" : "#8A909C" }
                        Rectangle { x: 9; y: 21; width: 92; height: 4; radius: 2; color: half.dim ? "#333843" : "#14151A" }
                        Rectangle { x: 9; y: 31; width: 70; height: 4; radius: 2; color: half.dim ? "#333843" : "#14151A" }
                    }
                    Rectangle { anchors.horizontalCenter: parent.horizontalCenter; y: 71; width: 92; height: 9; radius: 4.5; color: half.dim ? "#1B1F27" : "#FFFFFF" }
                }
            }
        }
        Corners { radius: 12 }
        Rectangle {
            anchors.fill: parent
            radius: 12
            color: "transparent"
            border.width: card.current || frame.activeFocus ? 2 : 1
            border.color: frame.activeFocus ? window.ink : card.current ? window.accent : window.line
        }
        Rectangle {
            anchors { top: parent.top; right: parent.right; margins: 8 }
            visible: card.current
            width: 18
            height: 18
            radius: 9
            color: window.accent
            IconImage { anchors.centerIn: parent; width: 12; height: 12; sourceSize: Qt.size(12, 12); source: "icons/check.svg"; color: "#14151A" }
        }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.change("theme", card.which) }
    }
    Item { width: 1; height: 3 }
    Txt { text: card.title; font.weight: Font.DemiBold }
    Txt { width: card.width; text: card.detail; color: window.muted; font.pixelSize: 12 }
}
