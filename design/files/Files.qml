import QtQuick
import QtQuick.Controls.impl

// Dolphin, tidied: what settings and a theme can make of it. A drawing to be
// looked at, with made-up files; it is not Dolphin and nothing in it works.
Item {
    id: app
    width: 900
    height: 640
    property bool dark: true

    readonly property color paper: dark ? "#0E1014" : "#FFFFFF"
    readonly property color card: dark ? "#171A22" : "#F5F6F8"
    readonly property color tonal: dark ? "#242A36" : "#E6E8ED"
    // The selection of UmfaDark and UmfaLight, and the text on it
    readonly property color chosen: dark ? "#414856" : "#C2C7D1"
    readonly property color chosenInk: dark ? "#FFFFFF" : "#14151A"
    readonly property color line: dark ? "#242935" : "#E2E4E9"
    readonly property color ink: dark ? "#F1F3F6" : "#14151A"
    readonly property color muted: dark ? "#9BA3AF" : "#5F6673"

    component Txt: Text { color: app.ink; font.family: "Inter"; font.pixelSize: 13; elide: Text.ElideRight }
    component Ico: IconImage {
        property string pic
        width: 16; height: 16; sourceSize: Qt.size(16, 16)
        source: pic ? "icons/" + pic + ".svg" : ""
        color: app.muted
    }
    component Press: Item {
        property string name
        property bool on: false
        property bool off: false
        width: 32; height: 32
        Rectangle { anchors.fill: parent; radius: 9; color: app.tonal; visible: parent.on }
        Ico { anchors.centerIn: parent; width: 18; height: 18; sourceSize: Qt.size(18, 18); pic: parent.name; color: app.ink; opacity: parent.off ? 0.35 : 1 }
    }
    // A folder, or a sheet with its kind's colour
    component Kind: Item {
        property string kind
        width: 22; height: 22
        Item {
            anchors.fill: parent
            visible: parent.kind === "folder"
            Rectangle { x: 1; y: 3; width: 9; height: 6; radius: 2; color: "#C98A1B" }
            Rectangle { x: 1; y: 6; width: 20; height: 13; radius: 3; color: "#E5A52C" }
        }
        Rectangle {
            visible: parent.kind !== "folder"
            x: 3; y: 1; width: 16; height: 20; radius: 3
            color: parent.kind === "pdf" ? "#D0503F" : parent.kind === "picture" ? "#3F8F6B" : parent.kind === "sheet" ? "#2F8A4C"
                 : parent.kind === "video" ? "#7357B8" : parent.kind === "zip" ? "#7A818E" : "#3C72C4"
            Txt {
                anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: 2
                text: ({ pdf: "PDF", picture: "JPG", sheet: "XLS", video: "MP4", zip: "ZIP", text: "DOC" })[parent.parent.kind] || ""
                color: "#FFFFFF"; font.pixelSize: 6; font.weight: Font.DemiBold
            }
        }
    }

    Rectangle { anchors.fill: parent; color: app.paper }

    // Places, as Umfa would order them
    Rectangle {
        id: side
        width: 188; height: parent.height
        color: app.card
        Column {
            x: 10; y: 12; width: 168; spacing: 2
            Repeater {
                model: [["home", "Home"], ["screen", "Desktop"], ["document", "Documents"], ["download", "Downloads"],
                        ["picture", "Pictures"], ["music", "Music"], ["video", "Videos"], ["bin", "Bin"], ["", "Devices"],
                        ["disk", "This computer"], ["usb", "SanDisk stick"], ["", "Network"], ["network", "Shared folders"]]
                delegate: Item {
                    required property var modelData
                    readonly property bool head: modelData[0] === ""
                    readonly property bool here: modelData[1] === "Documents"
                    width: 168; height: head ? 38 : modelData[1] === "This computer" ? 42 : 33
                    Rectangle { anchors.fill: parent; radius: 10; color: app.chosen; visible: parent.here }
                    Txt { visible: parent.head; x: 10; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: parent.modelData[1]; color: app.muted; font.pixelSize: 12 }
                    Ico { visible: !parent.head; x: 10; y: 9; pic: parent.modelData[0]; color: parent.here ? app.chosenInk : app.muted }
                    Txt { visible: !parent.head; x: 36; y: 8; width: parent.width - 44; text: parent.modelData[1]; color: parent.here ? app.chosenInk : app.ink; font.weight: parent.here ? Font.DemiBold : Font.Normal }
                    // How full it is
                    Rectangle { visible: parent.modelData[1] === "This computer"; x: 36; y: 30; width: 118; height: 3; radius: 2; color: app.line
                        Rectangle { width: parent.width * 0.58; height: 3; radius: 2; color: app.muted } }
                }
            }
        }
    }

    // One row of buttons: no menu bar, no captions
    Item {
        id: bar
        x: side.width; width: parent.width - x; height: 52
        Row {
            x: 10; y: 10; spacing: 2
            Press { name: "left" }
            Press { name: "right"; off: true }
        }
        Rectangle {
            x: 82; y: 10; width: parent.width - x - 160; height: 32; radius: 16; color: app.card
            Row {
                x: 14; height: 32; spacing: 7
                Txt { anchors.verticalCenter: parent.verticalCenter; text: "Home"; color: app.muted }
                Txt { anchors.verticalCenter: parent.verticalCenter; text: "›"; color: app.muted }
                Txt { anchors.verticalCenter: parent.verticalCenter; text: "Documents"; font.weight: Font.DemiBold }
            }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 10; y: 10; spacing: 2
            Press { name: "search" }
            Press { name: "icons" }
            Press { name: "list"; on: true }
            Press { name: "menu" }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: app.line }
    }

    // The files
    Item {
        id: files
        x: side.width + 10; y: bar.height; width: parent.width - side.width - 20; height: parent.height - bar.height - 34
        readonly property var cols: [40, width - 330, width - 200, width - 14]
        Item {
            width: parent.width; height: 30
            Txt { x: 40; anchors.verticalCenter: parent.verticalCenter; text: "Name"; font.pixelSize: 12; color: app.muted }
            Ico { x: 80; anchors.verticalCenter: parent.verticalCenter; width: 12; height: 12; sourceSize: Qt.size(12, 12); pic: "up" }
            Txt { x: files.cols[1]; anchors.verticalCenter: parent.verticalCenter; text: "Modified"; font.pixelSize: 12; color: app.muted }
            Txt { x: files.cols[2]; anchors.verticalCenter: parent.verticalCenter; text: "Type"; font.pixelSize: 12; color: app.muted }
            Txt { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; text: "Size"; font.pixelSize: 12; color: app.muted }
        }
        Column {
            y: 32; width: parent.width
            Repeater {
                model: [["folder", "Bills", "Today, 09:14", "Folder", "12 items"],
                        ["folder", "Recipes", "Yesterday", "Folder", "31 items"],
                        ["folder", "School", "4 December", "Folder", "8 items"],
                        ["folder", "Work", "28 November", "Folder", "54 items"],
                        ["pdf", "Electricity bill.pdf", "Today, 09:12", "PDF file", "214 kB"],
                        ["sheet", "Household budget.xlsx", "Yesterday", "Spreadsheet", "48 kB"],
                        ["text", "Letter to the school.docx", "21 December", "Word file", "26 kB"],
                        ["zip", "Old papers.zip", "18 December", "Zip archive", "38.2 MB"],
                        ["picture", "Passport photo.jpg", "12 December", "JPEG picture", "2.4 MB"],
                        ["video", "School play.mp4", "6 December", "MP4 video", "412 MB"],
                        ["pdf", "Train tickets.pdf", "2 December", "PDF file", "96 kB"]]
                delegate: Item {
                    required property var modelData
                    required property int index
                    readonly property bool picked: index === 4
                    width: files.width; height: 36
                    Rectangle { anchors.fill: parent; anchors.topMargin: 1; anchors.bottomMargin: 1; radius: 9; color: app.chosen; visible: parent.picked }
                    Kind { x: 8; anchors.verticalCenter: parent.verticalCenter; kind: parent.modelData[0] }
                    Txt { x: 40; width: files.cols[1] - 52; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[1]; color: parent.picked ? app.chosenInk : app.ink }
                    Txt { x: files.cols[1]; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[2]; font.pixelSize: 12; color: parent.picked ? app.chosenInk : app.muted }
                    Txt { x: files.cols[2]; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[3]; font.pixelSize: 12; color: parent.picked ? app.chosenInk : app.muted }
                    Txt { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[4]; font.pixelSize: 12; color: parent.picked ? app.chosenInk : app.muted }
                }
            }
        }
    }

    // Count, icon size and room left
    Item {
        x: side.width; y: parent.height - 34; width: parent.width - side.width; height: 34
        Rectangle { width: parent.width; height: 1; color: app.line }
        Txt { x: 18; anchors.verticalCenter: parent.verticalCenter; text: "Electricity bill.pdf selected (214 kB)"; font.pixelSize: 12; color: app.muted }
        Rectangle { x: parent.width - 250; anchors.verticalCenter: parent.verticalCenter; width: 90; height: 4; radius: 2; color: app.line
            Rectangle { x: 26; y: -4; width: 12; height: 12; radius: 6; color: app.muted } }
        Txt { anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; text: "48 GB free of 118 GB"; font.pixelSize: 12; color: app.muted }
    }
}
