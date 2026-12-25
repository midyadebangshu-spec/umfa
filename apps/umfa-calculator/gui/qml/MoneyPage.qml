import QtQuick

// Finance: choose the sum, fill the boxes, read the answer as you type
Item {
    id: page

    // name, what it is for, and its boxes: label, then what it starts with
    readonly property var sums: [
        { kind: "loan", name: "Loan", about: "What a loan costs each month.", boxes: [["Loan amount", ""], ["Interest a year, %", ""], ["Years", ""]] },
        { kind: "savings", name: "Savings", about: "Paying in at the start of every month.", boxes: [["Each month", ""], ["Return a year, %", ""], ["Years", ""]] },
        { kind: "interest", name: "Interest", about: "Money left to grow, interest on interest.", boxes: [["Amount", ""], ["Interest a year, %", ""], ["Years", ""], ["Times a year it is added", "12"]] },
        { kind: "tax", name: "Tax", about: "GST, VAT or any tax by percent.", boxes: [["Amount", ""], ["Tax, %", ""]] },
        { kind: "discount", name: "Discount", about: "The price after money off.", boxes: [["Price", ""], ["Discount, %", ""]] }
    ]
    property int at: 0
    readonly property var chosen: sums[at]
    // Kept for each sum, so that switching loses nothing
    property var typed: sums.map(s => s.boxes.map(b => b[1]))
    readonly property var result: JSON.parse(backend.money(chosen.kind, typed[at].join("\n")) || '{"lines":[],"problem":""}')

    function set(box, text) {
        const next = typed.map(t => t.slice())
        next[at][box] = text
        typed = next
    }

    Row {
        id: tabs
        anchors { top: parent.top; left: parent.left; leftMargin: 16 }
        spacing: 6
        Repeater {
            model: page.sums
            Key {
                required property var modelData
                required property int index
                width: (page.width - 32 - 4 * 6) / 5
                height: 30
                small: true
                kind: page.at === index ? 1 : 0
                text: modelData.name
                onPressed: page.at = index
            }
        }
    }

    Flickable {
        anchors { top: tabs.bottom; topMargin: 12; left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 16; rightMargin: 16 }
        contentHeight: form.height + 16
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: form
            width: parent.width
            spacing: 12
            Txt { width: parent.width; wrapMode: Text.Wrap; text: page.chosen.about; color: window.muted; font.pixelSize: 14 }
            Repeater {
                model: page.chosen.boxes
                Column {
                    id: box
                    required property var modelData
                    required property int index
                    width: form.width
                    spacing: 6
                    Txt { text: box.modelData[0]; font.pixelSize: 12; font.weight: Font.DemiBold; color: window.muted }
                    Rectangle {
                        width: parent.width
                        height: 44
                        radius: 12
                        color: window.key
                        border.width: entry.activeFocus ? 2 : 1
                        border.color: entry.activeFocus ? window.muted : window.line
                        TextInput {
                            id: entry
                            anchors { fill: parent; leftMargin: 14; rightMargin: 14 }
                            verticalAlignment: TextInput.AlignVCenter
                            color: window.ink
                            selectionColor: "#FFCC00"
                            selectedTextColor: "#14151A"
                            font.family: "Inter"
                            font.pixelSize: 18
                            clip: true
                            activeFocusOnTab: true
                            inputMethodHints: Qt.ImhFormattedNumbersOnly
                            maximumLength: 20
                            Accessible.name: box.modelData[0]
                            text: page.typed[page.at][box.index]
                            onTextEdited: page.set(box.index, text)
                        }
                    }
                }
            }
            Rectangle {
                width: parent.width
                height: answers.height + 32
                radius: 16
                color: window.key
                visible: page.result.lines.length > 0 || page.result.problem !== ""
                Column {
                    id: answers
                    x: 16
                    y: 16
                    width: parent.width - 32
                    spacing: 10
                    Txt { visible: page.result.problem !== ""; text: page.result.problem; width: parent.width; wrapMode: Text.Wrap; font.pixelSize: 14 }
                    Repeater {
                        model: page.result.lines
                        Column {
                            required property var modelData
                            required property int index
                            width: answers.width
                            spacing: 2
                            Txt { width: parent.width; wrapMode: Text.Wrap; text: modelData[0]; color: window.muted; font.pixelSize: 12 }
                            Txt { width: parent.width; elide: Text.ElideRight; text: modelData[1]; font.pixelSize: index === 0 ? 32 : 18; font.weight: index === 0 ? Font.Medium : Font.DemiBold }
                        }
                    }
                }
            }
        }
    }
}
