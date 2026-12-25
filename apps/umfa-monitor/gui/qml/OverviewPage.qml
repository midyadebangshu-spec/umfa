import QtQuick

// The processor, memory, network, disks and graphics over the last minute
Flickable {
    id: page
    readonly property var cpu: window.reading.cpu || null
    readonly property var memory: window.reading.memory || null
    readonly property var network: window.reading.network || null
    readonly property var disk: window.reading.disk || null
    readonly property var gpus: window.reading.gpus || []
    // The first four share the height of the window between them
    readonly property real tall: Math.max(84, Math.floor((height - 3 * 10) / 4 - 68))
    contentHeight: column.height
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    function rate(bytes) { return window.amount(bytes) + "/s" }

    Column {
        id: column
        width: page.width
        spacing: 10
        visible: page.cpu !== null

        Section {
            id: processor
            width: parent.width
            tall: page.tall
            title: "Processor"
            aside: !page.cpu ? "" : page.cpu.name + (page.cpu.temperature ? ", " + Math.round(page.cpu.temperature) + " °C" : "")
            lines: (page.cpu ? page.cpu.histories : []).map((values, i) => ({ name: "CPU" + (i + 1), colour: window.series[i % window.series.length], values: values }))
            Repeater {
                model: page.cpu ? page.cpu.cores.length : 0
                Key {
                    required property int index
                    width: 92
                    colour: window.series[index % window.series.length]
                    label: "CPU" + (index + 1)
                    value: page.cpu ? (page.cpu.cores[index] || 0).toFixed(1) + "%" : ""
                    // The one pointed at stands out from the rest
                    onPointedChanged: processor.highlight = pointed ? index : -1
                }
            }
        }
        Section {
            width: parent.width
            tall: page.tall
            title: "Memory and swap"
            lines: !page.memory ? [] : [{ name: "Memory", colour: window.series[0], values: page.memory.history }]
                .concat(page.memory.swapTotal ? [{ name: "Swap", colour: window.series[1], values: page.memory.swapHistory }] : [])
            Key {
                colour: window.series[0]
                label: "Memory"
                value: page.memory ? window.amount(page.memory.used) + " (" + Math.round(page.memory.percent) + "%) of " + window.amount(page.memory.total) : ""
            }
            Key { label: "Cache"; value: page.memory ? window.amount(page.memory.cache) : "" }
            Key {
                visible: !!page.memory && page.memory.swapTotal > 0
                colour: window.series[1]
                label: "Swap"
                value: page.memory ? window.amount(page.memory.swapUsed) + " (" + Math.round(page.memory.swapPercent) + "%) of " + window.amount(page.memory.swapTotal) : ""
            }
        }
        Section {
            width: parent.width
            tall: page.tall
            title: "Network"
            ceiling: 0
            say: page.rate
            lines: !page.network ? [] : [{ name: "Receiving", colour: window.series[0], values: page.network.history },
                                         { name: "Sending", colour: window.series[1], values: page.network.upHistory }]
            Key { colour: window.series[0]; label: "Receiving"; value: page.network ? page.rate(page.network.down) : "" }
            Key { label: "Received in all"; value: page.network ? window.amount(page.network.received) : "" }
            Key { colour: window.series[1]; label: "Sending"; value: page.network ? page.rate(page.network.up) : "" }
            Key { label: "Sent in all"; value: page.network ? window.amount(page.network.sent) : "" }
        }
        Section {
            width: parent.width
            tall: page.tall
            title: "Disk"
            aside: page.disk && page.disk.total ? window.amount(page.disk.used) + " of " + window.amount(page.disk.total) + " used" : ""
            ceiling: 0
            say: page.rate
            lines: !page.disk ? [] : [{ name: "Reading", colour: window.series[0], values: page.disk.readHistory },
                                      { name: "Writing", colour: window.series[1], values: page.disk.writeHistory }]
            Key { colour: window.series[0]; label: "Reading"; value: page.disk ? page.rate(page.disk.read) : "" }
            Key { label: "Read in all"; value: page.disk ? window.amount(page.disk.readTotal) : "" }
            Key { colour: window.series[1]; label: "Writing"; value: page.disk ? page.rate(page.disk.write) : "" }
            Key { label: "Written in all"; value: page.disk ? window.amount(page.disk.writtenTotal) : "" }
        }
        // Only where there is a graphics chip that can be read
        Repeater {
            model: page.gpus.length
            Section {
                id: graphics
                required property int index
                readonly property var chip: page.gpus[index] || ({})
                readonly property bool told: typeof chip.percent === "number"
                width: column.width
                tall: page.tall
                visible: told || !!chip.mhz
                title: page.gpus.length > 1 ? "Graphics " + (index + 1) : "Graphics"
                aside: (chip.name || "") + (chip.temperature ? ", " + Math.round(chip.temperature) + " °C" : "")
                ceiling: told ? 100 : chip.maxMhz || 0
                say: told ? (v => Math.round(v) + "%") : (v => Math.round(v) + " MHz")
                lines: [{ name: told ? "Busy" : "Clock", colour: window.series[0], values: chip.history || [] }]
                Key {
                    colour: window.series[0]
                    label: graphics.told ? "Busy" : "Clock speed"
                    value: graphics.told ? Math.round(graphics.chip.percent) + "%" : Math.round(graphics.chip.mhz || 0) + " MHz"
                }
                Key { visible: graphics.told && !!graphics.chip.mhz; label: "Clock speed"; value: Math.round(graphics.chip.mhz || 0) + " MHz" }
                Key { visible: !!graphics.chip.memoryTotal; label: "Memory"; value: window.amount(graphics.chip.memoryUsed) + " of " + window.amount(graphics.chip.memoryTotal) }
                Txt { visible: !graphics.told; text: "This chip does not say how busy it is."; color: window.muted; font.pixelSize: 12 }
            }
        }
        Row {
            x: 2
            spacing: 28
            bottomPadding: 4
            Txt { text: "On for " + window.lasting(window.reading.uptime || 0); color: window.muted; font.pixelSize: 12 }
            Txt { text: (window.reading.apps || []).length + " apps and services"; color: window.muted; font.pixelSize: 12 }
            Txt { text: "Load " + (window.reading.load || 0).toFixed(2); color: window.muted; font.pixelSize: 12 }
        }
    }
}
