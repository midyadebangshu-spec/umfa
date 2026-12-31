// Something has landed in the Trash: its icon hops and settles.
// Plain QtQuick, so that the preview runs the same code as Plasma.
import QtQuick

Item {
    id: bump
    property Item target
    property bool still: false
    property int count: -1      // things in the Trash; -1 until first known
    property int latest: -1
    property bool armed: false  // not while the first list is being read
    visible: false

    Timer { interval: 3000; running: true; onTriggered: bump.armed = true }

    function now(things) {
        if (things < 0) return
        latest = things
        settle.restart()
    }
    // A list being read again can show nothing for a moment: wait for it to rest
    Timer {
        id: settle
        interval: 200
        onTriggered: {
            if (bump.armed && !bump.still && bump.count >= 0 && bump.latest > bump.count) bump.hop()
            bump.count = bump.latest
        }
    }
    function hop() {
        if (!target) return
        target.transform = [grow, lift]
        move.restart()
    }

    Translate { id: lift }
    Scale {
        id: grow
        origin.x: bump.target ? bump.target.width / 2 : 0
        origin.y: bump.target ? bump.target.height : 0
    }
    SequentialAnimation {
        id: move
        ParallelAnimation {
            NumberAnimation { target: lift; property: "y"; to: -9; duration: 130; easing.type: Easing.OutQuad }
            NumberAnimation { target: grow; properties: "xScale,yScale"; to: 1.18; duration: 130; easing.type: Easing.OutQuad }
        }
        ParallelAnimation {
            NumberAnimation { target: lift; property: "y"; to: 0; duration: 380; easing.type: Easing.OutBounce }
            NumberAnimation { target: grow; properties: "xScale,yScale"; to: 1; duration: 260; easing.type: Easing.OutCubic }
        }
    }
}
