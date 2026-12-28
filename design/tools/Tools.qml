import QtQuick
import QtQuick.Window

// A mock-up of Umfa Tools (docs/TOOL-CARDS.md): a picture of the screens, nothing runs.
// Usage: qml Tools.qml -- <list|card|working> <dark|light> <picture to save>
Window {
    id: window
    width: 900
    height: 640
    visible: true
    title: "Umfa Tools"
    color: paper

    readonly property var words: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property string page: words[0] || "card"
    readonly property bool night: words[1] !== "light"
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color line: night ? "#242935" : "#E9EBEF"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: "#FFCC00"
    readonly property bool working: page === "working"

    Timer {
        running: window.words.length > 2
        interval: 900
        onTriggered: window.contentItem.grabToImage(picture => { picture.saveToFile(window.words[2]); Qt.quit() })
    }

    // In the content, not only the window, so a saved picture has it
    Rectangle { anchors.fill: parent; color: window.paper }

    component Txt: Text {
        color: window.ink
        font.family: "Inter"
        font.pixelSize: 13
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }
    component Capsule: Rectangle {
        property string text: ""
        property bool main: false
        implicitWidth: Math.max(86, word.implicitWidth + 30)
        implicitHeight: 30
        radius: height / 2
        color: main ? window.accent : window.tonal
        Txt { id: word; anchors.centerIn: parent; text: parent.text; font.weight: Font.DemiBold; font.pixelSize: 12; color: parent.main ? "#14151A" : window.ink }
    }
    component Surface: Rectangle {
        radius: 14
        color: window.card
        border.width: 1
        border.color: window.edge
    }

    // ---- The list of jobs: one narrow column in the middle ----
    Item {
        width: 520
        height: parent.height
        anchors.horizontalCenter: parent.horizontalCenter
        visible: window.page === "list"

        Txt { y: 16; anchors.horizontalCenter: parent.horizontalCenter; text: "Umfa Tools"; font.pixelSize: 22; font.weight: Font.DemiBold }
        Rectangle {
            y: 56
            width: parent.width; height: 34; radius: 17
            color: window.tonal
            Txt { x: 16; anchors.verticalCenter: parent.verticalCenter; text: "Search jobs, or drop a file here"; color: window.muted }
        }

        Column {
            y: 102
            width: parent.width
            spacing: 8
            Repeater {
                model: [
                    ["Video and sound", [["MP4", "Convert a video", "A copy that plays on more devices"],
                                         ["720p", "Make a video smaller", "A smaller picture, a smaller file"],
                                         ["CUT", "Cut a piece out of a video", "Keep only the part you want"],
                                         ["♪", "Save the sound from a video", "As an MP3 or M4A file"],
                                         ["MP3", "Convert a sound file", "To a format that plays anywhere"]]],
                    ["Pictures and PDF", [["IMG", "Make pictures smaller", "Many at once, for sending"],
                                          ["PDF", "Join PDF files", "Several files into one"],
                                          ["1·2", "Split a PDF into pages", "One file for each page"],
                                          ["PNG", "Turn PDF pages into pictures", "PNG or JPEG"],
                                          ["KB", "Make a PDF smaller", "For uploads and email"]]]
                ]
                Column {
                    id: group
                    required property var modelData
                    width: parent.width
                    spacing: 6
                    Txt { x: 4; text: group.modelData[0]; font.weight: Font.DemiBold }
                    Surface {
                        width: parent.width
                        height: rows.height + 8
                        Column {
                            id: rows
                            x: 4; y: 4
                            width: parent.width - 8
                            Repeater {
                                model: group.modelData[1]
                                Item {
                                    required property var modelData
                                    required property int index
                                    width: rows.width
                                    height: 45
                                    Rectangle {
                                        x: 10; anchors.verticalCenter: parent.verticalCenter
                                        width: 40; height: 30; radius: 8
                                        color: window.tonal
                                        Txt { anchors.centerIn: parent; text: modelData[0]; font.pixelSize: 12; font.weight: Font.DemiBold; color: window.muted }
                                    }
                                    Txt { x: 62; y: 6; width: parent.width - 90; text: modelData[1]; font.weight: Font.Medium }
                                    Txt { x: 62; y: 24; width: parent.width - 90; text: modelData[2]; font.pixelSize: 12; color: window.muted }
                                    Txt { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } text: "›"; font.pixelSize: 18; color: window.muted }
                                    Rectangle { visible: index > 0; x: 62; width: parent.width - 72; height: 1; color: window.line }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // ---- One card: the same column, in the middle both ways ----
    Item {
        id: job
        width: 520
        height: 530
        anchors.centerIn: parent
        visible: window.page !== "list"

        Capsule { text: "‹"; implicitWidth: 30 }
        Txt { y: 2; anchors.horizontalCenter: parent.horizontalCenter; text: "Convert a video"; font.pixelSize: 22; font.weight: Font.DemiBold }
        Txt { y: 36; anchors.horizontalCenter: parent.horizontalCenter; text: "Makes a copy that plays on more devices"; color: window.muted }

        Surface {
            id: fields
            y: 72
            width: parent.width
            height: 236
            opacity: window.working ? 0.5 : 1

            component Name: Txt { x: 18; verticalAlignment: Text.AlignVCenter }
            component Small: Txt { font.pixelSize: 12; color: window.muted }
            component Rule: Rectangle { x: 18; width: 484; height: 1; color: window.line }

            Name { y: 4; height: 58; text: "Video" }
            Txt { x: 112; y: 15; text: "Holiday clip.mov" }
            Small { x: 112; y: 35; text: "4 min 12 s, 1.2 GB" }
            Capsule { x: 420; y: 18; text: "Change" }
            Rule { y: 62 }

            Name { y: 62; height: 62; text: "Quality" }
            Rectangle {
                x: 112; y: 82; width: 390; height: 4; radius: 2
                color: window.tonal
                Rectangle { width: parent.width * 0.5; height: 4; radius: 2; color: window.muted }
                Rectangle { x: parent.width * 0.5 - 8; y: -6; width: 16; height: 16; radius: 8; color: "#FFFFFF"; border.width: 1; border.color: "#33000000" }
            }
            Small { x: 112; y: 98; text: "Smaller file" }
            Small { anchors { right: parent.right; rightMargin: 18 } y: 98; text: "Better picture" }
            Rule { y: 124 }

            Name { y: 124; height: 46; text: "Sound" }
            Rectangle { x: 112; y: 138; width: 18; height: 18; radius: 5; color: "transparent"; border.width: 2; border.color: window.muted }
            Txt { x: 140; y: 124; height: 46; verticalAlignment: Text.AlignVCenter; text: "Leave out the sound" }
            Rule { y: 170 }

            Name { y: 170; height: 62; text: "Save as" }
            Rectangle {
                x: 112; y: 179; width: 296; height: 28; radius: 14
                color: window.tonal
                Txt { x: 12; width: parent.width - 24; anchors.verticalCenter: parent.verticalCenter; text: "Holiday clip converted.mp4" }
            }
            Small { x: 124; y: 212; text: "in Videos" }
            Capsule { x: 420; y: 178; text: "Change" }
        }

        Txt { x: 4; y: 322; text: "The command this runs"; color: window.muted; font.pixelSize: 12 }
        Surface {
            y: 342
            width: parent.width
            height: 72
            Text {
                x: 18
                width: 390
                anchors.verticalCenter: parent.verticalCenter
                color: window.muted
                font.family: "monospace"
                font.pixelSize: 12
                wrapMode: Text.Wrap
                text: "ffmpeg -nostdin -protocol_whitelist file -i \"Holiday clip.mov\" -c:v libx264 -crf 23 -c:a aac \"Holiday clip converted.mp4\""
            }
            Capsule { x: 420; anchors.verticalCenter: parent.verticalCenter; text: "Copy" }
        }

        // Ready to start
        Item {
            visible: !window.working
            y: 440
            width: parent.width
            Capsule { anchors.horizontalCenter: parent.horizontalCenter; main: true; text: "Convert"; implicitWidth: 220; implicitHeight: 36 }
            Txt { y: 50; anchors.horizontalCenter: parent.horizontalCenter; text: "82 GB free. Your video is not changed."; color: window.muted; font.pixelSize: 12 }
        }
        // At work
        Item {
            visible: window.working
            y: 440
            width: parent.width
            Txt { x: 4; text: "Converting"; font.weight: Font.DemiBold }
            Txt { anchors { right: parent.right; rightMargin: 4 } text: "43%, about 2 minutes left"; color: window.muted; font.pixelSize: 12 }
            Rectangle {
                y: 26
                width: parent.width; height: 6; radius: 3
                color: window.tonal
                Rectangle { width: parent.width * 0.43; height: 6; radius: 3; color: window.accent }
            }
            Capsule { y: 50; anchors.horizontalCenter: parent.horizontalCenter; text: "Cancel"; implicitWidth: 120 }
        }
    }
}
