import QtQuick

// Text as the store writes it. `window` is main.qml's
Text {
    color: window.ink
    font.family: "Inter"
    font.pixelSize: 14
    textFormat: Text.PlainText
    elide: Text.ElideRight
}
