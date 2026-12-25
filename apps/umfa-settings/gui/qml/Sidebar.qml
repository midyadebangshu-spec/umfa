import QtQuick
import QtQuick.Controls.impl

// Search, the sections, and whose computer this is
Item {
    id: side
    width: 220
    property alias field: entry
    readonly property string login: window.system.user ? window.system.user.name : ""
    readonly property int chosen: window.words === "" ? window.sections.findIndex(s => s[0] === window.section) : -1
    property int pointed: -1     // the section under the pointer

    Frost {
        anchors.fill: parent
        picture: window.wallpaperPicture
        tint: window.night ? "#DB141720" : "#CCF6F7F9"
    }

    Rectangle {
        x: 14
        y: 16
        width: side.width - 28
        height: 32
        radius: 16
        color: window.night ? "#66000000" : "#B3FFFFFF"
        border.width: entry.activeFocus ? 2 : 1
        border.color: entry.activeFocus ? window.muted : window.edge
        IconImage { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 14; sourceSize: Qt.size(14, 14); source: "icons/search.svg"; color: window.muted }
        Txt { x: 32; anchors.verticalCenter: parent.verticalCenter; text: "Search settings"; color: window.muted; visible: entry.text === "" }
        TextInput {
            id: entry
            anchors { fill: parent; leftMargin: 32; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            color: window.ink
            selectionColor: window.accent
            selectedTextColor: "#14151A"
            font.family: "Inter"
            font.pixelSize: 13
            clip: true
            activeFocusOnTab: true
            Accessible.name: "Search settings"
            onTextEdited: window.words = text
            Keys.onEscapePressed: { text = ""; window.words = "" }
            Keys.onReturnPressed: if (window.found.length) window.go(window.found[0][1])
        }
    }

    Item {
        id: list
        x: 10
        y: 58
        width: side.width - 20
        // The rows touch: the drop keeps the air between them
        readonly property int step: 34
        readonly property int tall: step
        height: window.sections.length * step

        // The drop of water: it rests on the section in use and runs to the one pointed at.
        // The side in front runs faster than the one behind, so it stretches as it goes
        Item {
            id: water
            readonly property int at: side.pointed >= 0 ? side.pointed : side.chosen
            property bool down: true
            property int last: 0
            property real head: at < 0 ? last * list.step : at * list.step
            property real tail: head
            property real wobble: 0
            onAtChanged: {
                if (at < 0) return
                down = at >= last
                last = at
                // The behaviours must know the direction before the two sides move
                head = Qt.binding(() => water.last * list.step)
                tail = Qt.binding(() => water.last * list.step)
                if (window.motion) wobbling.restart()
            }
            Behavior on head { enabled: window.motion > 0; NumberAnimation { duration: water.down ? 420 : 260; easing.type: Easing.OutBack; easing.overshoot: 0.8 } }
            Behavior on tail { enabled: window.motion > 0; NumberAnimation { duration: water.down ? 260 : 420; easing.type: Easing.OutBack; easing.overshoot: 0.8 } }
            SequentialAnimation {
                id: wobbling
                PauseAnimation { duration: 180 }
                NumberAnimation { target: water; property: "wobble"; to: 0.6; duration: 100; easing.type: Easing.OutSine }
                NumberAnimation { target: water; property: "wobble"; to: -0.3; duration: 120; easing.type: Easing.InOutSine }
                NumberAnimation { target: water; property: "wobble"; to: 0; duration: 150; easing.type: Easing.InOutSine }
            }

            readonly property real upper: Math.min(head, tail)
            readonly property real stretch: Math.min(1, Math.abs(head - tail) / list.step)
            visible: at >= 0
            x: stretch * 5 - wobble * 2
            y: upper + 1 + stretch * 2
            width: list.width - 2 * x
            height: list.tall - 2 + Math.abs(head - tail) * 0.8 - wobble * 2

            Rectangle {
                anchors.fill: parent
                radius: 11
                gradient: Gradient {
                    GradientStop { position: 0; color: window.night ? "#26FFFFFF" : "#FFFFFFFF" }
                    GradientStop { position: 1; color: window.night ? "#12FFFFFF" : "#CCFFFFFF" }
                }
                border.width: 1
                border.color: window.night ? "#24FFFFFF" : "#1214151A"
            }
            // Light caught along the top of the drop
            Rectangle { x: 14; y: 1; width: parent.width - 28; height: 1; color: window.night ? "#1CFFFFFF" : "#FFFFFF" }
        }

        Repeater {
            model: window.sections
            Item {
                id: link
                required property var modelData
                required property int index
                readonly property bool current: side.chosen === index
                readonly property bool lifted: water.at === index
                y: index * list.step
                width: list.width
                height: list.tall
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: modelData[1]
                Keys.onReturnPressed: window.go(modelData[0])
                Keys.onSpacePressed: window.go(modelData[0])
                Rectangle { anchors.fill: parent; radius: 11; color: "transparent"; border.width: link.activeFocus ? 2 : 0; border.color: window.ink }
                // Where one is, while the drop is away under the pointer
                Rectangle { x: 2; anchors.verticalCenter: parent.verticalCenter; width: 3; height: 14; radius: 1.5; color: window.accent; visible: link.current }
                // What the drop lies over is lifted a little towards the eye
                Item {
                    anchors.fill: parent
                    transformOrigin: Item.Left
                    scale: link.lifted ? 1.05 : 1
                    Behavior on scale { NumberAnimation { duration: 300 * window.motion; easing.type: Easing.OutBack } }
                    IconImage {
                        x: 12
                        anchors.verticalCenter: parent.verticalCenter
                        width: 16
                        height: 16
                        sourceSize: Qt.size(16, 16)
                        source: "icons/" + link.modelData[0] + ".svg"
                        color: link.lifted || link.current ? window.ink : window.muted
                    }
                    Txt {
                        x: 38
                        anchors.verticalCenter: parent.verticalCenter
                        text: link.modelData[1]
                        color: link.lifted || link.current ? window.ink : window.muted
                        font.weight: link.current ? Font.DemiBold : Font.Normal
                    }
                }
            }
        }
        // Over all the sections at once: wherever the pointer is in the list, one is chosen
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            function under(y) { return Math.max(0, Math.min(window.sections.length - 1, Math.floor(y / list.step))) }
            onEntered: side.pointed = under(mouseY)
            onPositionChanged: mouse => side.pointed = under(mouse.y)
            onExited: side.pointed = -1
            onClicked: mouse => window.go(window.sections[under(mouse.y)][0])
        }
    }

    Row {
        anchors { left: parent.left; leftMargin: 20; bottom: parent.bottom; bottomMargin: 16 }
        spacing: 10
        visible: side.login !== ""
        Rectangle {
            width: 30
            height: 30
            radius: 15
            color: window.tonal
            border.width: 1
            border.color: window.edge
            Txt { anchors.centerIn: parent; text: side.login.charAt(0).toUpperCase(); font.weight: Font.DemiBold }
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 0
            Txt { width: 140; text: side.login; font.weight: Font.DemiBold }
            Txt { text: "Local account"; color: window.muted; font.pixelSize: 12 }
        }
    }
}
