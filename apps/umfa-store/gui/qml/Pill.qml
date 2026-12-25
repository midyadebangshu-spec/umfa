import QtQuick
import QtQuick.Controls.impl

// A button. Yellow only when it is the one thing the screen asks for
Rectangle {
    id: pill
    property string text: ""
    property bool filled: false
    property bool quiet: false
    // 0 to 100 while being worked on: a ring instead of the word
    property int progress: -1
    // Adding and taking away carry their picture wherever they appear
    property string icon: text === "Install" ? "install" : text === "Remove" || text === "Confirm remove" ? "uninstall" : ""
    signal clicked()
    implicitWidth: progress >= 0 ? implicitHeight : Math.max(100, content.implicitWidth + 32)
    implicitHeight: 34
    radius: height / 2
    color: progress >= 0 ? "transparent" : filled ? (press.containsMouse ? "#FFD633" : "#FFCC00")
        : press.containsMouse ? window.line : quiet ? "transparent" : window.tonal
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    opacity: !enabled ? 0.5 : 1
    scale: press.pressed ? 0.96 : 1
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: progress >= 0 ? progress + "%" : text
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Behavior on scale { NumberAnimation { duration: 100 * window.motion } }
    Behavior on implicitWidth { NumberAnimation { duration: 180 * window.motion; easing.type: Easing.OutCubic } }
    Ring { anchors.centerIn: parent; width: Math.min(34, pill.height); height: width; visible: pill.progress >= 0; value: pill.progress / 100 }
    Row {
        id: content
        anchors.centerIn: parent
        spacing: 6
        visible: pill.progress < 0
        IconImage {
            anchors.verticalCenter: parent.verticalCenter
            visible: pill.icon !== ""
            width: 16
            height: 16
            sourceSize: Qt.size(16, 16)
            source: pill.icon ? "icons/" + pill.icon + ".svg" : ""
            color: word.color
        }
        Txt { id: word; text: pill.text; color: pill.filled ? "#14151A" : window.ink; font.weight: Font.DemiBold }
    }
    MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: pill.clicked() }
}
