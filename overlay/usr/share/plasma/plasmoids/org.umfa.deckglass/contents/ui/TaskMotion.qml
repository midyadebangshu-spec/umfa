// What moves on one app's icon in the deck: the pulse while it starts, and the tick
// when its copy or download is done. Plain QtQuick; `task` is Plasma's own item.
import QtQuick

Item {
    id: motion
    property Item task
    property Item box            // the icon's box inside it
    property bool still: false
    readonly property var about: task ? task.model : null
    readonly property var launcher: task && task.smartLauncherItem ? task.smartLauncherItem : null
    readonly property int percent: launcher && launcher.progressVisible ? launcher.progress : -1
    anchors.fill: parent
    z: 2

    // Plasma spins a wheel over a starting app: one sign is enough, so it goes while
    // ours moves. With animations off, Plasma's stays
    function hush() {
        if (!box) return
        for (let i = 0; i < box.children.length; i++)
            if (box.children[i].sourceComponent !== undefined) box.children[i].opacity = still ? 1 : 0
    }
    onStillChanged: hush()
    Component.onCompleted: hush()

    LaunchPulse {
        target: motion.box
        still: motion.still
        running: !!motion.about && motion.about.IsStartup === true
    }
    onPercentChanged: tick.watch(percent)
    DoneTick {
        id: tick
        still: motion.still
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.rightMargin: 1
        anchors.topMargin: 4
    }
}
