import QtQuick

// Text as the screens write it. `app` is Photos.qml's
Text {
    color: app.ink
    font.family: "Inter"
    font.pixelSize: 13
    textFormat: Text.PlainText
    elide: Text.ElideRight
}
