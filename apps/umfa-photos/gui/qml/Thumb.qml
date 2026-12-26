import QtQuick

// A small picture with round corners
Item {
    id: thumb
    property url source
    property real corner: 8
    // The shader needs real graphics; without, square corners
    readonly property bool round: GraphicsInfo.api !== GraphicsInfo.Software && shape.status !== ShaderEffect.Error

    Rectangle { anchors.fill: parent; radius: thumb.corner; color: app.tonal; visible: picture.status !== Image.Ready }
    Image {
        id: picture
        anchors.fill: parent
        visible: status === Image.Ready
        source: thumb.source
        sourceSize: Qt.size(256, 192)
        fillMode: Image.PreserveAspectCrop
        autoTransform: true
        asynchronous: true
        clip: true
    }
    // A file that cannot be read is named rather than left blank
    Txt {
        anchors.centerIn: parent
        visible: picture.status === Image.Error && thumb.width > 90
        width: Math.min(implicitWidth, thumb.width - 12)
        text: decodeURIComponent(thumb.source.toString().split("/").pop())
        color: app.muted
        font.pixelSize: 12
    }
    ShaderEffectSource {
        id: square
        sourceItem: picture
        hideSource: thumb.round && picture.status === Image.Ready
        visible: false
    }
    ShaderEffect {
        id: shape
        anchors.fill: parent
        visible: thumb.round && picture.status === Image.Ready
        property var source: square
        property size size: Qt.size(width, height)
        property real radius: thumb.corner
        fragmentShader: "qrc:/umfa/widgets/org.umfa.nowplaying/contents/shaders/rounded.frag.qsb"
    }
}
