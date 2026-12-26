import QtQuick

// Umfa Photos: the design of the image viewer. These are its screens with made-up
// details, to be looked at; nothing in them works yet.
Item {
    id: app
    width: 900
    height: 640
    clip: true

    property string screen: "view"      // view, info, edit or folder
    property bool dark: true
    property var photos: []             // { full, thumb, name }
    property int current: 0
    property url glassSource            // the deck's LiquidGlass.qml

    readonly property color paper: dark ? "#0E1014" : "#FFFFFF"
    readonly property color card: dark ? "#171A22" : "#F5F6F8"
    readonly property color tonal: dark ? "#242A36" : "#ECEEF2"
    readonly property color line: dark ? "#242935" : "#E2E4E9"
    readonly property color ink: dark ? "#F1F3F6" : "#14151A"
    readonly property color muted: dark ? "#9BA3AF" : "#5F6673"
    readonly property color accent: "#FFCC00"
    readonly property var photo: photos.length ? photos[current] : ({ full: "", thumb: "", name: "" })

    Rectangle { anchors.fill: parent; color: app.paper }
    Loader {
        anchors.fill: parent
        active: app.photos.length > 0
        source: app.screen === "edit" ? "Editor.qml" : app.screen === "folder" ? "Folder.qml" : "Viewer.qml"
    }
}
