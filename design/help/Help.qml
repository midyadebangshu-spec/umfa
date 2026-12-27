import QtQuick
import QtQuick.Controls.impl

// Umfa Help: the design of the troubleshooting app. These are its screens with
// made-up faults, to be looked at; nothing in them works yet.
Item {
    id: app
    width: 900
    height: 640
    clip: true

    property string screen: "home"      // home, sound, internet, space or updates
    property bool dark: true

    readonly property color paper: dark ? "#0E1014" : "#FFFFFF"
    readonly property color card: dark ? "#171A22" : "#F5F6F8"
    readonly property color tonal: dark ? "#242A36" : "#E6E8ED"
    readonly property color line: dark ? "#2A303D" : "#DDE0E6"
    readonly property color ink: dark ? "#F1F3F6" : "#14151A"
    readonly property color muted: dark ? "#9BA3AF" : "#5F6673"
    readonly property color broken: dark ? "#FF7A7A" : "#B3261E"
    readonly property color accent: "#FFCC00"
    readonly property var faults: ({ home: ["sound", "space"], sound: ["sound"], internet: ["internet"], space: ["space"], updates: ["updates"] })[screen]

    component Txt: Text { color: app.ink; font.family: "Inter"; font.pixelSize: 13; wrapMode: Text.WordWrap }
    component Ico: IconImage {
        property string pic
        property int across: 16
        width: across; height: across; sourceSize: Qt.size(across, across)
        source: pic ? "icons/" + pic + ".svg" : ""
        color: app.muted
    }
    component Heading: Txt { font.pixelSize: 22; font.weight: Font.DemiBold }
    component Button: Rectangle {
        id: button
        property string label
        property bool main: false
        width: words.implicitWidth + 36; height: 34; radius: 17
        color: main ? app.accent : app.tonal
        Txt { id: words; anchors.centerIn: parent; text: button.label; color: button.main ? "#14151A" : app.ink; font.weight: Font.DemiBold }
    }
    // The way something travels, and where it stops
    component Way: Item {
        id: way
        property var stops: []          // [picture, name, how it is, "ok", "bad" or "off"]
        width: 648; height: 108
        function middle(i) { return 60 + i * (width - 120) / Math.max(1, stops.length - 1) }
        Repeater {
            model: way.stops.length - 1
            delegate: Item {
                required property int index
                readonly property string kind: way.stops[index + 1][3]
                x: way.middle(index) + 32; y: 24; width: way.middle(index + 1) - way.middle(index) - 64; height: 2
                Rectangle { visible: parent.kind === "ok"; width: parent.width; height: 2; radius: 1; color: app.muted }
                // Cut in the middle
                Rectangle { visible: parent.kind === "bad"; width: parent.width / 2 - 12; height: 2; radius: 1; color: app.muted }
                Rectangle { visible: parent.kind === "bad"; x: parent.width / 2 + 12; width: parent.width / 2 - 12; height: 2; radius: 1; color: app.line }
                Ico { visible: parent.kind === "bad"; x: parent.width / 2 - 7; y: -6; across: 14; pic: "cross"; color: app.broken }
                Row {
                    visible: parent.kind === "off"; spacing: 6
                    Repeater { model: Math.floor((way.middle(1) - way.middle(0) - 64) / 12); Rectangle { width: 6; height: 2; radius: 1; color: app.line } }
                }
            }
        }
        Repeater {
            model: way.stops
            delegate: Item {
                required property var modelData
                required property int index
                x: way.middle(index) - 70; width: 140
                Rectangle {
                    x: 45; width: 50; height: 50; radius: 25
                    color: parent.modelData[3] === "ok" ? app.tonal : "transparent"
                    border.width: parent.modelData[3] === "ok" ? 0 : 2
                    border.color: parent.modelData[3] === "bad" ? app.broken : app.line
                    Ico { anchors.centerIn: parent; across: 22; pic: parent.parent.modelData[0]
                          color: parent.parent.modelData[3] === "bad" ? app.broken : parent.parent.modelData[3] === "off" ? app.muted : app.ink }
                }
                Txt { y: 62; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: parent.modelData[1]; font.weight: Font.DemiBold
                      color: parent.modelData[3] === "off" ? app.muted : app.ink }
                Txt { y: 82; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: parent.modelData[2]; font.pixelSize: 12
                      color: parent.modelData[3] === "bad" ? app.broken : app.muted }
            }
        }
    }

    Rectangle { anchors.fill: parent; color: app.paper }

    Rectangle {
        id: side
        width: 188; height: parent.height
        color: app.card
        Column {
            x: 10; y: 12; width: 168; spacing: 2
            Repeater {
                model: [["home", "overview", "Overview"], ["sound", "sound", "Sound"], ["internet", "internet", "Internet"],
                        ["space", "space", "Disk space"], ["updates", "update", "Updates"]]
                delegate: Item {
                    required property var modelData
                    readonly property bool here: modelData[0] === app.screen
                    width: 168; height: 36
                    Rectangle { anchors.fill: parent; radius: 18; color: app.tonal; visible: parent.here }
                    Ico { x: 14; anchors.verticalCenter: parent.verticalCenter; pic: parent.modelData[1]; color: parent.here ? app.ink : app.muted }
                    Txt { x: 40; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[2]; font.weight: parent.here ? Font.DemiBold : Font.Normal }
                    Rectangle { visible: app.faults.indexOf(parent.modelData[0]) >= 0; x: parent.width - 18; anchors.verticalCenter: parent.verticalCenter; width: 7; height: 7; radius: 4; color: app.broken }
                }
            }
        }
        Txt { x: 20; width: 150; anchors.bottom: parent.bottom; anchors.bottomMargin: 16; text: "Nothing about you is sent."; font.pixelSize: 12; color: app.muted }
    }

    Item {
        id: page
        x: side.width + 32; y: 28; width: parent.width - side.width - 64; height: parent.height - 56

        // Everything at a glance
        Item {
            anchors.fill: parent
            visible: app.screen === "home"
            Heading { text: "Two things need a look" }
            Txt { y: 34; text: "Checked just now."; color: app.muted }
            Button { anchors.right: parent.right; y: 4; label: "Check again" }
            Rectangle {
                y: 70; width: parent.width; height: 4 * 64 + 8; radius: 14; color: app.card
                Column {
                    y: 4; width: parent.width
                    Repeater {
                        model: [["sound", "Sound", "Nothing can be heard: sound is going to your screen", "bad"],
                                ["space", "Disk space", "Only 9 GB left of 118 GB", "bad"],
                                ["internet", "Internet", "Working", "ok"],
                                ["update", "Updates", "Up to date. Last updated on 24 December", "ok"]]
                        delegate: Item {
                            required property var modelData
                            required property int index
                            readonly property bool wrong: modelData[3] === "bad"
                            width: parent.width; height: 64
                            Rectangle { visible: parent.index > 0; x: 62; width: parent.width - 62; height: 1; color: app.line }
                            Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 36; height: 36; radius: 18; color: app.tonal
                                        Ico { anchors.centerIn: parent; across: 18; pic: parent.parent.modelData[0]; color: parent.parent.wrong ? app.broken : app.ink } }
                            Txt { x: 62; y: 13; text: parent.modelData[1]; font.weight: Font.DemiBold }
                            Txt { x: 62; y: 34; text: parent.modelData[2]; font.pixelSize: 12; color: parent.wrong ? app.broken : app.muted }
                            Button { visible: parent.wrong; anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "See why"; main: parent.index === 0 }
                            Ico { visible: !parent.wrong; anchors.right: parent.right; anchors.rightMargin: 24; anchors.verticalCenter: parent.verticalCenter; across: 18; pic: "tick" }
                        }
                    }
                }
            }
            Rectangle {
                y: 70 + 264 + 16; width: parent.width; height: 68; radius: 14; color: "transparent"; border.color: app.line
                Txt { x: 18; y: 15; text: "Something else is wrong?"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 37; text: "Go back to how this computer was on an earlier day."; font.pixelSize: 12; color: app.muted }
                Button { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "Open Restore" }
            }
        }

        Item {
            anchors.fill: parent
            visible: app.screen === "sound"
            Heading { text: "No sound from your speakers" }
            Way { y: 62; stops: [["note", "Music", "Playing", "ok"], ["volume", "Volume", "70%", "ok"],
                                  ["screen", "Goes to", "Your screen", "bad"], ["speaker", "Speakers", "Getting nothing", "off"]] }
            Rectangle {
                y: 206; width: parent.width; height: 142; radius: 14; color: app.card
                Txt { x: 20; y: 18; width: parent.width - 40; text: "Sound is being sent to your screen instead of your speakers."; font.weight: Font.DemiBold }
                Txt { x: 20; y: 44; width: parent.width - 40; text: "This often happens after plugging in an HDMI cable."; color: app.muted }
                Row { x: 20; y: 88; spacing: 10
                    Button { label: "Use the speakers"; main: true }
                    Button { label: "Play a test sound" }
                }
            }
            Txt { y: 366; text: "You can switch back in Settings, under Sound."; font.pixelSize: 12; color: app.muted }
        }

        // Nothing Umfa can fix, so it says so and says what to do
        Item {
            anchors.fill: parent
            visible: app.screen === "internet"
            Heading { text: "No internet" }
            Way { y: 62; stops: [["computer", "This computer", "Fine", "ok"], ["wifi", "Wi-Fi", "Joined to Home", "ok"],
                                  ["router", "Router", "Answering", "ok"], ["internet", "Internet", "Not reached", "bad"]] }
            Rectangle {
                y: 206; width: parent.width; height: 242; radius: 14; color: app.card
                Txt { x: 20; y: 18; width: parent.width - 40; text: "Your router is not getting the internet. This computer is fine."; font.weight: Font.DemiBold }
                Txt { x: 20; y: 44; text: "Umfa cannot fix this from here. Try these:"; color: app.muted }
                Column { x: 20; y: 76; spacing: 10
                    Repeater {
                        model: ["Unplug the router and wait half a minute.", "Plug it in again and wait two minutes.", "Still nothing? Call your internet company."]
                        delegate: Item {
                            required property string modelData
                            required property int index
                            width: 500; height: 26
                            Rectangle { width: 26; height: 26; radius: 13; color: app.tonal
                                        Txt { anchors.centerIn: parent; text: parent.parent.index + 1; font.pixelSize: 12; font.weight: Font.DemiBold } }
                            Txt { x: 38; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData }
                        }
                    }
                }
                Button { x: 20; y: 190; label: "Check again"; main: true }
            }
        }

        // What can go, with anything of the person's own left unticked
        Item {
            anchors.fill: parent
            visible: app.screen === "space"
            Heading { text: "Your disk is nearly full" }
            Txt { y: 34; text: "9 GB free of 118 GB"; color: app.muted }
            Item {
                y: 68; width: parent.width; height: 38
                Rectangle { width: parent.width; height: 10; radius: 5; color: app.tonal }
                Rectangle { width: parent.width * 109 / 118; height: 10; radius: 5; color: app.muted }
                Rectangle { x: parent.width * (109 - 4.3) / 118; width: parent.width * 4.3 / 118; height: 10; color: app.accent }
                Row { y: 20; spacing: 20
                    Repeater {
                        model: [["used", "In use"], ["back", "You would get back 4.3 GB"], ["free", "Free"]]
                        delegate: Row {
                            required property var modelData
                            spacing: 6
                            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 4
                                        color: parent.modelData[0] === "used" ? app.muted : parent.modelData[0] === "back" ? app.accent : app.tonal }
                            Txt { text: parent.modelData[1]; font.pixelSize: 12; color: app.muted }
                        }
                    }
                }
            }
            Rectangle {
                y: 130; width: parent.width; height: 4 * 52 + 8; radius: 14; color: app.card
                Column {
                    y: 4; width: parent.width
                    Repeater {
                        model: [[true, "Empty the Bin", "214 files you have already thrown away", "3.1 GB"],
                                [true, "App leftovers", "Apps make these again when they need them", "1.2 GB"],
                                [false, "Installers in Downloads", "Your own files: look before ticking", "1.4 GB"],
                                [false, "Old restore points", "You could no longer go back to before 2 December", "2.6 GB"]]
                        delegate: Item {
                            required property var modelData
                            required property int index
                            width: parent.width; height: 52
                            Rectangle { visible: parent.index > 0; x: 52; width: parent.width - 52; height: 1; color: app.line }
                            Rectangle { x: 18; anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; radius: 6
                                        color: parent.modelData[0] ? app.accent : "transparent"; border.width: parent.modelData[0] ? 0 : 2; border.color: app.muted
                                        Ico { visible: parent.parent.modelData[0]; anchors.centerIn: parent; across: 16; pic: "tick"; color: "#14151A" } }
                            Txt { x: 52; y: 8; text: parent.modelData[1]; font.weight: Font.DemiBold }
                            Txt { x: 52; y: 28; text: parent.modelData[2]; font.pixelSize: 12; color: app.muted }
                            Txt { anchors.right: parent.right; anchors.rightMargin: 18; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[3] }
                        }
                    }
                }
            }
            Row { y: 362; spacing: 10
                Button { label: "Free up 4.3 GB"; main: true }
                Button { label: "Show my biggest files" }
            }
            Txt { y: 410; text: "What is removed here cannot be brought back."; font.pixelSize: 12; color: app.muted }
        }

        Item {
            anchors.fill: parent
            visible: app.screen === "updates"
            Heading { text: "An update stopped halfway" }
            Way { y: 62; stops: [["download", "Downloaded", "All of it", "ok"], ["shield", "Checked", "Genuine", "ok"],
                                  ["box", "Installing", "Stopped", "bad"], ["done", "Finished", "Not yet", "off"]] }
            Rectangle {
                y: 206; width: parent.width; height: 142; radius: 14; color: app.card
                Txt { x: 20; y: 18; width: parent.width - 40; text: "The computer was switched off while it was updating."; font.weight: Font.DemiBold }
                Txt { x: 20; y: 44; width: parent.width - 40; text: "Finishing takes a few minutes and asks for your password. Keep the computer plugged in."; color: app.muted }
                Row { x: 20; y: 92; spacing: 10
                    Button { label: "Finish the update"; main: true }
                    Button { label: "Go back to before it" }
                }
            }
        }
    }
}
