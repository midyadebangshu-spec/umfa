// A new icon on the deck (an app opened, a USB stick plugged in) rises into its place.
// Only when the deck has grown: Plasma also swaps one icon for another, as an app
// starts, and that must not jump. Plain QtQuick, so that the preview runs it too.
import QtQuick

Item {
    id: arrivals
    property bool still: false
    property bool settled: false   // false while the deck is first filling
    property var seen: []
    property int count: 0
    visible: false

    Timer { interval: 4000; running: true; onTriggered: arrivals.settled = true }

    function look(icons) {
        let grown = icons.length - count
        count = icons.length
        const known = seen.filter(icon => !!icon)
        for (const icon of icons) {
            if (known.indexOf(icon) >= 0) continue
            known.push(icon)
            if (settled && !still && grown > 0) {
                lift.createObject(arrivals, { icon: icon })
                grown -= 1
            }
        }
        seen = known
    }

    Component {
        id: lift
        Item {
            id: one
            property Item icon
            Translate { id: shift; y: 26 }
            Scale {
                id: grow
                origin.x: one.icon ? one.icon.width / 2 : 0
                origin.y: one.icon ? one.icon.height / 2 : 0
                yScale: xScale
                xScale: 0.5
            }
            Component.onCompleted: { icon.transform = [grow, shift]; go.start() }
            ParallelAnimation {
                id: go
                NumberAnimation { target: shift; property: "y"; to: 0; duration: 420; easing.type: Easing.OutBack; easing.overshoot: 1.6 }
                NumberAnimation { target: grow; property: "xScale"; to: 1; duration: 340; easing.type: Easing.OutCubic }
                onFinished: {
                    if (one.icon) one.icon.transform = []
                    one.destroy()
                }
            }
        }
    }
}
