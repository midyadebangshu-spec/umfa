// The calendar in its two sizes: medium shows three weeks around today, large
// the whole month. Plain QtQuick: it shows the month of `now`.
import QtQuick
import "../../../org.umfa.clock/contents/ui" as Clock

Clock.WidgetPane {
    id: view
    property date now: new Date()
    // 0 is Sunday; the system's own first day of the week
    property int firstDay: Qt.locale().firstDayOfWeek

    readonly property bool large: height >= 210
    readonly property int side: 8
    readonly property real cell: (width - side * 2) / 7

    readonly property int today: now.getDate()
    // Empty places before the 1st
    readonly property int lead: (new Date(now.getFullYear(), now.getMonth(), 1).getDay() - firstDay + 7) % 7
    readonly property int days: new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate()
    readonly property int weeks: Math.ceil((lead + days) / 7)
    readonly property int thisWeek: Math.floor((lead + today - 1) / 7)
    readonly property int rows: large ? weeks : 3
    // Last week, this week and the next, kept inside the month
    readonly property int firstRow: large ? 0 : Math.max(0, Math.min(thisWeek - 1, weeks - 3))
    // Large fills its height with the month's weeks; a four-week month is spaced as five
    readonly property real gridTop: large ? 62 : 50
    readonly property real pitch: Math.min(large ? 32 : 26, (height - gridTop - 6) / (large ? Math.max(weeks, 5) : 3))

    implicitWidth: 252
    implicitHeight: 136
    Accessible.role: Accessible.StaticText
    Accessible.name: "Calendar, today is " + now.toLocaleDateString(Qt.locale(), "dddd, d MMMM yyyy")

    Text {
        x: view.large ? 16 : 14
        y: view.large ? 14 : 10
        width: view.width - x * 2
        text: view.now.toLocaleDateString(Qt.locale(), "MMMM yyyy")
        color: view.ink
        elide: Text.ElideRight
        font.family: "Inter"
        font.weight: Font.DemiBold
        font.pixelSize: view.large ? 15 : 13
    }
    Repeater {
        model: 7
        Text {
            required property int index
            x: view.side + index * view.cell
            y: view.gridTop - 16
            width: view.cell
            horizontalAlignment: Text.AlignHCenter
            text: Qt.locale().dayName((view.firstDay + index) % 7, Locale.NarrowFormat)
            color: view.muted
            font.family: "Inter"
            font.pixelSize: 11
        }
    }
    Repeater {
        model: view.rows * 7
        Item {
            id: place
            required property int index
            readonly property int day: view.firstRow * 7 + index - view.lead + 1
            readonly property bool isToday: day === view.today
            x: view.side + (index % 7) * view.cell
            y: view.gridTop + Math.floor(index / 7) * view.pitch
            width: view.cell
            height: view.pitch
            visible: day >= 1 && day <= view.days

            Rectangle {
                anchors.centerIn: parent
                width: Math.min(22, view.pitch, view.cell)
                height: width
                radius: width / 2
                color: "#FFCC00"
                visible: place.isToday
            }
            Text {
                anchors.centerIn: parent
                text: place.day
                color: place.isToday ? "#14151A" : view.ink
                font.family: "Inter"
                font.weight: place.isToday ? Font.DemiBold : Font.Normal
                font.pixelSize: 12
            }
        }
    }
}
