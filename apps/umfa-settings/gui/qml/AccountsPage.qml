import QtQuick

Page {
    name: "accounts"
    readonly property string login: window.system.user ? window.system.user.name : ""
    Surface {
        width: parent.width
        height: 164
        visible: login !== ""
        Column {
            anchors.centerIn: parent
            spacing: 5
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 68
                height: 68
                radius: 34
                color: window.tonal
                border.width: 1
                border.color: window.edge
                Txt { anchors.centerIn: parent; text: login.charAt(0).toUpperCase(); font.pixelSize: 28; font.weight: Font.DemiBold }
            }
            Item { width: 1; height: 2 }
            Txt { anchors.horizontalCenter: parent.horizontalCenter; text: login; font.pixelSize: 17; font.weight: Font.DemiBold }
            Txt { anchors.horizontalCenter: parent.horizontalCenter; text: "Signed in on this computer"; color: window.muted; font.pixelSize: 12 }
        }
    }
    Card {
        Setting {
            icon: "key"
            title: "Users and passwords"
            detail: "Change your password or picture, or add someone"
            Pill { text: "Manage"; onClicked: window.openPage("accounts") }
        }
    }
}
