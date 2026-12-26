import QtQuick

// Text as the screen writes it. `window` is main.qml's
Text {
    color: window.ink
    font.family: "Inter"
    font.pixelSize: 13
    textFormat: Text.PlainText
    elide: Text.ElideRight
}
