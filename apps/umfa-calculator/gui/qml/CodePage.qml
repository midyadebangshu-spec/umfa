import QtQuick

// Programming: one value in four bases, and the operations on its bits
Item {
    id: page
    readonly property var code: JSON.parse(backend.code || '{"sum":"","preview":"","problem":"","base":10,"bits":64,"values":["","","",""],"tape":[]}')

    Display {
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: bases.top; leftMargin: 24; rightMargin: 24; bottomMargin: 8 }
        figure: 32
        tape: page.code.tape
        sum: page.code.sum
        preview: page.code.preview
        problem: page.code.problem
        onReused: index => backend.codeReuse(index)
    }

    Column {
        id: bases
        anchors { left: parent.left; right: parent.right; bottom: pad.top; leftMargin: 16; rightMargin: 16; bottomMargin: 8 }
        spacing: 2
        Repeater {
            model: [["HEX", 16], ["DEC", 10], ["OCT", 8], ["BIN", 2]]
            Rectangle {
                id: row
                required property var modelData
                required property int index
                readonly property bool current: page.code.base === modelData[1]
                width: parent.width
                // Sixty-four ones and noughts take two lines
                height: Math.max(26, figures.implicitHeight + 8)
                radius: 13
                color: current ? window.sign : over.containsMouse ? window.keyUp : "transparent"
                border.width: activeFocus ? 2 : 0
                border.color: window.ink
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData[0] + " " + page.code.values[index]
                Accessible.checked: current
                Keys.onSpacePressed: window.press("base" + modelData[1])
                Txt { x: 12; y: 5; text: row.modelData[0]; font.pixelSize: 12; font.weight: Font.DemiBold; color: row.current ? window.ink : window.muted }
                Txt {
                    id: figures
                    anchors { left: parent.left; leftMargin: 56; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                    horizontalAlignment: Text.AlignRight
                    wrapMode: Text.Wrap
                    text: page.code.values[row.index]
                    font.pixelSize: 14
                    color: row.current ? window.ink : window.muted
                }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.press("base" + row.modelData[1]) }
            }
        }
    }

    Column {
        id: pad
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 16 }
        spacing: 6
        readonly property real cell: (width - 5 * 6) / 6

        Key {
            width: pad.width
            height: 28
            small: true
            text: page.code.bits + " bits"
            name: "Width: " + text
            onPressed: window.press("bits")
        }
        Grid {
            columns: 6
            spacing: 6
            Repeater {
                // what it shows, what it sends, and its kind
                model: [["AND", "AND", 1], ["OR", "OR", 1], ["XOR", "XOR", 1], ["NOT", "NOT", 1], ["<<", "<<", 1], [">>", ">>", 1],
                    ["A", "A", 0], ["B", "B", 0], ["7", "7", 0], ["8", "8", 0], ["9", "9", 0], ["÷", "÷", 1],
                    ["C", "C", 0], ["D", "D", 0], ["4", "4", 0], ["5", "5", 0], ["6", "6", 0], ["×", "×", 1],
                    ["E", "E", 0], ["F", "F", 0], ["1", "1", 0], ["2", "2", 0], ["3", "3", 0], ["−", "−", 1],
                    ["( )", "( )", 1], ["mod", "mod", 1], ["AC", "clear", 1], ["0", "0", 0], ["⌫", "back", 0], ["+", "+", 1]]
                Key {
                    required property var modelData
                    // A figure the base does not have is greyed
                    readonly property bool figure: /^[0-9A-F]$/.test(modelData[1])
                    enabled: !figure || parseInt(modelData[1], 16) < page.code.base
                    opacity: enabled ? 1 : 0.3
                    width: pad.cell
                    height: 40
                    small: modelData[0].length > 1
                    text: modelData[0]
                    kind: modelData[2]
                    onPressed: window.press(modelData[1])
                }
            }
        }
        Key { width: pad.width; height: 44; text: "="; name: "Equals"; kind: 2; onPressed: window.press("=") }
    }
}
