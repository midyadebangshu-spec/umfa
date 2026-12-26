import QtQuick

// Choosing the drive, and its password
Flickable {
    id: page
    contentHeight: column.height
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    // Rebuilt only when a drive changes, so the keyboard stays on its row
    readonly property string listed: JSON.stringify(window.reading.drives || [])
    readonly property var drives: JSON.parse(listed)
    property string picked: ""
    // The one picked, or the first there is
    readonly property var drive: drives.find(d => d.uuid === picked) || drives[0] || null
    readonly property bool used: !!drive && drive.used
    property bool protect: true
    readonly property bool idle: window.working === ""
    // Nothing typed for one drive is carried to another, or left behind
    function clear() { password.text = again.text = "" }
    onVisibleChanged: if (!visible) { clear(); protect = true; picked = "" }
    function use() {
        if (drive && idle) window.setUp(drive.uuid, password.text, again.text, protect)
    }

    Column {
        id: column
        width: Math.min(page.width, 600)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 12

        Panel {
            width: parent.width
            Repeater {
                model: page.drives
                Item {
                    id: row
                    required property var modelData
                    required property int index
                    readonly property bool chosen: !!page.drive && page.drive.uuid === modelData.uuid
                    width: parent.width
                    height: 52
                    activeFocusOnTab: true
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData.name
                    Accessible.checked: chosen
                    function pick() { if (page.picked !== modelData.uuid) page.clear(); page.picked = modelData.uuid }
                    Keys.onSpacePressed: pick()
                    Keys.onReturnPressed: pick()
                    Rectangle { x: 14; width: parent.width - 28; height: 1; color: window.line; visible: row.index > 0 }
                    Rectangle { anchors { fill: parent; margins: 4 } radius: 10; color: row.chosen ? window.tonal : "transparent"; border.width: row.activeFocus ? 2 : 0; border.color: window.ink }
                    Rectangle {
                        x: 18
                        anchors.verticalCenter: parent.verticalCenter
                        width: 16; height: 16; radius: 8
                        color: "transparent"
                        border.width: row.chosen ? 5 : 2
                        border.color: row.chosen ? window.ink : window.muted
                    }
                    Txt { x: 46; y: 8; width: parent.width - 180; text: row.modelData.name; font.weight: Font.DemiBold }
                    Txt { x: 46; y: 28; text: row.modelData.size + (row.modelData.free ? ", " + row.modelData.free + " free" : ""); color: window.muted; font.pixelSize: 12 }
                    Txt { anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } text: "Has backups"; visible: row.modelData.used; color: window.muted; font.pixelSize: 12 }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: row.pick() }
                }
            }
            Item {
                visible: page.drives.length === 0
                width: parent.width
                height: 76
                Txt { x: 18; y: 18; text: "No drive to back up to"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 40; text: "Plug in a USB drive, or connect a second disk. It appears here."; color: window.muted; font.pixelSize: 12 }
            }
        }

        Panel {
            width: parent.width
            visible: !!page.drive
            Item {
                visible: !page.used
                width: parent.width
                height: 52
                Txt { x: 18; y: 8; text: "Protect with a password"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 28; text: page.protect ? "A lost drive shows nothing" : "Anyone holding the drive can read your files"; color: window.muted; font.pixelSize: 12 }
                Toggle { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } Accessible.name: "Protect with a password"; on: page.protect; onFlipped: on => { page.protect = on; page.clear() } }
            }
            Item {
                visible: page.used || page.protect
                width: parent.width
                height: 52
                Rectangle { x: 18; width: parent.width - 36; height: 1; color: window.line; visible: !page.used }
                Txt { x: 18; y: page.used ? 8 : 17; text: page.used ? "Password of its backups" : "Password"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 28; visible: page.used; text: "Leave empty if they have none"; color: window.muted; font.pixelSize: 12 }
                Field { id: password; anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } name: "Password"; enabled: page.idle; onAccepted: page.use() }
            }
            Item {
                visible: !page.used && page.protect
                width: parent.width
                height: 52
                Rectangle { x: 18; width: parent.width - 36; height: 1; color: window.line }
                Txt { x: 18; y: 17; text: "Password again"; font.weight: Font.DemiBold }
                Field { id: again; anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } name: "Password again"; enabled: page.idle; onAccepted: page.use() }
            }
        }

        Txt {
            width: parent.width
            wrapMode: Text.WordWrap
            color: window.muted
            font.pixelSize: 12
            visible: !!page.drive && !page.used && page.protect
            text: "Write the password down. Without it the backup cannot be opened on another computer, and it cannot be reset."
        }
        Item {
            width: parent.width
            height: 30
            Txt { anchors { left: parent.left; right: go.left; rightMargin: 16; verticalCenter: parent.verticalCenter } text: "Copies your Home folder, without caches, Trash and apps you can download again."; color: window.muted; font.pixelSize: 12; wrapMode: Text.WordWrap }
            Button { id: go; anchors.right: parent.right; text: window.working === "setup" ? "Getting ready…" : "Use this drive"; main: true; enabled: !!page.drive && page.idle; onClicked: page.use() }
        }
    }
}
