import QtQuick

Page {
    id: page
    name: "apps"
    Row {
        width: parent.width
        spacing: 12
        Way { icon: "apps"; title: "Default apps"; detail: "Which app opens links, mail and files"; button: "Choose"; onClicked: window.openPage("apps") }
        Way { icon: "bag"; title: "Get apps"; detail: "Install, update and remove"; button: "Browse"; onClicked: window.openPage("store") }
    }

    component Way: Surface {
        id: way
        property string icon: ""
        property string title: ""
        property string detail: ""
        property string button: ""
        signal clicked()
        width: (parent.width - 12) / 2
        height: 148
        Tile { x: 16; y: 16; size: 44; icon: way.icon }
        Column {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 16 }
            spacing: 2
            Txt { width: parent.width; text: way.title; font.pixelSize: 16; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: way.detail; color: window.muted; font.pixelSize: 12 }
        }
        Pill { anchors { right: parent.right; top: parent.top; margins: 16 } text: way.button; onClicked: way.clicked() }
    }
}
