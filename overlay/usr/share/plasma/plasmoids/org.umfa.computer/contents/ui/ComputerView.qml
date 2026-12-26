// This computer in its two sizes: how full the battery is and how much storage is
// left. The colour of each bar says how things stand: green is well, orange is
// getting low, red needs seeing to. A computer without a battery shows storage
// only. Plain QtQuick: it shows `readings`.
import QtQuick
import "../../../org.umfa.clock/contents/ui" as Clock

Clock.WidgetPane {
    id: view
    // As it stands this is an example, for the Widgets app; Plasma gives its own,
    // which is null until the first reading is in
    property var readings: ({ battery: 87, charging: false, free: 48e9, size: 128e9 })

    readonly property bool small: width < 200
    readonly property var rows: {
        const list = []
        const r = readings
        if (!r) return list
        if (r.battery >= 0) list.push({
            name: r.charging ? "Charging" : "Battery",
            value: r.battery + "%",
            share: r.battery / 100,
            level: r.battery <= 20 ? 2 : r.battery <= 40 ? 1 : 0
        })
        if (r.size > 0) {
            // The bar is how full it is; the words are what is left
            const used = Math.max(0, Math.min(1, 1 - r.free / r.size))
            list.push({
                name: "Storage",
                value: bytes(r.free) + " free",
                share: used,
                level: used >= 0.9 ? 2 : used >= 0.75 ? 1 : 0
            })
        }
        return list
    }
    readonly property bool storageOnly: rows.length === 1 && readings.battery < 0
    // Well, getting low, needs seeing to: deeper on the light pane, to be seen there
    readonly property var colours: dark ? ["#30D158", "#FF9F0A", "#FF453A"] : ["#248A3D", "#E07800", "#D70015"]

    function bytes(n) {
        const gb = n / 1e9
        if (gb >= 1000) return (gb / 1000).toFixed(1) + " TB"
        return gb.toFixed(gb < 10 ? 1 : 0) + " GB"
    }

    implicitWidth: 252
    implicitHeight: 136
    Accessible.role: Accessible.StaticText
    Accessible.name: "This computer" + rows.map((row, i) => ", " + row.name + " " + row.value).join("")

    Text {
        visible: !view.small
        x: 16
        y: 12
        width: view.width - x * 2
        text: "This computer"
        color: view.muted
        elide: Text.ElideRight
        font.family: "Inter"
        font.pixelSize: 13
    }

    Column {
        x: view.small ? 14 : 16
        width: view.width - x * 2
        // Medium keeps clear of its title
        y: Math.round(view.small ? (view.height - height) / 2 : 30 + (view.height - 30 - 10 - height) / 2)
        spacing: view.small ? 10 : 14

        Repeater {
            model: view.rows
            Item {
                id: row
                required property var modelData
                width: parent.width
                height: view.small ? 40 : 30

                Text {
                    id: name
                    text: row.modelData.name
                    color: view.small ? view.muted : view.ink
                    font.family: "Inter"
                    font.pixelSize: view.small ? 11 : 13
                }
                // Small has no room for both on one line
                Text {
                    x: view.small ? 0 : parent.width - width
                    y: view.small ? 14 : 0
                    width: view.small ? parent.width : implicitWidth
                    anchors.baseline: view.small ? undefined : name.baseline
                    text: row.modelData.value
                    color: view.small ? view.ink : view.muted
                    fontSizeMode: Text.HorizontalFit
                    minimumPixelSize: 10
                    font.family: "Inter"
                    font.weight: view.small ? Font.DemiBold : Font.Normal
                    font.pixelSize: view.small ? 15 : 12
                }
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: 5
                    radius: 2.5
                    color: view.dark ? "#30FFFFFF" : "#1F14151A"
                    Rectangle {
                        width: row.modelData.share > 0 ? Math.max(parent.height, parent.width * row.modelData.share) : 0
                        height: parent.height
                        radius: parent.radius
                        color: view.colours[row.modelData.level]
                    }
                }
            }
        }
        // With no battery there is room to say more about the storage
        Text {
            visible: !view.small && view.storageOnly
            width: parent.width
            text: view.storageOnly ? view.bytes(view.readings.size - view.readings.free) + " of " + view.bytes(view.readings.size) + " used" : ""
            color: view.muted
            elide: Text.ElideRight
            font.family: "Inter"
            font.pixelSize: 12
        }
    }
}
