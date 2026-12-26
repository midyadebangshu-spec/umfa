import QtQuick

Page {
    id: page
    name: "privacy"
    // Null on a computer with no Wi-Fi
    readonly property var networks: window.system.wifi && window.system.addresses || null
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
    // Null where there is no helper to change it with
    readonly property string dns: window.system.dns || ""      // "off", "quad9", … or "nextdns:<ID>"
    readonly property string dnsId: dns.indexOf("nextdns:") === 0 ? dns.slice(8) : ""
    // NextDNS picked in the list, but not in use until its ID is given
    property bool picking: false
    property bool badId: false
    readonly property string provider: picking ? "nextdns" : dns.split(":")[0]

    function choose(value) {
        badId = false
        picking = value === "nextdns" && dnsId === ""
        if (picking) idBox.forceActiveFocus()
        // Nothing to change, and so no password to ask for
        else if (value !== "nextdns" && value !== dns) window.change("dns", value)
    }
    function useId() {
        // The whole server name is often what gets copied
        const id = idBox.text.trim().toLowerCase().replace(/\.dns\.nextdns\.io$/, "")
        badId = !/^[a-z0-9]{4,16}$/.test(id)
        if (badId) return
        picking = false
        if (id !== dnsId) window.change("dns", "nextdns:" + id)
    }
    Label { text: "Website lookups"; topPadding: 4; visible: page.dns !== "" }
    Card {
        visible: page.dns !== ""
        Setting {
            icon: "globe"
            title: "Private DNS"
            detail: page.dns === "off" ? "Your network can see which sites you look up" : "Lookups are encrypted"
            Choice {
                Accessible.name: "Private DNS"
                implicitWidth: 250
                options: [["off", "Off"], ["quad9", "Quad9"], ["cloudflare", "Cloudflare"], ["adguard", "AdGuard (blocks ads and trackers)"], ["nextdns", "NextDNS"]]
                current: page.provider
                onChosen: value => page.choose(value)
            }
        }
        Setting {
            visible: page.provider === "nextdns"
            icon: "key"
            title: "Your NextDNS ID"
            detail: page.badId ? "That is not an ID. It looks like abc123" : "On the Setup page of your account at nextdns.io"
            Rectangle {
                width: 132
                height: 28
                radius: 8
                color: window.tonal
                border.width: idBox.activeFocus ? 2 : page.badId ? 1 : 0
                border.color: idBox.activeFocus ? window.muted : window.ink
                TextInput {
                    id: idBox
                    anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                    verticalAlignment: TextInput.AlignVCenter
                    text: page.dnsId
                    color: window.ink
                    selectionColor: window.accent
                    selectedTextColor: "#14151A"
                    font.family: "Inter"
                    font.pixelSize: 12
                    clip: true
                    activeFocusOnTab: true
                    Accessible.name: "Your NextDNS ID"
                    onTextEdited: page.badId = false
                    onAccepted: page.useId()
                }
            }
            Pill { text: "Use"; onClicked: page.useId() }
        }
    }
    Txt { width: parent.width; wrapMode: Text.Wrap; color: window.muted; font.pixelSize: 12; visible: page.dns !== ""
        text: page.picking ? "Nothing changes until you press Use."
            : page.dns === "off" ? "Choose a provider to encrypt lookups. The provider you choose sees them instead of your network."
            : (page.provider === "adguard" ? "If part of a website is missing, AdGuard may be blocking it. " : "")
              + "If a Wi-Fi sign-in page will not open, switch this off, sign in, then choose it again. Printers reached by a name from your router may not be found." }
    Label { text: "Private address"; topPadding: 4; visible: !!page.networks }
    Card {
        visible: !!page.networks && page.networks.length > 0
        Repeater {
            // Counted, not listed, so that a switch is not made afresh at every reading
            model: page.networks ? page.networks.length : 0
            Setting {
                id: entry
                required property int index
                readonly property var network: (page.networks || [])[index] || ({})
                icon: "network"
                title: network.name || ""
                detail: network.on ? "Sees a made-up address" : "Sees this computer's own address"
                Toggle {
                    Accessible.name: "Private address on " + entry.title
                    on: entry.network.on === true
                    onFlipped: on => window.flip("addresses:" + entry.network.id, on)
                }
            }
        }
    }
    Txt { width: parent.width; wrapMode: Text.Wrap; color: window.muted; font.pixelSize: 12; visible: !!page.networks
        text: page.networks && page.networks.length
            ? "Turn it on for public Wi-Fi, so the network cannot recognise this computer by its address or name. Leave it off where only known devices are let in. A change takes effect the next time you connect."
            : "Wi-Fi networks you join are listed here, each with a switch for a made-up address." }
    Txt { width: parent.width; wrapMode: Text.Wrap; color: window.muted; font.pixelSize: 12
        text: "Firefox is the stock Mozilla build with its own telemetry switched off by policy." }
}
