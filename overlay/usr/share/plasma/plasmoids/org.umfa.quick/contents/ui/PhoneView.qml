// The phone screen inside Quick Settings: ring a phone, send it files, pair one.
// Unpairing and the rest are on Settings' Phone page.
import QtQuick

Item {
    id: screen
    // As `umfa-quick status` gives them
    property var devices: []
    // What the last press led to
    property string said: ""
    signal back()

    readonly property bool searching: visible && view.shown && !!view.status.phone && !devices.some(d => d.paired && d.reachable) && !devices.some(d => d.asked || d.asking)
    // As Settings does: with no paired phone in reach, KDE Connect is asked to look again
    Timer { interval: 8000; repeat: true; triggeredOnStart: true; running: screen.searching; onTriggered: view.phone("search", "") }

    component Capsule: Item {
        id: capsule
        property string label: ""
        signal clicked()
        width: word.implicitWidth + 24
        height: 30
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Glass {
            anchors.fill: parent
            color: hit.containsMouse ? view.lit : view.soft
            border.width: capsule.activeFocus ? 2 : 1
            border.color: capsule.activeFocus ? view.ink : view.rim
            scale: hit.pressed ? 0.94 : 1
            Behavior on scale { NumberAnimation { duration: 90 * view.motion } }
        }
        Text { id: word; anchors.centerIn: parent; text: capsule.label; color: view.ink; font.family: "Inter"; font.pixelSize: 12; font.weight: Font.DemiBold }
        MouseArea { id: hit; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capsule.clicked() }
    }

    RoundButton { id: leave; mark: "back"; label: "Back"; onClicked: screen.back() }
    Text {
        anchors { left: leave.right; leftMargin: 10; verticalCenter: leave.verticalCenter }
        text: "Phone"
        color: view.ink
        font.family: "Inter"
        font.pixelSize: 15
        font.weight: Font.DemiBold
    }
    RoundButton { anchors.right: parent.right; mark: "settings"; label: "Phone settings"; onClicked: view.open("phone") }

    Flickable {
        anchors { left: parent.left; right: parent.right; top: leave.bottom; topMargin: 10; bottom: note.top; bottomMargin: note.visible ? 6 : 0 }
        contentHeight: list.height
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: list
            width: parent.width
            spacing: 8
            Repeater {
                // By number, so a row is not rebuilt (and loses the keyboard) on each reading
                model: screen.devices.length
                Item {
                    id: row
                    required property int index
                    readonly property var device: screen.devices[index] || ({})
                    readonly property bool here: device.paired === true && device.reachable === true
                    readonly property string code: device.key ? " · code " + device.key : ""
                    width: list.width
                    height: 56
                    Glass { anchors.fill: parent; radius: 18 }
                    Rectangle {
                        id: badge
                        x: 10
                        anchors.verticalCenter: parent.verticalCenter
                        width: 34
                        height: 34
                        radius: 17
                        color: row.here ? "#FFCC00" : view.soft
                        Glyph { anchors.centerIn: parent; mark: "phone"; color: row.here ? "#14151A" : view.ink }
                    }
                    Column {
                        anchors { left: badge.right; leftMargin: 9; right: buttons.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                        spacing: 1
                        Text { width: parent.width; text: row.device.name || ""; textFormat: Text.PlainText; elide: Text.ElideRight; color: view.ink; font.family: "Inter"; font.pixelSize: 13; font.weight: Font.DemiBold }
                        Text {
                            width: parent.width
                            text: row.device.paired ? (row.device.reachable ? "Connected" : "Not here")
                                : row.device.asking ? "Asks to pair" + row.code
                                : row.device.asked ? "Accept on phone" + row.code : "Not paired"
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                            color: view.muted
                            font.family: "Inter"
                            font.pixelSize: 12
                        }
                    }
                    Row {
                        id: buttons
                        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        spacing: 8
                        Capsule { visible: row.here; label: "Ring"; onClicked: view.phone("ring", row.device.id) }
                        Capsule { visible: row.here; label: "Send files"; onClicked: view.send(row.device.id) }
                        Capsule { visible: !row.device.paired && !row.device.asked && !row.device.asking; label: "Pair"; onClicked: view.phone("pair", row.device.id) }
                        Capsule { visible: row.device.asking === true; label: "Accept"; onClicked: view.phone("accept", row.device.id) }
                        Capsule { visible: row.device.asking === true || row.device.asked === true; label: row.device.asking ? "Decline" : "Cancel"; onClicked: view.phone("cancel", row.device.id) }
                    }
                }
            }
            Text {
                visible: screen.devices.length === 0
                width: parent.width
                topPadding: 24
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: "Open KDE Connect on your phone,\non the same Wi-Fi."
                color: view.muted
                font.family: "Inter"
                font.pixelSize: 13
            }
        }
    }

    Text {
        id: note
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: screen.said !== ""
        height: visible ? 16 : 0
        horizontalAlignment: Text.AlignHCenter
        text: screen.said
        textFormat: Text.PlainText
        elide: Text.ElideRight
        color: view.muted
        font.family: "Inter"
        font.pixelSize: 12
    }
}
