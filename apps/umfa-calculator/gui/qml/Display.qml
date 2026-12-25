import QtQuick

// The paper tape, and under it the sum being typed and what it comes to
Item {
    id: display
    property var tape: []
    property string sum: ""
    property string preview: ""
    property string problem: ""
    property int figure: 48
    signal reused(int index)

    // At most fifty lines, so they are simply all there
    Flickable {
        id: paper
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: shown.top; bottomMargin: 8 }
        clip: true
        contentHeight: Math.max(height, lines.height)
        boundsBehavior: Flickable.StopAtBounds
        // The newest is what is looked for
        function toEnd() { contentY = contentHeight - height }
        onContentHeightChanged: Qt.callLater(toEnd)
        onHeightChanged: Qt.callLater(toEnd)

        Column {
            id: lines
            width: paper.width
            // Lies at the foot while there is room to spare
            y: Math.max(0, paper.height - height)
            spacing: 10
            Repeater {
                model: display.tape
                Item {
                    id: done
                    required property var modelData
                    required property int index
                    width: lines.width
                    height: figures.height
                    Accessible.role: Accessible.Button
                    Accessible.name: "Use " + modelData.answer
                    Column {
                        id: figures
                        width: parent.width
                        spacing: 2
                        Txt { width: parent.width; horizontalAlignment: Text.AlignRight; elide: Text.ElideLeft; text: done.modelData.sum; color: window.muted; font.pixelSize: 14 }
                        Txt { width: parent.width; horizontalAlignment: Text.AlignRight; elide: Text.ElideLeft; text: "= " + done.modelData.answer; color: pick.containsMouse ? window.ink : window.muted; font.pixelSize: 18; font.weight: Font.DemiBold }
                    }
                    MouseArea { id: pick; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: display.reused(done.index) }
                }
            }
        }
    }

    Column {
        id: shown
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        spacing: 4
        Rectangle { width: parent.width; height: 1; color: window.line }
        Txt {
            width: parent.width
            height: display.figure + 16
            horizontalAlignment: Text.AlignRight
            verticalAlignment: Text.AlignBottom
            elide: Text.ElideLeft
            text: display.sum || "0"
            font.pixelSize: display.figure
            font.weight: Font.Medium
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 18
            Accessible.name: text
        }
        Txt {
            width: parent.width
            height: 24
            horizontalAlignment: Text.AlignRight
            elide: Text.ElideLeft
            text: display.problem || (display.preview ? "= " + display.preview : "")
            color: display.problem ? window.ink : window.muted
            font.pixelSize: 18
        }
    }
}
