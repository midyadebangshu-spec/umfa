import QtQuick

// An app's picture, or its first letters until there is one
Item {
    property url source
    property string name: ""
    property alias ready: picture.status
    Rectangle {
        anchors.fill: parent
        radius: width / 4
        color: window.tonal
        visible: picture.status !== Image.Ready
        Txt { anchors.centerIn: parent; text: name.slice(0, 2); color: window.muted; font.pixelSize: parent.width / 3; font.weight: Font.DemiBold }
    }
    Image {
        id: picture
        anchors.fill: parent
        source: parent.source
        sourceSize: Qt.size(256, 256)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        mipmap: true
    }
}
