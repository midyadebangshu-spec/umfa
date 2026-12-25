import QtQuick

// Basic, and Advanced, which adds the keys above
Item {
    id: page
    property bool advanced: false

    Display {
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: pad.top; leftMargin: 24; rightMargin: 24; bottomMargin: 16 }
        tape: window.tape
        sum: backend.sum
        preview: backend.preview
        problem: backend.problem
        onReused: index => backend.reuse(index)
    }

    Column {
        id: pad
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 16 }
        spacing: 8
        readonly property real cell: (width - 3 * 8) / 4

        Grid {
            visible: page.advanced
            columns: 4
            spacing: 8
            Repeater {
                model: [["sin", "Sine"], ["cos", "Cosine"], ["tan", "Tangent"], ["√", "Square root"],
                    ["ln", "Natural logarithm"], ["log", "Logarithm"], ["^", "Power"], ["!", "Factorial"],
                    ["π", "Pi"], ["e", "e"], ["(", "Open bracket"], [")", "Close bracket"]]
                Key {
                    required property var modelData
                    width: pad.cell
                    height: 36
                    small: true
                    text: modelData[0]
                    name: modelData[1]
                    onPressed: window.press(modelData[0])
                }
            }
        }
        Key {
            visible: page.advanced
            width: pad.width
            height: 28
            small: true
            text: backend.degrees ? "Angles in degrees" : "Angles in radians"
            name: text
            onPressed: window.press("angle")
        }
        Grid {
            columns: 4
            spacing: 8
            Repeater {
                // what it shows, what it sends, its name, and its kind
                model: [["C", "clear", "Clear", 1], ["( )", "( )", "Brackets", 1], ["%", "%", "Percent", 1], ["÷", "÷", "Divide", 1],
                    ["7", "7", "7", 0], ["8", "8", "8", 0], ["9", "9", "9", 0], ["×", "×", "Multiply", 1],
                    ["4", "4", "4", 0], ["5", "5", "5", 0], ["6", "6", "6", 0], ["−", "−", "Subtract", 1],
                    ["1", "1", "1", 0], ["2", "2", "2", 0], ["3", "3", "3", 0], ["+", "+", "Add", 1],
                    ["0", "0", "0", 0], [".", ".", "Point", 0], ["⌫", "back", "Delete", 0], ["=", "=", "Equals", 2]]
                Key {
                    required property var modelData
                    width: pad.cell
                    height: page.advanced ? 46 : 60
                    text: modelData[0]
                    name: modelData[2]
                    kind: modelData[3]
                    onPressed: window.press(modelData[1])
                }
            }
        }
    }
}
