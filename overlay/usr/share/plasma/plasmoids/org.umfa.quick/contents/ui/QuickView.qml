// Quick Settings. Plain QtQuick, so that the preview on any PC runs the same
// code as Plasma. It only shows `status` and asks for changes; what carries them
// out is whoever holds it. The glass behind it is the holder's too.
import QtQuick
import "../../../org.umfa.deckglass/contents/ui" as Deck

Item {
    id: view
    // As `umfa-quick status` gives it. A place that is null or missing is left out
    property var status: ({})
    // Do not disturb is Plasma's to say: null leaves it out
    property var quiet: null
    property bool dark: true
    property real motion: 1
    property real pad: 16
    signal change(string key, string value)
    signal open(string what)
    // A button on the phone screen: "search", "pair", "accept", "cancel" or "ring"
    signal phone(string what, string id)
    signal send(string id)
    // Is the popup on show
    property bool shown: true
    // What the last phone button led to
    property string said: ""
    property bool phoning: false

    // Which of these Help has a page for
    readonly property var helped: ["wifi", "bluetooth"]
    // As it should be each time it opens
    function reset() { menu.close(); phoning = false }
    function offer(item, x, y, key) {
        menu.open(item, x, y, [["help", "Get help"]], { wifi: "help-internet", bluetooth: "help-bluetooth", volume: "help-sound" }[key])
    }

    readonly property color ink: dark ? "#F6F7FA" : "#14151A"
    readonly property color muted: dark ? "#C3C9D3" : "#4A505C"
    readonly property color soft: dark ? "#14FFFFFF" : "#38FFFFFF"
    readonly property color lit: dark ? "#2EFFFFFF" : "#D9FFFFFF"
    readonly property color rim: dark ? "#24FFFFFF" : "#1F14151A"
    readonly property color sheen: dark ? "#1CFFFFFF" : "#80FFFFFF"
    readonly property color fillEdge: dark ? "#D9DEE6" : "#ECEEF2"

    readonly property bool hasVolume: !!status.volume
    readonly property bool hasBrightness: status.brightness !== null && status.brightness !== undefined
    readonly property int sliders: (hasVolume ? 1 : 0) + (hasBrightness ? 1 : 0)
    readonly property int tileWidth: 176

    implicitWidth: pad * 2 + tileWidth * 2 + 8 + (sliders ? 4 + sliders * 58 : 0)
    implicitHeight: column.implicitHeight + pad * 2

    function onOff(on) { return on ? "on" : "off" }

    readonly property var tiles: {
        const s = status, list = []
        if (s.wifi) list.push({ key: "wifi", icon: "wifi", title: "Wi-Fi", on: s.wifi.on,
            detail: !s.wifi.on ? "Off" : s.wifi.name || "Not connected", more: "wifi" })
        if (s.bluetooth) list.push({ key: "bluetooth", icon: "bluetooth", title: "Bluetooth", on: s.bluetooth.on,
            detail: !s.bluetooth.on ? "Off" : s.bluetooth.connected === 1 ? "1 device" : s.bluetooth.connected > 1 ? s.bluetooth.connected + " devices" : "On", more: "bluetooth" })
        if (s.dark === true || s.dark === false) list.push({ key: "dark", icon: "dark", title: "Dark mode", on: s.dark, detail: s.dark ? "On" : "Off" })
        if (s.night === true || s.night === false) list.push({ key: "night", icon: "night", title: "Night light", on: s.night, detail: s.night ? "On" : "Off" })
        if (quiet === true || quiet === false) list.push({ key: "quiet", icon: "quiet", title: "Do not disturb", on: quiet, detail: quiet ? "On" : "Off" })
        if (s.phone) list.push({ key: "phone", icon: "phone", title: "Phone", on: !!s.phone.name, detail: s.phone.name || "Not connected", more: "phone" })
        return list
    }

    Column {
        id: column
        x: view.pad
        y: view.pad
        width: parent.width - view.pad * 2
        spacing: 14

        Item {
            width: parent.width
            height: 40
            Row {
                spacing: 8
                RoundButton { mark: "screenshot"; label: "Take a screenshot"; onClicked: view.open("screenshot") }
                RoundButton { mark: "settings"; label: "All settings"; onClicked: view.open("all") }
            }
            Text {
                anchors.centerIn: parent
                readonly property var battery: view.status.battery
                visible: !!battery
                text: {
                    if (!battery) return ""
                    let said = battery.percent + "%"
                    if (battery.minutes) {
                        const hours = Math.floor(battery.minutes / 60), minutes = battery.minutes % 60
                        said += "  ·  " + (hours ? hours + " h " : "") + minutes + " min " + (battery.charging ? "to full" : "left")
                    } else if (battery.charging) said += "  ·  Charging"
                    return said
                }
                Accessible.name: "Battery " + text
                color: view.muted
                font.family: "Inter"
                font.pixelSize: 12
            }
            Row {
                anchors.right: parent.right
                spacing: 8
                RoundButton { mark: "lock"; label: "Lock the screen"; onClicked: view.open("lock") }
                RoundButton { mark: "power"; label: "Power off, restart or log out"; onClicked: view.open("power") }
            }
        }
        Item {
            width: parent.width
            height: main.height
        Row {
            id: main
            spacing: 12
            // Under the phone screen it keeps its height, so the popup does not jump
            opacity: view.phoning ? 0 : 1
            enabled: !view.phoning
            Grid {
                id: grid
                columns: 2
                spacing: 8
                // By number, so a tile is not rebuilt (and loses the keyboard) on each reading
                Repeater {
                    model: view.tiles.length
                    Tile {
                        required property int index
                        readonly property var entry: view.tiles[index] || ({})
                        width: view.tileWidth
                        icon: entry.icon || ""
                        title: entry.title || ""
                        detail: entry.detail || ""
                        active: entry.on === true
                        more: !!entry.more
                        moreName: entry.key === "bluetooth" ? "Add a Bluetooth device" : title + " settings"
                        // A phone is not switched: it has a screen of its own here
                        onClicked: {
                            if (entry.key !== "phone") view.change(entry.key, view.onOff(!entry.on))
                            else view.phoning = true
                        }
                        onOpenMore: view.open(entry.more)
                        offers: view.helped.indexOf(entry.key) >= 0
                        onMenu: (item, x, y) => view.offer(item, x, y, entry.key)
                    }
                }
            }
            Row {
                visible: view.sliders > 0
                spacing: 8
                Level {
                    height: Math.max(grid.height, 196)
                    visible: view.hasVolume
                    label: "Volume"
                    icon: view.hasVolume && view.status.volume.muted ? "muted" : "volume"
                    value: view.hasVolume ? view.status.volume.percent : 0
                    dimmed: view.hasVolume && view.status.volume.muted
                    switchable: true
                    onMoved: value => view.change("volume", String(value))
                    onToggled: view.change("mute", view.onOff(!view.status.volume.muted))
                    offers: true
                    onMenu: (item, x, y) => view.offer(item, x, y, "volume")
                }
                Level {
                    height: Math.max(grid.height, 196)
                    visible: view.hasBrightness
                    label: "Brightness"
                    icon: "brightness"
                    value: view.status.brightness || 0
                    onMoved: value => view.change("brightness", String(value))
                }
            }
        }
        PhoneView {
            anchors.fill: parent
            visible: view.phoning
            devices: view.status.phone && view.status.phone.devices || []
            said: view.said
            onBack: view.phoning = false
        }
        }
    }

    Deck.RightMenu {
        id: menu
        dark: view.dark
        onClosed: view.forceActiveFocus()
        onChosen: (key, page) => view.open(page)
    }
}
