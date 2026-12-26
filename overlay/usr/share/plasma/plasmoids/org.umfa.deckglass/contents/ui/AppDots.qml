// The dots under an open app: one for each of its windows, three at the most.
// Plain QtQuick, so that the preview runs the same code as Plasma.
import QtQuick

Row {
    id: dots
    property int windows: 0
    property color tint: "#FFCC00"
    spacing: 4
    Repeater {
        model: Math.max(0, Math.min(3, dots.windows))
        Rectangle {
            width: 7
            height: 7
            radius: 3.5
            color: dots.tint
            // A thin dark ring, or a dot is lost on a bright wallpaper
            border.width: 0.5
            border.color: "#40000000"
        }
    }
}
