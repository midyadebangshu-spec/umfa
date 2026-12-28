import QtQuick

// Pairing a phone over Wi-Fi, then ringing it and sending it files. The phone
// runs KDE Connect's app.
Page {
    id: page
    name: "phone"
    readonly property var all: window.system.phones || null
    readonly property var mine: (all || []).filter(p => p.paired)
    readonly property var near: (all || []).filter(p => !p.paired)
    // The one whose Unpair has been pressed once
    property string leaving: ""
    onCurrentChanged: leaving = ""

    // With no paired phone in reach, KDE Connect is asked to look again for as long
    // as this page is on show. Not while pairing, so that nothing cuts it off
    Timer {
        interval: 8000
        repeat: true
        triggeredOnStart: true
        running: page.current && !!page.all && !page.mine.some(p => p.reachable) && !page.near.some(p => p.asked || p.asking)
        onTriggered: window.phone("search")
    }

    Surface {
        width: parent.width
        height: how.height + 32
        visible: !!page.all && page.mine.length === 0
        Column {
            id: how
            x: 16
            y: 16
            width: parent.width - 32
            spacing: 8
            Txt { text: "To pair your phone"; font.weight: Font.DemiBold }
            Repeater {
                model: ["1.  Install the KDE Connect app on the phone, from Google Play or F-Droid.",
                        "2.  Put the phone on the same Wi-Fi as this computer.",
                        "3.  Open the app. The phone then shows below: press Pair, and accept on the phone."]
                Txt { required property string modelData; width: how.width; text: modelData; color: window.muted; wrapMode: Text.Wrap }
            }
        }
    }

    Card {
        visible: page.mine.length > 0
        Repeater {
            model: page.mine
            Setting {
                required property var modelData
                icon: "phone"
                title: modelData.name
                detail: page.leaving === modelData.id ? "It will have to be paired again."
                    : modelData.reachable ? "Connected" : "Not here: is it on the same Wi-Fi?"
                Pill { visible: modelData.reachable && page.leaving !== modelData.id; text: "Ring"; onClicked: window.phone("ring", modelData.id) }
                Pill { visible: modelData.reachable && page.leaving !== modelData.id; text: "Send files"; main: true; onClicked: window.chooseFiles(modelData.id) }
                Pill { visible: page.leaving === modelData.id; text: "Keep"; onClicked: page.leaving = "" }
                Pill {
                    text: page.leaving === modelData.id ? "Yes, unpair" : "Unpair"
                    onClicked: {
                        if (page.leaving !== modelData.id) { page.leaving = modelData.id; return }
                        page.leaving = ""
                        window.phone("unpair", modelData.id)
                    }
                }
            }
        }
    }

    Txt { visible: page.near.length > 0; text: "Close by"; font.weight: Font.DemiBold; topPadding: 4 }
    Card {
        visible: page.near.length > 0
        Repeater {
            model: page.near
            Setting {
                required property var modelData
                readonly property string code: modelData.key ? " Check that it shows " + modelData.key + "." : ""
                icon: "phone"
                title: modelData.name
                detail: modelData.asking ? "Asks to pair." + code : modelData.asked ? "Accept on the phone." + code : "Not paired yet"
                Pill { visible: !modelData.asking && !modelData.asked; text: "Pair"; main: page.mine.length === 0 && !page.near.some(p => p.asking); onClicked: window.phone("pair", modelData.id) }
                Pill { visible: modelData.asking; text: "Accept"; main: true; onClicked: window.phone("accept", modelData.id) }
                Pill { visible: modelData.asking || modelData.asked; text: modelData.asking ? "Decline" : "Cancel"; onClicked: window.phone("cancel", modelData.id) }
            }
        }
    }

    Card {
        visible: !!page.all
        Setting {
            icon: "search"
            title: page.near.length + page.mine.length === 0 ? "No phone found yet" : "Not the one you want?"
            detail: "A guest network often hides devices from each other"
            Pill { text: "Search again"; onClicked: window.phone("search") }
        }
        Setting {
            icon: "tune"
            title: "More for each phone"
            detail: "Notifications, clipboard and what else it may do"
            Pill { text: "Open"; onClicked: window.openPage("phone") }
        }
    }

    Txt {
        visible: !page.all && window.system.seq !== undefined
        width: parent.width
        text: "This computer cannot look for phones: KDE Connect is missing or not running."
        color: window.muted
        wrapMode: Text.Wrap
    }
}
