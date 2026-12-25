import QtQuick

// One screenshot, large. Click or Escape closes; the arrow keys go along
Rectangle {
    id: box
    property int at: -1
    // The last one looked at, still named while the view fades away
    property int last: 0
    onAtChanged: if (at >= 0) last = at
    readonly property var shots: window.app.full || []
    function show(i) { at = i; forceActiveFocus() }
    function close() { at = -1 }
    function go(way) { if (at >= 0) at = Math.max(0, Math.min(shots.length - 1, at + way)) }
    color: "#D9000000"
    opacity: at >= 0 ? 1 : 0
    visible: opacity > 0
    Behavior on opacity { NumberAnimation { duration: 200 * window.motion } }
    Keys.onLeftPressed: go(-1)
    Keys.onRightPressed: go(1)
    Keys.onEscapePressed: close()
    // A click beside the picture closes; the wheel goes along
    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onClicked: box.close()
        property int turned: 0
        onWheel: wheel => {
            turned += wheel.angleDelta.y || wheel.angleDelta.x
            if (Math.abs(turned) >= 120) { box.go(turned > 0 ? -1 : 1); turned = 0 }
        }
    }
    Image {
        id: large
        anchors { fill: parent; leftMargin: 80; rightMargin: 80; topMargin: 56; bottomMargin: 56 }
        source: box.at >= 0 ? box.shots[box.at] || "" : source
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        mipmap: true
        scale: box.at >= 0 ? 1 : 0.94
        Behavior on scale { NumberAnimation { duration: 260 * window.motion; easing.type: Easing.OutCubic } }
    }
    Txt { anchors.centerIn: parent; color: "#FFFFFF"; text: large.status === Image.Error ? "Screenshot not available" : "Loading…"; visible: large.status !== Image.Ready }
    RoundButton { x: 20; anchors.verticalCenter: parent.verticalCenter; icon: "prev"; label: "Previous screenshot"; visible: box.at > 0; onClicked: box.go(-1) }
    RoundButton { anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter } icon: "next"; label: "Next screenshot"; visible: box.at >= 0 && box.at < box.shots.length - 1; onClicked: box.go(1) }
    RoundButton { anchors { right: parent.right; rightMargin: 20; top: parent.top; topMargin: 12 } icon: "close"; label: "Close"; onClicked: box.close() }
    Txt { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 } color: "#FFFFFF"; font.weight: Font.DemiBold; visible: box.shots.length > 1; text: (box.last + 1) + " of " + box.shots.length }
}
