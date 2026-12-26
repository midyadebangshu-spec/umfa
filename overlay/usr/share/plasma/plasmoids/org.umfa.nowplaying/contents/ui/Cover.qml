// The picture of what is playing, with round corners, or a note where there is
// none. The address comes from the player: only a file or a web address is taken.
import QtQuick

Item {
    id: cover
    property url art
    property color ink
    property color fill
    readonly property int corner: 10
    readonly property url safe: /^(file|https?):/.test(art.toString()) ? art : ""
    // The shader needs real graphics and its compiled form; without, square corners
    readonly property bool round: GraphicsInfo.api !== GraphicsInfo.Software && shape.status !== ShaderEffect.Error

    Rectangle {
        anchors.fill: parent
        visible: picture.status !== Image.Ready
        radius: cover.corner
        color: cover.fill
        Text {
            anchors.centerIn: parent
            text: "♪"
            color: cover.ink
            font.pixelSize: cover.height * 0.4
        }
    }
    Image {
        id: picture
        anchors.fill: parent
        visible: status === Image.Ready
        source: cover.safe
        sourceSize: Qt.size(cover.width * 2, cover.height * 2)
        fillMode: Image.PreserveAspectCrop
        clip: true
        asynchronous: true
    }
    ShaderEffectSource {
        id: square
        sourceItem: picture
        hideSource: cover.round && picture.status === Image.Ready
        visible: false
    }
    ShaderEffect {
        id: shape
        anchors.fill: parent
        visible: cover.round && picture.status === Image.Ready
        property var source: square
        property size size: Qt.size(width, height)
        property real radius: cover.corner
        fragmentShader: Qt.resolvedUrl("../shaders/rounded.frag.qsb")
    }
}
