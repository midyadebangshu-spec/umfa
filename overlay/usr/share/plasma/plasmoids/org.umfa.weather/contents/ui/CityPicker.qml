// Choosing a city. The list is searched here, on the computer: what is typed
// goes nowhere. `host` is WeatherView.qml.
import QtQuick
import "weather.js" as Weather

Item {
    id: picker
    property var host
    readonly property var list: Weather.cities(host.cityText)
    readonly property int rowHeight: 20
    readonly property var found: Weather.search(list, input.text, Math.max(1, Math.floor((height - 74) / rowHeight)))
    property int current: 0
    onFoundChanged: current = 0

    function pick(city) {
        if (!city) return
        host.chosen(city.id)
        host.picking = false
    }
    Component.onCompleted: Qt.callLater(input.forceActiveFocus)

    Text {
        x: 16; y: 9
        text: "Your city"
        color: picker.host.muted
        font.family: "Inter"
        font.pixelSize: 12
    }
    Text {
        anchors { right: parent.right; rightMargin: 14; top: parent.top; topMargin: 7 }
        text: "✕"
        color: picker.host.muted
        font.pixelSize: 13
        Accessible.role: Accessible.Button
        Accessible.name: "Close"
        MouseArea { anchors.fill: parent; anchors.margins: -6; cursorShape: Qt.PointingHandCursor; onClicked: picker.host.picking = false }
    }

    Rectangle {
        x: 12; y: 28
        width: parent.width - 24
        height: 26
        radius: 13
        color: picker.host.dark ? "#2AFFFFFF" : "#1414151A"
        MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onClicked: input.forceActiveFocus() }
        TextInput {
            id: input
            anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            color: picker.host.ink
            selectByMouse: true
            clip: true
            maximumLength: 60
            font.family: "Inter"
            font.pixelSize: 12
            Accessible.name: "City"
            Keys.onUpPressed: picker.current = Math.max(0, picker.current - 1)
            Keys.onDownPressed: picker.current = Math.max(0, Math.min(picker.found.length - 1, picker.current + 1))
            Keys.onReturnPressed: picker.pick(picker.found[picker.current])
            Keys.onEnterPressed: picker.pick(picker.found[picker.current])
            Keys.onEscapePressed: picker.host.picking = false
            Text {
                anchors.fill: parent
                verticalAlignment: Text.AlignVCenter
                visible: !input.text
                text: "Type a city"
                color: picker.host.muted
                font: input.font
            }
        }
    }

    Column {
        x: 12; y: 58
        width: parent.width - 24
        Repeater {
            model: picker.found
            Rectangle {
                id: row
                required property var modelData
                required property int index
                width: parent.width
                height: picker.rowHeight
                radius: 8
                color: index === picker.current ? (picker.host.dark ? "#22FFFFFF" : "#1014151A") : "transparent"
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData.name + ", " + modelData.where

                Text {
                    id: name
                    x: 10
                    width: Math.min(implicitWidth, row.width * 0.55)
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.name
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    color: picker.host.ink
                    font.family: "Inter"
                    font.pixelSize: 12
                }
                Text {
                    anchors { left: name.right; leftMargin: 8; right: parent.right; rightMargin: 8; baseline: name.baseline }
                    horizontalAlignment: Text.AlignRight
                    text: row.modelData.where
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    color: picker.host.muted
                    font.family: "Inter"
                    font.pixelSize: 10
                }
                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onEntered: picker.current = row.index
                    onClicked: picker.pick(row.modelData)
                }
            }
        }
        Text {
            x: 10
            width: parent.width - 20
            visible: !!input.text && picker.found.length === 0
            text: picker.list.length ? "No city by that name. Try a bigger one nearby." : "Getting the list…"
            wrapMode: Text.Wrap
            color: picker.host.muted
            font.family: "Inter"
            font.pixelSize: 11
        }
    }

    // Both ask to be named
    Text {
        anchors { left: parent.left; leftMargin: 16; bottom: parent.bottom; bottomMargin: 4 }
        text: "Cities: GeoNames · Data licence: CC BY 4.0"
        color: picker.host.muted
        font.family: "Inter"
        font.pixelSize: 9
        font.underline: licence.containsMouse
        MouseArea {
            id: licence
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: Qt.openUrlExternally("https://creativecommons.org/licenses/by/4.0/")
        }
    }
}
