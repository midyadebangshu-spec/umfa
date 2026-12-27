import QtQuick

// A state in a word or two: "OK", "Problem". `window` is main.qml's
Rectangle {
    id: tag
    property string label
    property bool bad: false

    width: Math.ceil(words.implicitWidth) + 14
    height: 20
    radius: 4
    color: bad ? Qt.rgba(window.broken.r, window.broken.g, window.broken.b, 0.12) : "transparent"
    border.width: 1
    border.color: bad ? Qt.rgba(window.broken.r, window.broken.g, window.broken.b, 0.45) : window.line

    Txt { id: words; anchors.centerIn: parent; text: tag.label; color: tag.bad ? window.broken : window.muted; font.pixelSize: 12; font.weight: Font.Medium; wrapMode: Text.NoWrap }
}
