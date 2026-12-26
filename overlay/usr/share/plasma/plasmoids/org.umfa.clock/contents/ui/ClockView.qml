// The clock in its three sizes, picked by how big the widget has been made: small
// is a dial with hands, the others are figures. Plain QtQuick: it shows `now`,
// and whoever holds it keeps that current.
import QtQuick

WidgetPane {
    id: view
    property date now: new Date()

    readonly property string kind: width < 200 ? "small" : height < 210 ? "medium" : "large"
    readonly property bool large: kind === "large"
    // 24-hour, as the clock on the deck is set
    readonly property string time: Qt.formatTime(now, "hh:mm")
    function said(format) { return now.toLocaleDateString(Qt.locale(), format) }

    implicitWidth: 252
    implicitHeight: 136
    Accessible.role: Accessible.StaticText
    Accessible.name: time + ", " + said("dddd, d MMMM yyyy")

    Item {
        id: dial
        visible: view.kind === "small"
        anchors.centerIn: parent
        width: Math.min(view.width, view.height) - 20
        height: width
        readonly property real radius: width / 2

        // The hours, with the quarters marked more strongly
        Repeater {
            model: 12
            Rectangle {
                required property int index
                readonly property bool quarter: index % 3 === 0
                x: dial.radius - width / 2
                width: quarter ? 2.5 : 1.5
                height: quarter ? 8 : 5
                radius: width / 2
                color: quarter ? view.ink : view.muted
                antialiasing: true
                transform: Rotation { origin.x: width / 2; origin.y: dial.radius; angle: index * 30 }
            }
        }

        component Hand: Rectangle {
            id: hand
            property real reach
            property real angle
            property real tail: 7
            x: parent.width / 2 - width / 2
            y: parent.height / 2 - reach
            height: reach + tail
            radius: width / 2
            color: view.ink
            antialiasing: true
            transform: Rotation { origin.x: hand.width / 2; origin.y: hand.reach; angle: hand.angle }
        }
        Hand { width: 3.5; reach: dial.radius * 0.52; angle: (view.now.getHours() % 12) * 30 + view.now.getMinutes() / 2 }
        Hand { width: 2.2; reach: dial.radius * 0.78; angle: view.now.getMinutes() * 6 }
        Rectangle {
            anchors.centerIn: parent
            width: 8
            height: 8
            radius: 4
            color: view.ink
        }
        // The seconds, thin and red, over the others
        Hand { width: 1.2; reach: dial.radius * 0.84; tail: 11; color: "#FF453A"; angle: view.now.getSeconds() * 6 }
        Rectangle {
            anchors.centerIn: parent
            width: 4
            height: 4
            radius: 2
            color: "#FF453A"
        }
    }

    Column {
        visible: view.kind !== "small"
        x: 18
        width: view.width - x * 2
        anchors.verticalCenter: parent.verticalCenter
        spacing: view.large ? 2 : 0

        Text {
            width: parent.width
            horizontalAlignment: view.large ? Text.AlignHCenter : Text.AlignLeft
            text: view.time
            color: view.ink
            fontSizeMode: Text.HorizontalFit
            minimumPixelSize: 22
            font.family: "Inter"
            font.weight: Font.DemiBold
            font.pixelSize: view.large ? 68 : 52
        }
        Text {
            width: parent.width
            visible: view.large
            horizontalAlignment: Text.AlignHCenter
            text: view.said("dddd")
            color: view.ink
            elide: Text.ElideRight
            font.family: "Inter"
            font.weight: Font.DemiBold
            font.pixelSize: 15
        }
        Text {
            width: parent.width
            horizontalAlignment: view.large ? Text.AlignHCenter : Text.AlignLeft
            text: view.said(view.large ? "d MMMM yyyy" : "dddd, d MMMM")
            color: view.muted
            elide: Text.ElideRight
            font.family: "Inter"
            font.pixelSize: view.large ? 12 : 13
        }
    }
}
