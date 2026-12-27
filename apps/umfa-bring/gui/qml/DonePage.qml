import QtQuick

// What came across, and what did not
Item {
    id: page
    readonly property var result: window.reading.done || ({})

    Column {
        id: heading
        width: Math.min(parent.width, 600)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 4
        Txt { width: parent.width; wrapMode: Text.WordWrap; text: page.result.title || ""; font.pixelSize: 17; font.weight: Font.DemiBold }
        Txt { width: parent.width; wrapMode: Text.WordWrap; visible: text !== ""; color: window.muted; text: page.result.note || "" }
        Txt { width: parent.width; visible: text !== ""; color: window.muted; text: page.result.already || "" }
    }

    Flickable {
        id: list
        anchors { fill: parent; topMargin: heading.height + 12; bottomMargin: 44 }
        contentHeight: column.height
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column
            width: Math.min(list.width, 600)
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 10
            Repeater {
                model: page.result.sections || []
                Panel {
                    id: section
                    required property var modelData
                    width: column.width
                    Txt { width: parent.width; leftPadding: 18; topPadding: 10; bottomPadding: 6; text: section.modelData.title; font.weight: Font.DemiBold }
                    Repeater {
                        model: section.modelData.lines
                        Txt { required property string modelData; width: parent.width; leftPadding: 18; rightPadding: 18; bottomPadding: 4; text: modelData; color: window.muted; font.pixelSize: 12; wrapMode: Text.Wrap; maximumLineCount: 3 }
                    }
                    Item { width: 1; height: 6 }
                }
            }
        }
    }

    Item {
        width: Math.min(parent.width, 600)
        height: 32
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
        Button { text: "Copy more"; enabled: window.working === ""; onClicked: window.back() }
        Button { anchors.right: parent.right; text: "Open Home"; main: true; visible: !!page.result.open; onClicked: window.openHome() }
    }
}
