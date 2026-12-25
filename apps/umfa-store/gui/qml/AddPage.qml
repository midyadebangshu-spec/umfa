import QtQuick

// Apps from a file, from GitHub, or from a maker's own repository
Page {
    Flickable {
        anchors.fill: parent
        contentHeight: adding.height + 80
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: adding
            x: window.margin
            y: 24
            width: Math.min(640, window.inner)
            spacing: 12
            Txt { text: "Add an app"; font.pixelSize: 28; font.weight: Font.DemiBold }
            Item { width: 1; height: 4 }
            Panel {
                Column {
                    x: 20
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 4
                    Txt { text: "From a file"; font.weight: Font.DemiBold }
                    Txt { text: "A .deb or AppImage you downloaded"; color: window.muted }
                }
                Pill { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } text: "Choose a file"; enabled: !backend.busy; onClicked: backend.chooseFile() }
            }
            Panel {
                height: github.height + 32
                Column {
                    id: github
                    x: 20
                    y: 16
                    width: parent.width - 36
                    spacing: 10
                    Txt { text: "From GitHub"; font.weight: Font.DemiBold }
                    Row {
                        spacing: 12
                        Field {
                            id: link
                            width: github.width - 128
                            label: "Project address on GitHub"
                            hint: "https://github.com/owner/project"
                            onAccepted: backend.lookUpLink(text)
                        }
                        Pill { anchors.verticalCenter: parent.verticalCenter; implicitWidth: 116; text: "Look it up"; enabled: link.text !== "" && !backend.busy; onClicked: backend.lookUpLink(link.text) }
                    }
                }
            }
            Panel {
                height: places.height + 32
                Column {
                    id: places
                    x: 20
                    y: 16
                    width: parent.width - 36
                    spacing: 10
                    property bool open: false
                    Item {
                        width: parent.width
                        height: 40
                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 4
                            Txt { text: "Software sources"; font.weight: Font.DemiBold }
                            Txt { text: "A maker's own repository, kept up to date with the system"; color: window.muted }
                        }
                        Pill { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: places.open ? "Close" : "Add a source"; onClicked: places.open = !places.open }
                    }
                    Repeater {
                        model: window.added
                        Item {
                            id: one
                            required property var modelData
                            width: places.width
                            height: 48
                            Rectangle { width: parent.width; height: 1; color: window.line }
                            Column {
                                anchors.verticalCenter: parent.verticalCenter
                                width: parent.width - 112
                                spacing: 2
                                Txt { width: parent.width; text: one.modelData.address }
                                Txt { width: parent.width; text: one.modelData.suite; color: window.muted; font.pixelSize: 12 }
                            }
                            Pill { anchors { right: parent.right; verticalCenter: parent.verticalCenter } implicitHeight: 30; text: "Remove"; onClicked: backend.removeSource(one.modelData.name) }
                        }
                    }
                    Column {
                        visible: places.open
                        width: parent.width
                        spacing: 8
                        Txt { text: "The maker's install instructions list these."; color: window.muted; font.pixelSize: 12 }
                        Field { id: address; width: parent.width; label: "Repository address"; hint: "Address, like https://example.com/apt" }
                        Row {
                            spacing: 8
                            Field { id: suite; width: (places.width - 8) / 2; label: "Distribution"; hint: "Distribution, like stable or noble" }
                            Field { id: parts; width: (places.width - 8) / 2; label: "Components"; hint: "Components, like main" }
                        }
                        Field { id: key; width: parent.width; label: "Signing key address"; hint: "Signing key, like https://example.com/key.asc" }
                        Pill { text: "Check"; enabled: address.text !== "" && !backend.busy; onClicked: backend.lookUpSource(address.text, suite.text, parts.text, key.text) }
                    }
                }
            }
            Txt { visible: backend.busy; text: "Looking…"; color: window.muted }
        }
    }
}
