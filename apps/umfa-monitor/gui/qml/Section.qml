import QtQuick

// One thing that is measured: its name, its graph, and what each line is now
Column {
    id: section
    property string title: ""
    property string aside: ""
    property var lines: []
    property real ceiling: 100
    property var say: v => Math.round(v) + "%"
    property real tall: 96
    default property alias legend: keys.data
    property alias highlight: graph.highlight
    spacing: 6
    Item {
        width: parent.width
        height: name.height
        Txt { id: name; x: 2; text: section.title; font.weight: Font.DemiBold; font.pixelSize: 14 }
        Txt { anchors { right: parent.right; rightMargin: 2; baseline: name.baseline } text: section.aside; color: window.muted; font.pixelSize: 12 }
    }
    Surface {
        width: parent.width
        height: section.tall + 20
        z: 1        // and over the legend under it
        radius: 10
        Graph {
            id: graph
            anchors { fill: parent; leftMargin: 10; rightMargin: 2; topMargin: 12; bottomMargin: 2 }
            lines: section.lines
            ceiling: section.ceiling
            say: section.say
        }
    }
    Flow {
        id: keys
        x: 2
        width: parent.width - 4
        spacing: 16
    }
}
