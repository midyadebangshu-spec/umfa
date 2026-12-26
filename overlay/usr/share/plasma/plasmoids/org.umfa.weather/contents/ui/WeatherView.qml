// The weather in its two sizes: medium shows now and the next four days, large
// adds the next hours. Before a city is chosen it asks for one. Plain QtQuick:
// it shows `report`, as `umfa-weather show` prints it.
import QtQuick
import "../../../org.umfa.clock/contents/ui" as Clock
import "weather.js" as Weather

Clock.WidgetPane {
    id: view
    // As it stands this is an example, for the Widgets app; Plasma gives its own,
    // which is null until the first answer is in
    property var report: Weather.sample
    property bool fahrenheit: Qt.locale().measurementSystem === Locale.ImperialUSSystem
    // While a city is being chosen; `cityText` is the list, given by then
    property bool picking: false
    property string cityText
    signal chosen(int id)

    readonly property bool large: height >= 210
    readonly property string state_: report ? report.state : ""
    readonly property bool told: state_ === "ok" || state_ === "old"

    function degrees(celsius) { return Weather.degrees(celsius, fahrenheit) }
    function day(weekday) { return Qt.locale().dayName(weekday, Locale.ShortFormat) }

    implicitWidth: 252
    implicitHeight: 136
    Accessible.role: Accessible.StaticText
    Accessible.name: told ? "Weather, " + report.city + ", " + degrees(report.now.temp) + ", " + Weather.words(report.now.code, report.now.day)
        : "Weather"

    component Words: Text {
        color: view.ink
        textFormat: Text.PlainText
        elide: Text.ElideRight
        font.family: "Inter"
        font.pixelSize: 12
    }

    // The city's name, which is also the way to another one
    Words {
        visible: !view.picking && view.state_ !== "nocity"
        x: 16; y: view.large ? 12 : 9
        width: Math.min(implicitWidth, view.width - 32)
        text: view.report && view.report.city ? view.report.city : "Weather"
        color: view.muted
        font.underline: change.containsMouse || activeFocus
        activeFocusOnTab: true
        Keys.onReturnPressed: view.picking = true
        Accessible.role: Accessible.Button
        Accessible.name: "Change city, " + text
        MouseArea {
            id: change
            anchors.fill: parent
            anchors.margins: -4
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: view.picking = true
        }
    }

    // No city yet
    Column {
        visible: !view.picking && view.state_ === "nocity"
        anchors.centerIn: parent
        spacing: 8
        Words {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Weather"
            color: view.muted
        }
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: choose.implicitWidth + 32
            height: 32
            radius: 16
            color: view.dark ? (press.containsMouse ? "#40FFFFFF" : "#2AFFFFFF") : (press.containsMouse ? "#2414151A" : "#1414151A")
            border.width: activeFocus ? 1 : 0
            border.color: view.ink
            activeFocusOnTab: true
            Keys.onReturnPressed: view.picking = true
            Accessible.role: Accessible.Button
            Accessible.name: choose.text
            Words { id: choose; anchors.centerIn: parent; text: "Choose your city"; font.weight: Font.DemiBold }
            MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: view.picking = true }
        }
        Words {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Uses the internet"
            color: view.muted
            font.pixelSize: 11
        }
    }

    Words {
        visible: !view.picking && view.state_ === "offline"
        anchors.centerIn: parent
        width: view.width - 32
        horizontalAlignment: Text.AlignHCenter
        text: "No connection"
        font.pixelSize: 15
    }

    // Now
    Item {
        visible: !view.picking && view.told
        anchors.fill: parent

        Words {
            x: 16; y: view.large ? 28 : 22
            text: view.told ? view.degrees(view.report.now.temp) : ""
            font.weight: Font.DemiBold
            font.pixelSize: view.large ? 44 : 38
        }
        Words {
            x: 16; y: view.large ? 82 : 68
            width: view.width - 32
            // An older forecast says from when it is
            text: !view.told ? "" : Weather.words(view.report.now.code, view.report.now.day)
                + (view.state_ === "old" ? " · at " + Qt.formatTime(new Date(view.report.fetched * 1000), "hh:mm") : "")
        }
        WeatherIcon {
            x: view.width - width - 16; y: view.large ? 26 : 20
            width: view.large ? 54 : 46
            height: width
            dark: view.dark
            kind: view.told ? Weather.kind(view.report.now.code) : "cloud"
            day: view.told ? view.report.now.day : true
        }

        // The next hours, in the large one
        Row {
            visible: view.large
            x: 10; y: 102
            Repeater {
                model: view.large && view.told ? view.report.hours.slice(0, 5) : []
                Column {
                    id: hour
                    required property var modelData
                    width: (view.width - 20) / 5
                    spacing: 2
                    Words { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: (hour.modelData.hour < 10 ? "0" : "") + hour.modelData.hour + ":00"; color: view.muted; font.pixelSize: 10 }
                    WeatherIcon { anchors.horizontalCenter: parent.horizontalCenter; width: 20; height: 20; dark: view.dark; kind: Weather.kind(hour.modelData.code); day: hour.modelData.day }
                    Words { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: view.degrees(hour.modelData.temp) }
                }
            }
        }
        Rectangle {
            visible: view.large
            x: 16; y: 156
            width: view.width - 32
            height: 1
            color: view.dark ? "#24FFFFFF" : "#1F14151A"
        }

        // The next days
        Row {
            x: view.large ? 10 : 16
            y: view.large ? 162 : 86
            Repeater {
                model: view.told ? view.report.days : []
                Column {
                    id: next
                    required property var modelData
                    width: view.large ? (view.width - 20) / 4 : (view.width - 32) / 4
                    spacing: view.large ? 2 : 0
                    Words {
                        width: parent.width
                        horizontalAlignment: view.large ? Text.AlignHCenter : Text.AlignLeft
                        text: view.day(next.modelData.weekday)
                        color: view.muted
                        font.pixelSize: 11
                    }
                    WeatherIcon { visible: view.large; anchors.horizontalCenter: parent.horizontalCenter; width: 20; height: 20; dark: view.dark; kind: Weather.kind(next.modelData.code) }
                    Row {
                        anchors.horizontalCenter: view.large ? parent.horizontalCenter : undefined
                        spacing: 5
                        Words { text: view.degrees(next.modelData.high); font.weight: Font.DemiBold }
                        Words { visible: view.large; text: view.degrees(next.modelData.low); color: view.muted }
                    }
                }
            }
        }
    }

    // Open-Meteo asks for this link wherever its numbers are shown
    Words {
        visible: !view.picking && view.told
        anchors { left: parent.left; leftMargin: 16; bottom: parent.bottom; bottomMargin: view.large ? 5 : 4 }
        text: "Weather data by Open-Meteo.com"
        color: view.muted
        font.pixelSize: 9
        font.underline: source.containsMouse || activeFocus
        activeFocusOnTab: true
        Keys.onReturnPressed: Qt.openUrlExternally("https://open-meteo.com/")
        Accessible.role: Accessible.Link
        Accessible.name: text
        MouseArea {
            id: source
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: Qt.openUrlExternally("https://open-meteo.com/")
        }
    }

    // Made only while wanted, so that the list of cities is not kept in memory
    Loader {
        anchors.fill: parent
        active: view.picking
        sourceComponent: CityPicker { host: view }
    }
}
