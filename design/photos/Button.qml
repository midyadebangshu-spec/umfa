import QtQuick

// A capsule to press. `main` makes it the one yellow button of the screen.
Rectangle {
    property string text
    property bool main: false
    implicitWidth: Math.max(86, word.implicitWidth + 30)
    implicitHeight: 32
    radius: height / 2
    color: main ? app.accent : app.tonal
    Txt { id: word; anchors.centerIn: parent; text: parent.text; font.weight: Font.DemiBold; font.pixelSize: 12; color: parent.main ? "#14151A" : app.ink }
}
