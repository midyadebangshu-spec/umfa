import QtQuick

// The Windows drives there are, and opening them
Flickable {
    id: page
    contentHeight: column.height
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    readonly property var drives: window.reading.drives || []
    readonly property bool openable: drives.some(d => !d.locked)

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
                    width: parent.width
                    height: 52
                    Rectangle { x: 18; width: parent.width - 36; height: 1; color: window.line; visible: row.index > 0 }
                    Txt { x: 18; y: 8; width: parent.width - 260; text: row.modelData.name; font.weight: Font.DemiBold }
                    Txt { x: 18; y: 28; text: row.modelData.size; color: window.muted; font.pixelSize: 12 }
                    Txt { anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } visible: row.modelData.locked; text: "Encrypted: cannot be opened yet"; color: window.muted; font.pixelSize: 12 }
                }
            }
            Item {
                visible: page.drives.length === 0
                width: parent.width
                height: 76
                Txt { x: 18; y: 18; text: "No Windows drive found"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 40; text: "Plug in the drive of the old computer. It appears here."; color: window.muted; font.pixelSize: 12 }
            }
        }

        Item {
            width: parent.width
            height: 32
            Txt {
                anchors { left: parent.left; right: go.left; rightMargin: 16; verticalCenter: parent.verticalCenter }
                wrapMode: Text.WordWrap
                color: window.muted
                font.pixelSize: 12
                text: window.reading.said || "You may be asked for your password."
            }
            Button { id: go; anchors.right: parent.right; text: window.working === "looking" ? "Looking…" : "Look inside"; main: true; enabled: page.openable && window.working === ""; onClicked: window.lookInside() }
        }
    }
}
