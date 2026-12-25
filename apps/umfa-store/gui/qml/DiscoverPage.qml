import QtQuick

Page {
    Flickable {
        anchors.fill: parent
        contentHeight: column.height + 56
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: column
            x: window.margin
            y: 24
            width: window.inner
            Hero { width: parent.width }
            Item { width: 1; height: 28 }
            Txt { visible: window.home.popular.length > 0; text: "Popular on Flathub"; font.pixelSize: 18; font.weight: Font.DemiBold }
            Item { width: 1; height: 8 }
            Grid {
                columns: 2
                columnSpacing: 12
                rowSpacing: 4
                Repeater {
                    model: window.home.popular
                    AppRow {
                        required property var modelData
                        width: (column.width - 12) / 2
                        appId: modelData.id
                        name: modelData.name
                        summary: modelData.summary
                        icon: modelData.icon
                    }
                }
            }
        }
    }
}
