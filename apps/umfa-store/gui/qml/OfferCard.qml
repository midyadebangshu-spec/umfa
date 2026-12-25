import QtQuick

// Asks before anything offered is added
Rectangle {
    visible: window.offer !== null
    color: window.night ? "#B3000000" : "#66000000"
    MouseArea { anchors.fill: parent; hoverEnabled: true; onWheel: wheel => wheel.accepted = true }
    Rectangle {
        anchors.centerIn: parent
        width: Math.min(480, parent.width - 48)
        height: card.height + 48
        radius: 18
        color: window.paper
        border.color: window.line
        Column {
            id: card
            x: 24
            y: 24
            width: parent.width - 48
            spacing: 16
            Txt { width: parent.width; text: window.offer ? window.offer.title : ""; font.pixelSize: 20; font.weight: Font.DemiBold }
            Column {
                width: parent.width
                spacing: 8
                Repeater {
                    model: window.offer ? window.offer.facts : []
                    Item {
                        id: fact
                        required property var modelData
                        width: card.width
                        height: value.height
                        Txt { text: fact.modelData[0]; color: window.muted }
                        Txt { id: value; x: 112; width: parent.width - 112; text: fact.modelData[1]; wrapMode: Text.WrapAnywhere; maximumLineCount: 3 }
                    }
                }
            }
            Txt { width: parent.width; text: window.offer ? "ⓘ " + window.offer.note : ""; color: window.muted; font.pixelSize: 12; wrapMode: Text.WordWrap; elide: Text.ElideNone }
            Row {
                spacing: 12
                Pill { filled: true; implicitWidth: 128; text: window.offer ? window.offer.button : ""; onClicked: backend.takeOffer() }
                Pill { quiet: true; text: "Not now"; onClicked: backend.dropOffer() }
            }
        }
    }
}
