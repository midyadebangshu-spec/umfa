// The card that comes up for a Bluetooth device. It only shows what it is told and says
// which button was pressed; BluetoothWatch decides. The glass behind it is the holder's.
import QtQuick

Item {
    id: card
    // "searching", "found", "pairing", "code", "connected", "paired", "failed", "nothing" or "off"
    property string mode: "searching"
    property string name: ""
    // "headphones", "earbuds", "neckband", "keyboard", "mouse", "speaker" or "other"
    property string kind: "other"
    property int battery: -1          // per cent; -1 where the device does not say
    property string code: ""          // what a keyboard has to type
    property int typed: 0             // how much of it has arrived
    property int more: 0              // other new devices nearby
    property bool adding: false       // opened to add a device: offers Bluetooth settings
    property bool dark: true
    property real motion: 1
    property real t: 3                // seconds since this device appeared
    property real u: 3                // seconds since `mode` changed
    signal act()                      // the button at the bottom
    signal dismiss()
    signal another()                  // not this device
    signal settings()

    implicitWidth: 248
    implicitHeight: 272

    readonly property color ink: dark ? "#F1F3F6" : "#14151A"
    readonly property color muted: dark ? "#AAB1BC" : "#515865"
    readonly property color tonal: dark ? "#2BFFFFFF" : "#1414151A"

    // 0 before `from`, 1 after `to`, easing out between. Without motion, always there
    function step(at, from, to) {
        if (!motion) return 1
        const p = Math.max(0, Math.min(1, (at - from) / (to - from))) - 1
        return p * p * p + 1
    }

    readonly property bool named: mode !== "searching" && mode !== "nothing" && mode !== "off"
    readonly property bool pictured: named && ["headphones", "earbuds", "neckband", "keyboard"].indexOf(kind) >= 0
    readonly property bool typing: pictured && kind === "keyboard"

    // The keyboard's sheet has 4 pictures of a press for each of 0 to 9, then Enter.
    // It shows the next key to press; until the keyboard says how far it has got,
    // it goes through the whole code
    readonly property int keyFrame: {
        const rest = 3
        if (mode !== "code" || !code || !motion) return rest
        const at = typed > 0 ? typed : Math.floor(u * 9 / 8) % (code.length + 1)
        const key = at >= code.length ? 10 : "0123456789".indexOf(code[at])
        if (key < 0) return rest
        return key * 4 + [3, 3, 3, 0, 1, 1, 2, 3][Math.floor(u * 9) % 8]
    }
    // Others arrive (24 pictures in 1.2 s), then turn gently from side to side (16)
    readonly property int frame: typing ? keyFrame
        : !motion ? 23
        : t < 1.2 ? Math.floor(Math.max(0, t) / 1.2 * 24)
        : 24 + Math.round((Math.sin((t - 1.2) * 2) + 1) / 2 * 15)

    component Txt: Text {
        color: card.ink
        font.family: "Inter"
        font.pixelSize: 13
        textFormat: Text.PlainText
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideRight
        width: card.width
    }
    // Something that can be pressed, by mouse or keyboard
    component Press: Rectangle {
        id: press
        property string label: ""
        signal pressed()
        activeFocusOnTab: true
        border.width: activeFocus ? 2 : 0
        border.color: card.ink
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: pressed()
        Keys.onReturnPressed: pressed()
        Keys.onSpacePressed: pressed()
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: press.pressed() }
    }

    // Put it away
    Press {
        x: card.width - 32; y: 8; width: 24; height: 24; radius: 12
        color: card.tonal
        label: "Close"
        onPressed: card.dismiss()
        Rectangle { anchors.centerIn: parent; width: 10; height: 1.5; rotation: 45; color: card.muted }
        Rectangle { anchors.centerIn: parent; width: 10; height: 1.5; rotation: -45; color: card.muted }
    }
    Press {
        visible: card.adding
        x: 8; y: 8; width: 24; height: 24; radius: 12
        color: card.tonal
        label: "Bluetooth settings"
        onPressed: card.settings()
        Glyph { anchors.centerIn: parent; mark: "settings"; size: 14; color: card.muted }
    }

    Txt { x: 36; y: 14; width: card.width - 72; text: card.named ? card.name : "Add a device"; font.pixelSize: 14; font.weight: Font.DemiBold }
    Txt {
        y: 34
        color: card.muted
        font.pixelSize: 12
        text: ({ searching: "Make your device ready to pair", found: "Ready to pair", pairing: "Pairing", code: "Pairing",
                 connected: "Connected", paired: "Paired", failed: "Could not pair", nothing: "No devices found",
                 off: "Bluetooth is off" })[card.mode] || ""
    }

    // Rings that go out behind the device
    Repeater {
        model: card.mode === "searching" || card.mode === "found" || card.mode === "pairing" ? 2 : 1
        Rectangle {
            required property int index
            readonly property bool again: card.mode === "searching" || card.mode === "found" || card.mode === "pairing"
            readonly property real p: again ? (card.u * 0.7 + index * 0.5) % 1 : card.step(card.u, 0, 0.8)
            visible: card.motion > 0 && !card.typing && (again || card.mode === "connected" || card.mode === "paired") && p > 0 && p < 1
            x: card.width / 2 - width / 2; y: 132 - height / 2
            width: 80 + p * 120; height: width; radius: width / 2
            color: "transparent"
            border.width: 1.5
            border.color: card.ink
            opacity: 0.28 * (1 - p)
        }
    }

    // The device: one picture cut from its sheet
    Item {
        x: (card.width - width) / 2; y: card.typing ? 33 : 50
        width: 216; height: 162; clip: true
        visible: card.pictured
        opacity: card.step(card.t, 0, 0.3)
        scale: 0.82 + 0.18 * card.step(card.t, 0, 0.6)
        Image {
            // Not held in memory unless it is on show
            source: card.pictured && card.visible ? "../images/bluetooth/" + card.kind + ".png" : ""
            cache: false
            width: parent.width * 8
            height: parent.height * (card.kind === "keyboard" ? 6 : 5)
            x: -(card.frame % 8) * parent.width
            y: -Math.floor(card.frame / 8) * parent.height
            mipmap: true
        }
    }
    // Where there is no picture of the thing, the Bluetooth mark
    Rectangle {
        visible: !card.pictured
        x: (card.width - width) / 2; y: 132 - height / 2
        width: 80; height: 80; radius: 40
        color: card.tonal
        Glyph { anchors.centerIn: parent; mark: "bluetooth"; size: 34; color: card.ink }
    }

    // Battery, where the device says
    Row {
        visible: (card.mode === "connected" || card.mode === "paired") && card.battery >= 0
        anchors.horizontalCenter: parent.horizontalCenter
        y: 208; spacing: 7
        opacity: card.step(card.u, 0.1, 0.4)
        Accessible.role: Accessible.StaticText
        Accessible.name: "Battery " + card.battery + " per cent"
        Item {
            width: 27; height: 14
            Rectangle {
                y: 1; width: 24; height: 12; radius: 3.5
                color: "transparent"; border.width: 1.5; border.color: card.muted
                Rectangle { x: 3; y: 3; height: 6; radius: 1.5; width: 18 * card.battery / 100 * card.step(card.u, 0.2, 0.9); color: card.ink }
            }
            Rectangle { x: 25; y: 5; width: 2; height: 4; radius: 1; color: card.muted }
        }
        Txt { width: implicitWidth; font.pixelSize: 12; font.weight: Font.DemiBold; text: Math.round(card.battery * card.step(card.u, 0.2, 0.9)) + "%" }
    }

    // The number a keyboard asks for; the digits fill in as they are typed
    Row {
        visible: card.mode === "code"
        anchors.horizontalCenter: parent.horizontalCenter
        y: 164; spacing: 1
        Accessible.role: Accessible.StaticText
        Accessible.name: "Type " + card.code + " on the keyboard, then press Enter"
        Repeater {
            model: card.code.length
            Txt {
                required property int index
                width: implicitWidth
                rightPadding: index === 2 && card.code.length === 6 ? 9 : 0
                text: card.code[index] || ""
                font.pixelSize: 26; font.weight: Font.DemiBold
                color: index < card.typed ? card.ink : card.muted
                opacity: index < card.typed || card.typed === 0 ? 1 : 0.55
            }
        }
    }
    Txt {
        visible: text !== ""
        x: 12; y: card.mode === "code" ? 204 : 196; width: card.width - 24
        wrapMode: Text.WordWrap
        color: card.muted
        font.pixelSize: 12
        text: card.mode === "code" ? (card.code ? "Type this, then press Enter." : "Waiting for the keyboard")
            : card.mode === "failed" ? "Make sure it is still ready to pair."
            : card.mode === "nothing" ? "Make sure it is near and ready to pair." : ""
    }

    Press {
        visible: card.mode === "found" && card.more > 0
        anchors.horizontalCenter: parent.horizontalCenter
        y: 204; width: other.implicitWidth + 20; height: 22; radius: 11
        color: "transparent"
        label: "Show another device"
        onPressed: card.another()
        Txt { id: other; anchors.centerIn: parent; width: implicitWidth; text: "Not this one"; color: card.muted; font.pixelSize: 12 }
    }

    // The button
    Press {
        id: main
        readonly property bool call: card.mode === "found" || card.mode === "failed" || card.mode === "nothing" || card.mode === "off"
        x: 20; y: 232; width: card.width - 40; height: 28; radius: 14
        color: call ? "#FFCC00" : card.tonal
        border.color: call ? "#14151A" : card.ink
        label: ({ searching: "All Bluetooth settings", found: "Pair", pairing: "Cancel", code: "Cancel", connected: "Done",
                  paired: "Done", failed: "Try again", nothing: "Try again", off: "Turn on Bluetooth" })[card.mode] || ""
        onPressed: card.mode === "searching" ? card.settings() : card.act()
        Txt {
            width: parent.width; anchors.verticalCenter: parent.verticalCenter
            text: main.label
            color: main.call ? "#14151A" : card.ink
            font.weight: Font.DemiBold
        }
    }
}
