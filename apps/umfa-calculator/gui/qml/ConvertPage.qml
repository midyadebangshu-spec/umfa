import QtQuick

// Converter: choose the kind of measure and two units, and type
Item {
    id: page

    readonly property var kinds: JSON.parse(backend.units || "[]")
    property int kind: 0
    // Each kind keeps its own two units; -1 until chosen
    property var picked: ({})
    readonly property var chosen: kinds[kind] || ({ name: "", units: [], start: [0, 0] })
    readonly property int from: picked[kind] ? picked[kind][0] : chosen.start[0]
    readonly property int to: picked[kind] ? picked[kind][1] : chosen.start[1]
    property string typed: "1"
    readonly property var answer: JSON.parse(backend.convert(kind, from, to, typed) || '{"result":"","rate":"","problem":""}')
    readonly property string result: answer.result

    function pick(one, other) {
        const next = Object.assign({}, picked)
        next[kind] = [one, other]
        picked = next
    }
    function swap() {
        // What came out goes back in
        if (result !== "") typed = result.replace(/,/g, "")
        pick(to, from)
    }

    Flickable {
        anchors { fill: parent; leftMargin: 16; rightMargin: 16 }
        contentHeight: column.height + 16
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: column
            width: parent.width
            spacing: 12

            Grid {
                columns: 4
                spacing: 6
                Repeater {
                    model: page.kinds
                    Key {
                        required property var modelData
                        required property int index
                        width: (column.width - 3 * 6) / 4
                        height: 30
                        small: true
                        kind: page.kind === index ? 1 : 0
                        text: modelData.name
                        onPressed: page.kind = index
                    }
                }
            }

            Item { width: 1; height: 4 }

            // What is converted
            Rectangle {
                width: parent.width
                height: 120
                radius: 18
                color: window.key
                border.width: entry.activeFocus ? 2 : 0
                border.color: window.muted
                Choice {
                    x: 14
                    y: 14
                    width: 200
                    Accessible.name: "Convert from"
                    model: page.chosen.units.map(u => u.name)
                    at: page.from
                    onChosen: index => page.pick(index, page.to)
                }
                Txt { anchors { right: parent.right; rightMargin: 18; top: parent.top; topMargin: 21 } text: page.chosen.units[page.from] ? page.chosen.units[page.from].symbol : ""; color: window.muted; font.pixelSize: 14 }
                TextInput {
                    id: entry
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 18; rightMargin: 18; bottomMargin: 14 }
                    horizontalAlignment: TextInput.AlignRight
                    color: window.ink
                    selectionColor: "#FFCC00"
                    selectedTextColor: "#14151A"
                    font.family: "Inter"
                    font.pixelSize: 40
                    font.weight: Font.Medium
                    clip: true
                    activeFocusOnTab: true
                    inputMethodHints: Qt.ImhFormattedNumbersOnly
                    maximumLength: 18
                    selectByMouse: true
                    Accessible.name: "Amount"
                    text: page.typed
                    onTextEdited: page.typed = text
                }
            }

            Key {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 96
                height: 32
                small: true
                kind: 1
                text: "⇅  Swap"
                name: "Swap the units"
                onPressed: page.swap()
            }

            // What it comes to
            Rectangle {
                width: parent.width
                height: 120
                radius: 18
                color: window.key
                Choice {
                    x: 14
                    y: 14
                    width: 200
                    Accessible.name: "Convert to"
                    model: page.chosen.units.map(u => u.name)
                    at: page.to
                    onChosen: index => page.pick(page.from, index)
                }
                Txt { anchors { right: parent.right; rightMargin: 18; top: parent.top; topMargin: 21 } text: page.chosen.units[page.to] ? page.chosen.units[page.to].symbol : ""; color: window.muted; font.pixelSize: 14 }
                Txt {
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 18; rightMargin: 18; bottomMargin: 14 }
                    horizontalAlignment: Text.AlignRight
                    text: page.result || "—"
                    font.pixelSize: 40
                    font.weight: Font.Medium
                    fontSizeMode: Text.HorizontalFit
                    minimumPixelSize: 18
                    elide: Text.ElideRight
                    Accessible.name: "Result " + text
                }
            }

            Txt {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: page.answer.problem || page.answer.rate
                color: page.answer.problem ? window.ink : window.muted
                font.pixelSize: 13
            }
        }
    }
}
