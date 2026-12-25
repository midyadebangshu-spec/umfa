import QtQuick

Page {
    name: "privacy"
    Surface {
        width: parent.width
        height: said.height + 44
        Tile { x: 22; anchors.verticalCenter: parent.verticalCenter; size: 56; radius: 28; icon: "shield" }
        Column {
            id: said
            x: 96
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 118
            spacing: 5
            Txt { text: "No telemetry. Ever."; font.pixelSize: 19; font.weight: Font.DemiBold }
            Txt { width: parent.width; wrapMode: Text.Wrap; color: window.muted; font.pixelSize: 12; lineHeight: 1.35
                text: "Umfa does not send usage data, crash reports or identifiers to anyone. There is no switch to turn off, because nothing is collected in the first place." }
        }
    }
    Label { text: "Controls"; topPadding: 4 }
    Card {
        Setting {
            icon: "clock"
            title: "Recent files"
            detail: "Remember what you opened, to find it again"
            visible: typeof window.system.recent === "boolean"
            Toggle { Accessible.name: "Recent files"; on: window.system.recent === true; onFlipped: on => window.flip("recent", on) }
        }
        Setting {
            icon: "lock"
            title: "Lock screen after"
            detail: "Lock automatically when you step away"
            visible: typeof window.system.lock === "number"
            Choice {
                Accessible.name: "Lock screen after"
                // A time set elsewhere that is not in the list is shown as it is
                options: {
                    const times = [1, 5, 10, 15, 30]
                    const set = window.system.lock
                    if (set > 0 && times.indexOf(set) < 0) times.push(set)
                    return times.sort((a, b) => a - b).map(m => [m, m === 1 ? "1 minute" : m + " minutes"]).concat([[0, "Never"]])
                }
                current: window.system.lock
                onChosen: value => window.change("lock", value)
            }
        }
        Setting {
            icon: "history"
            title: "History"
            detail: "See what is remembered, and clear it"
            Pill { text: "Open"; onClicked: window.openPage("history") }
        }
    }
    Txt { width: parent.width; wrapMode: Text.Wrap; color: window.muted; font.pixelSize: 12
        text: "Firefox is the stock Mozilla build with its own telemetry switched off by policy." }
}
