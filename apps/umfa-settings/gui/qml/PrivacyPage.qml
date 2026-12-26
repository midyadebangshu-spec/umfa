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
    // Each row only where this computer has the thing it opens
    readonly property var firewall: window.system.firewall
    readonly property bool permissions: window.system.permissions === true
    readonly property bool vaults: window.system.vaults === true
    // Null where it cannot be told, as in the live system
    readonly property var disk: window.system.encryption || null
    readonly property bool protection: !!disk || typeof firewall === "boolean" || permissions || vaults
    // The form for a new disk password: open, sent and not yet answered, done
    property bool changing: false
    readonly property bool form: changing && !!disk && disk.change === true
    property bool waiting: false
    property bool changed: false
    property string refused: ""
    readonly property string answered: window.answer
    onAnsweredChanged: {
        if (!waiting || answered === "") return
        waiting = false
        if (answered !== "ok") { refused = answered; return }
        closeForm()
        changed = true
    }
    // Nothing typed is left behind on a page that is not shown
    onCurrentChanged: if (!current && !waiting) { closeForm(); changed = false }
    function openForm() {
        changed = false
        changing = true
        current1.input.forceActiveFocus()
        reveal.start()
    }
    // Once the form has its place: scrolled into view, down to its buttons
    Timer {
        id: reveal
        interval: 30
        onTriggered: page.contentY = Math.max(page.contentY, foot.mapToItem(page.contentItem, 0, foot.height).y + 16 - page.height)
    }
    function closeForm() {
        changing = false
        refused = ""
        current1.text = new1.text = again1.text = ""
    }
    function send() {
        if (waiting) return
        refused = ""
        waiting = true
        window.changeDiskPassword(current1.text, new1.text, again1.text)
    }
    Label { text: "Protection"; topPadding: 4; visible: page.protection }
    Card {
        visible: page.protection
        Setting {
            visible: !!page.disk
            icon: "disk"
            title: "Disk encryption"
            detail: !page.disk ? "" : !page.disk.on ? "Off. It can only be chosen when installing Umfa"
                : page.changed ? "On. Password changed: use the new one at next startup"
                : "On. The disk asks for its password at startup"
            Pill {
                visible: !!page.disk && page.disk.change === true && !page.changing
                text: "Change password"
                Accessible.name: "Change disk password"
                onClicked: page.openForm()
            }
        }
        Setting {
            visible: page.form
            inset: 52
            title: "Current disk password"
            PasswordField { id: current1; name: "Current disk password"; enabled: !page.waiting; onEdited: page.refused = ""; onAccepted: page.send() }
        }
        Setting {
            visible: page.form
            inset: 52
            title: "New disk password"
            detail: "8 characters or more"
            PasswordField { id: new1; name: "New disk password"; enabled: !page.waiting; onEdited: page.refused = ""; onAccepted: page.send() }
        }
        Setting {
            visible: page.form
            inset: 52
            title: "New password again"
            PasswordField { id: again1; name: "New password again"; enabled: !page.waiting; onEdited: page.refused = ""; onAccepted: page.send() }
        }
        Item {
            id: foot
            visible: page.form
            width: parent.width
            height: Math.max(52, note.implicitHeight + 16)
            Rectangle { x: 52; width: parent.width - x; height: 1; color: window.line }
            Txt {
                id: note
                anchors { left: parent.left; leftMargin: 52; right: buttons.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                wrapMode: Text.Wrap
                font.pixelSize: 12
                color: page.refused !== "" ? window.ink : window.muted
                font.weight: page.refused !== "" ? Font.DemiBold : Font.Normal
                text: page.waiting ? "Changing the password…" : page.refused !== "" ? page.refused
                    : "A forgotten disk password cannot be reset, and the files would be lost."
            }
            Row {
                id: buttons
                anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                spacing: 8
                Pill { text: "Cancel"; visible: !page.waiting; onClicked: page.closeForm() }
                Pill { text: "Change"; main: true; opacity: page.waiting ? 0.5 : 1; Accessible.name: "Change disk password"; onClicked: page.send() }
            }
        }
        Setting {
            visible: typeof page.firewall === "boolean"
            icon: "shield"
            title: "Firewall"
            detail: page.firewall ? "On: other devices cannot connect unless you allow it" : "Off: other devices can connect to this computer"
            Pill { text: "Open"; onClicked: window.openPage("firewall") }
        }
        Setting {
            visible: page.permissions
            icon: "apps"
            title: "App permissions"
            detail: "What apps from the Store may use, such as your files"
            Pill { text: "Open"; onClicked: window.openPage("permissions") }
        }
        Setting {
            visible: page.vaults
            icon: "lock"
            title: "Encrypted folders"
            detail: "Keep files in a folder that needs a password"
            Pill { text: "Open"; onClicked: window.openPage("vaults") }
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
