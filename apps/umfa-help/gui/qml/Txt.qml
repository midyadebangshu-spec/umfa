import QtQuick

// Text as this app writes it. `window` is main.qml's
Text {
    color: window.ink
    font.family: "Inter"
    font.pixelSize: 13
    textFormat: Text.PlainText
    wrapMode: Text.WordWrap
}
