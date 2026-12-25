import QtQuick

// One section: its name, a line about it, and what can be changed
Flickable {
    id: page
    property bool current: false
    property string name: ""
    property string heading: (window.sections.find(s => s[0] === name) || ["", ""])[1]
    property string blurb: (window.sections.find(s => s[0] === name) || ["", "", ""])[2]
    default property alias content: column.data
    anchors.fill: parent
    contentHeight: column.height + 48
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    visible: current
    onCurrentChanged: if (current) { contentY = 0; if (window.motion) rise.restart() }
    ParallelAnimation {
        id: rise
        NumberAnimation { target: column; property: "opacity"; from: 0; to: 1; duration: 240 }
        NumberAnimation { target: column; property: "y"; from: 38; to: 22; duration: 320; easing.type: Easing.OutCubic }
    }

    Column {
        id: column
        x: 28
        y: 22
        width: Math.min(page.width - 56, 680)
        spacing: 12
        Column {
            width: parent.width
            spacing: 3
            bottomPadding: 4
            Txt { text: page.heading; font.pixelSize: 22; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: page.blurb; color: window.muted; wrapMode: Text.Wrap }
        }
    }
}
