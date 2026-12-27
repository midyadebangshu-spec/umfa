import QtQuick

// Small pages, or the file's own contents
Item {
    id: side
    property var view
    property string shown: "pages"
    readonly property var contents: window.reading.contents || []

    Segmented {
        id: choice
        visible: side.contents.length > 0
        x: 10; y: 10
        width: parent.width - 20
        options: [["pages", "Pages"], ["contents", "Contents"]]
        current: side.shown
        onChosen: value => side.shown = value
    }
    ListView {
        id: small
        visible: side.shown === "pages" || side.contents.length === 0
        anchors { fill: parent; topMargin: choice.visible ? 50 : 6 }
        clip: true
        model: window.pages.length
        spacing: 6
        boundsBehavior: Flickable.StopAtBounds
        readonly property int current: side.view.current
        onCurrentChanged: positionViewAtIndex(current, ListView.Contain)
        delegate: Item {
            id: entry
            required property int index
            readonly property var size: window.pages[index] || [1, 1]
            width: ListView.view.width
            height: paper.height + 27
            activeFocusOnTab: true
            Accessible.role: Accessible.Button
            Accessible.name: "Page " + (index + 1)
            Keys.onReturnPressed: side.view.go(index)
            function ask() { window.want(index, 112, true) }
            Component.onCompleted: ask()
            onIndexChanged: ask()
            Connections {
                target: window
                function onSerialChanged() { entry.ask() }
                function onRemarked(page) { if (page < 0 || page === entry.index) entry.ask() }
            }
            Rectangle {
                id: paper
                y: 5
                anchors.horizontalCenter: parent.horizontalCenter
                width: 112
                height: Math.round(112 * entry.size[1] / entry.size[0])
                color: "#FFFFFF"
                Image { anchors.fill: parent; source: window.smalls[entry.index] || ""; cache: false }
                Rectangle {
                    readonly property bool lit: side.view.current === entry.index || entry.activeFocus
                    anchors { fill: parent; margins: lit ? -3 : -1 }
                    color: "transparent"
                    radius: lit ? 3 : 1
                    border.width: lit ? 2 : 1
                    border.color: lit ? window.ink : window.line
                }
            }
            Txt { anchors { top: paper.bottom; topMargin: 3; horizontalCenter: parent.horizontalCenter } text: entry.index + 1; font.pixelSize: 12; color: window.muted }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: side.view.go(entry.index) }
        }
    }
    ListView {
        visible: !small.visible
        anchors { fill: parent; topMargin: 50; leftMargin: 6; rightMargin: 6 }
        clip: true
        model: side.contents
        boundsBehavior: Flickable.StopAtBounds
        delegate: Rectangle {
            id: heading
            required property var modelData
            width: ListView.view.width
            height: 30
            radius: 8
            color: over.containsMouse ? window.tonal : "transparent"
            border.width: activeFocus ? 2 : 0
            border.color: window.ink
            activeFocusOnTab: true
            Accessible.role: Accessible.Button
            Accessible.name: modelData.title
            function go() { if (modelData.page !== null) side.view.go(modelData.page) }
            Keys.onReturnPressed: go()
            Txt {
                x: 8 + 12 * heading.modelData.level
                width: parent.width - x - 8
                anchors.verticalCenter: parent.verticalCenter
                text: heading.modelData.title
                font.pixelSize: 12
            }
            MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: heading.go() }
        }
    }
}
