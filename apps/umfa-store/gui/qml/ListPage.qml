import QtQuick

// A section, or search results
Page {
    property alias view: list
    Item {
        anchors { fill: parent; topMargin: 24; leftMargin: window.margin }
        Txt { id: title; width: window.inner - 100; text: window.heading; font.pixelSize: 28; font.weight: Font.DemiBold }
        Txt {
            anchors { right: parent.right; rightMargin: window.margin; baseline: title.baseline }
            color: window.muted
            text: backend.total === 1 ? "1 app" : backend.total + " apps"
        }
        // Only on request: searching there sends the words to Canonical
        Row {
            id: elsewhere
            y: 52
            spacing: 12
            visible: backend.hasSnap && window.section === "" && !window.fromSnap
            Pill {
                implicitHeight: 30
                enabled: !backend.busy
                text: backend.busy ? "Searching…" : "Search the Snap Store too"
                onClicked: backend.findSnaps(window.words)
            }
            Txt { anchors.verticalCenter: parent.verticalCenter; text: "Sends your words to Canonical."; color: window.muted; font.pixelSize: 12 }
        }
        Txt {
            y: elsewhere.visible ? 108 : 64
            color: window.muted
            visible: window.rowCount === 0
            text: "No apps match. Try another word."
        }
        GridView {
            id: list
            anchors { fill: parent; topMargin: elsewhere.visible ? 96 : 56; rightMargin: window.margin - 12 }
            cellWidth: width / 2
            cellHeight: 76
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: window.rows
            // The rest comes as the end draws near
            onContentYChanged: if (window.rowCount < backend.total && contentY + height > contentHeight - 400) window.fill(backend.more())
            delegate: Item {
                required property var model
                width: list.cellWidth
                height: list.cellHeight
                AppRow {
                    y: 3
                    width: parent.width - 12
                    appId: model.id
                    name: model.name
                    summary: model.summary
                    icon: model.icon
                }
            }
        }
    }
}
