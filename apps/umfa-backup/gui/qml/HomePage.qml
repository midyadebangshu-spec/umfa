import QtQuick

// The chosen drive, when it was last backed up to, and backing up
Item {
    id: page
    readonly property var drive: window.reading.drive || ({})
    readonly property bool there: drive.there === true
    readonly property bool idle: window.working === ""
    readonly property string last: window.reading.last || ""
    property bool leaving: false
    onVisibleChanged: leaving = false

    Column {
        width: Math.min(page.width, 600)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 12

        Panel {
            width: parent.width
            Item {
                width: parent.width
                height: 62
                Txt { x: 20; y: 13; width: parent.width - 40; text: page.drive.name || ""; font.pixelSize: 15; font.weight: Font.DemiBold }
                Txt { x: 20; y: 35; text: !page.there ? "Not plugged in" : page.drive.free ? page.drive.free + " free of " + page.drive.size : "Plugged in"; color: window.muted; font.pixelSize: 12 }
                Txt { anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter } text: window.reading.protected ? "Password protected" : "No password"; color: window.muted; font.pixelSize: 12 }
            }
            Item {
                width: parent.width
                height: 78
                Rectangle { x: 20; width: parent.width - 40; height: 1; color: window.line }
                Txt { x: 20; y: 16; text: "Last backed up"; color: window.muted; font.pixelSize: 12 }
                Txt { x: 20; y: 36; text: page.last ? window.when(page.last) : page.there ? "Not yet" : "Plug in the drive to see"; font.pixelSize: 22; font.weight: Font.DemiBold }
            }
            Item {
                width: parent.width
                height: window.working === "backup" ? 82 : 62
                Bar { visible: window.working === "backup"; x: 20; y: 8; width: parent.width - 40; title: "Backing up" }
                Row {
                    visible: window.working !== "backup"
                    x: 20
                    y: 8
                    spacing: 10
                    Button { text: "Back up now"; main: true; enabled: page.there && page.idle; onClicked: window.backUp() }
                    Button { text: "Bring files back"; enabled: page.there && page.idle && (window.reading.dates || []).length > 0; onClicked: window.bring() }
                }
            }
        }

        Panel {
            width: parent.width
            Item {
                width: parent.width
                height: 52
                Txt { x: 20; y: 8; text: "Back up every day"; font.weight: Font.DemiBold }
                Txt { x: 20; y: 28; text: window.reading.daily ? "By itself, while the drive is plugged in" : "Only when you press Back up now"; color: window.muted; font.pixelSize: 12 }
                Toggle { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } Accessible.name: "Back up every day"; on: window.reading.daily === true; enabled: page.idle; onFlipped: on => window.setDaily(on) }
            }
        }

        Txt {
            width: parent.width
            wrapMode: Text.WordWrap
            color: window.muted
            font.pixelSize: 12
            text: page.there ? "Your Home folder is copied, without caches, Trash and apps you can download again. Old backups are thinned out by themselves."
                : "Plug in " + (page.drive.name || "the drive") + " to back up or to bring files back."
        }

        Row {
            visible: !page.leaving
            Button { text: "Use another drive"; enabled: page.idle; onClicked: page.leaving = true }
        }
        Panel {
            width: parent.width
            visible: page.leaving
            Item {
                width: parent.width
                height: 62
                Txt { x: 20; y: 13; text: "Stop using this drive?"; font.weight: Font.DemiBold }
                Txt { x: 20; y: 34; width: parent.width - 240; text: "Its backups stay on it. Their password is forgotten here."; color: window.muted; font.pixelSize: 12 }
                Row {
                    anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                    spacing: 8
                    Button { text: "Cancel"; onClicked: page.leaving = false }
                    Button { text: "Stop using it"; enabled: page.idle; onClicked: { page.leaving = false; window.leave() } }
                }
            }
        }
    }
}
