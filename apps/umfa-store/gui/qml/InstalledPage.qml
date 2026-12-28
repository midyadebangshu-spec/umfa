import QtQuick

// What is installed, by where it came from
Page {
    id: page
    readonly property var shelves: JSON.parse(backend.shelves || '{"groups":[],"system":[],"count":0}')
    property bool all: false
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
            spacing: 8
            Txt { text: "Installed"; font.pixelSize: 28; font.weight: Font.DemiBold }
            Txt { visible: page.shelves.count === 0; text: "No apps are installed from here yet."; color: window.muted }
            Repeater {
                model: page.shelves.groups
                Column {
                    id: shelf
                    required property var modelData
                    width: column.width
                    spacing: 8
                    Item { width: 1; height: 8 }
                    Txt { text: shelf.modelData.title; font.pixelSize: 18; font.weight: Font.DemiBold }
                    Txt { visible: shelf.modelData.title === "From Debian"; text: "Sizes leave out the libraries apps share."; color: window.muted; font.pixelSize: 12 }
                    Grid {
                        columns: 2
                        columnSpacing: 12
                        rowSpacing: 4
                        Repeater {
                            model: shelf.modelData.rows
                            AppRow {
                                required property var modelData
                                width: (column.width - 12) / 2
                                appId: modelData.id
                                name: modelData.name
                                summary: modelData.summary
                                icon: modelData.icon
                                size: modelData.size || ""
                            }
                        }
                    }
                }
            }
            Item { width: 1; height: 8 }
            Rectangle { width: parent.width; height: 1; color: window.line; visible: page.shelves.system.length > 0 }
            Pill {
                quiet: true
                visible: page.shelves.system.length > 0
                text: page.all ? "Hide system tools" : "Show system tools (" + page.shelves.system.length + ")"
                onClicked: page.all = !page.all
            }
            Grid {
                columns: 2
                columnSpacing: 12
                rowSpacing: 4
                visible: page.all
                Repeater {
                    model: page.all ? page.shelves.system : []
                    AppRow {
                        required property var modelData
                        width: (column.width - 12) / 2
                        appId: modelData.id
                        name: modelData.name
                        summary: modelData.summary
                        icon: modelData.icon
                        size: modelData.size || ""
                    }
                }
            }
        }
    }
}
