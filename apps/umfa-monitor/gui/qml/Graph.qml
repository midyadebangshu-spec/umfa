import QtQuick

// The last minute as smooth lines that slide, over a ruled field. The newest is
// drawn one step beyond the right edge and comes into view over the second
Item {
    id: graph
    property var lines: []        // { name, colour, values }
    property real ceiling: 100    // the top of the graph; 0 fits it to what it holds
    property var say: v => Math.round(v) + "%"
    property int highlight: -1    // the line to bring forward
    readonly property int shown: 60
    readonly property real gutter: 68
    readonly property real highest: {
        if (ceiling) return ceiling
        let most = 10240
        for (const l of lines) for (const v of l.values || []) most = Math.max(most, v)
        // A round figure above the highest, in the units it will be written in
        const unit = Math.pow(1024, Math.floor(Math.log(most) / Math.log(1024)))
        const of = most / unit, step = Math.pow(10, Math.floor(Math.log10(of)))
        return Math.ceil(of * 1.1 / step) * step * unit
    }
    property real slide: 1        // how far the newest has come into view
    property double since: 0
    onLinesChanged: { since = Date.now(); slide = window.motion ? 0 : 1; paint.requestPaint() }
    onHighestChanged: paint.requestPaint()
    onHighlightChanged: paint.requestPaint()
    Timer {
        interval: 50
        repeat: true
        running: graph.visible && window.motion > 0 && window.visibility !== Window.Minimized && graph.slide < 1
        onTriggered: graph.slide = Math.min(1, (Date.now() - graph.since) / 1000)
    }

    Item {
        id: field
        z: 1        // the readout may reach over the labels
        anchors { fill: parent; rightMargin: graph.gutter; bottomMargin: 18 }
        readonly property real step: width / graph.shown

        Repeater {
            model: 5
            Rectangle { required property int index; y: Math.round(index * (field.height - 1) / 4); width: field.width; height: 1; color: window.line }
        }
        Repeater {
            model: 7
            Rectangle { required property int index; x: Math.round(index * (field.width - 1) / 6); height: field.height; width: 1; color: window.line }
        }
        Item {
            anchors.fill: parent
            clip: true
            Canvas {
                id: paint
                x: -graph.slide * field.step
                width: field.width + field.step
                height: field.height
                onAvailableChanged: requestPaint()
                onWidthChanged: requestPaint()
                onHeightChanged: requestPaint()
                onPaint: {
                    const c = getContext("2d"), dx = field.step
                    c.reset()
                    c.lineJoin = "round"
                    const y = v => height - 1.5 - Math.max(0, Math.min(1, v / graph.highest)) * (height - 3)
                    graph.lines.forEach((line, which) => {
                        const v = line.values || [], n = v.length
                        if (n < 2) return
                        const xs = v.map((_, i) => width - (n - 1 - i) * dx), ys = v.map(y)
                        // Slopes that never carry the curve past the readings themselves
                        const rise = [], m = []
                        for (let i = 0; i < n - 1; i++) rise.push((ys[i + 1] - ys[i]) / dx)
                        for (let i = 0; i < n; i++) {
                            const a = rise[Math.max(0, i - 1)], b = rise[Math.min(n - 2, i)]
                            m.push(a * b <= 0 ? 0 : (a + b) / 2)
                        }
                        for (let i = 0; i < n - 1; i++) {
                            if (rise[i] === 0) { m[i] = 0; m[i + 1] = 0; continue }
                            const a = m[i] / rise[i], b = m[i + 1] / rise[i], s = a * a + b * b
                            if (s > 9) { const t = 3 / Math.sqrt(s); m[i] = t * a * rise[i]; m[i + 1] = t * b * rise[i] }
                        }
                        c.globalAlpha = graph.highlight < 0 || graph.highlight === which ? 1 : 0.18
                        c.lineWidth = graph.highlight === which ? 2.5 : 1.6
                        c.strokeStyle = line.colour
                        c.beginPath()
                        c.moveTo(xs[0], ys[0])
                        for (let i = 0; i < n - 1; i++)
                            c.bezierCurveTo(xs[i] + dx / 3, ys[i] + m[i] * dx / 3, xs[i + 1] - dx / 3, ys[i + 1] - m[i + 1] * dx / 3, xs[i + 1], ys[i + 1])
                        c.stroke()
                    })
                }
            }
        }
        // What each line read at the moment pointed at
        MouseArea {
            id: probe
            anchors.fill: parent
            hoverEnabled: true
            acceptedButtons: Qt.NoButton
            readonly property int ago: Math.max(0, Math.min(graph.shown - 1, Math.round((width - mouseX) / field.step)))
        }
        Rectangle { visible: probe.containsMouse; x: Math.round(field.width - probe.ago * field.step); width: 1; height: field.height; color: window.muted }
        Rectangle {
            visible: probe.containsMouse && graph.lines.length > 0
            x: probe.mouseX > field.width / 2 ? probe.mouseX - width - 12 : probe.mouseX + 12
            y: 4
            z: 2
            width: told.width + 20
            height: told.height + 14
            radius: 8
            color: window.night ? "#F21C2029" : "#F7FFFFFF"
            border.width: 1
            border.color: window.line
            Column {
                id: told
                x: 10
                y: 7
                spacing: 2
                Txt { text: probe.ago === 0 ? "Now" : probe.ago + " seconds ago"; color: window.muted; font.pixelSize: 12 }
                Grid {
                    columns: graph.lines.length > 4 ? 4 : 1
                    columnSpacing: 12
                    Repeater {
                        model: graph.lines.length
                        Row {
                            id: one
                            required property int index
                            spacing: 6
                            readonly property var line: graph.lines[index] || ({ values: [] })
                            // The newest reading is still sliding in: what is at the edge is the one before it
                            readonly property var value: line.values[line.values.length - 1 - probe.ago - (graph.slide < 0.5 ? 1 : 0)]
                            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 2; color: one.line.colour || "transparent" }
                            Txt { text: one.line.name + "  " + (one.value === undefined ? "" : graph.say(one.value)); font.pixelSize: 12 }
                        }
                    }
                }
            }
        }
    }
    Repeater {
        // The top and the middle: more would crowd a short graph
        model: [1, 0.5]
        Txt {
            required property real modelData
            x: field.width + 8
            y: Math.round((1 - modelData) * (field.height - 1)) - 7
            text: graph.say(graph.highest * modelData)
            color: window.muted
            font.pixelSize: 12
        }
    }
    Repeater {
        model: ["1 min", "50 s", "40 s", "30 s", "20 s", "10 s"]
        Txt {
            required property string modelData
            required property int index
            x: Math.round(index * (field.width - 1) / 6) + 4
            y: field.height + 3
            text: modelData
            color: window.muted
            font.pixelSize: 12
        }
    }
}
