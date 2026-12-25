import QtQuick

// The top of Discover: the day's theme, its four apps in a glass deck, and a
// picture of the one under the pointer
Item {
    id: hero
    height: 416
    readonly property var cards: window.home.featured
    property int picked: 0
    property int shown: 0
    property real fade: 1
    readonly property var app: cards[Math.min(shown, cards.length - 1)] || ({ id: "", name: "", summary: "", icon: "", shot: "", colour_dark: "", colour_light: "" })
    readonly property color wash: (window.night ? app.colour_dark : app.colour_light) || (window.night ? "#3A4152" : "#9AA3B5")

    function pick(i) {
        if (i === picked || i < 0 || i >= cards.length) return
        picked = i
        swap.restart()
    }
    onCardsChanged: { picked = Math.min(picked, Math.max(0, cards.length - 1)); shown = picked; fade = 1 }
    SequentialAnimation {
        id: swap
        NumberAnimation { target: hero; property: "fade"; to: 0; duration: 140 * window.motion }
        ScriptAction { script: hero.shown = hero.picked }
        NumberAnimation { target: hero; property: "fade"; to: 1; duration: 220 * window.motion }
    }

    Item {
        anchors.fill: parent
        clip: true
        Rectangle { anchors.fill: parent; color: window.soft }
        // The app's own colour washes in from the left
        Rectangle {
            anchors.fill: parent
            opacity: window.night ? 0.55 : 0.3
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: hero.wash }
                GradientStop { position: 0.85; color: Qt.rgba(hero.wash.r, hero.wash.g, hero.wash.b, 0) }
            }
        }
        // Without a picture (or a network) the app's icon stands there
        AppIcon {
            anchors { right: parent.right; rightMargin: 90; verticalCenter: parent.verticalCenter }
            width: 160
            height: 160
            visible: picture.status !== Image.Ready
            opacity: hero.fade
            source: hero.app.icon
            name: hero.app.name
        }
        Item {
            x: parent.width - Math.min(500, parent.width - 380) + 18 + (1 - hero.fade) * 16
            y: 36 + (1 - hero.fade) * 10
            width: Math.min(500, parent.width - 380)
            height: parent.height - 36
            opacity: hero.fade
            visible: picture.status === Image.Ready
            Rectangle { anchors { fill: parent; margins: -10 } radius: 24; color: window.night ? "#1F000000" : "#08000000" }
            Rectangle { anchors { fill: parent; margins: -4 } radius: 18; color: window.night ? "#29000000" : "#0D000000" }
            Rectangle { anchors.fill: parent; radius: 14; color: window.night ? "#66000000" : "#1F000000" }
            Image {
                id: picture
                anchors { fill: parent; margins: 8 }
                source: hero.visible ? hero.app.shot || "" : ""
                fillMode: Image.PreserveAspectCrop
                horizontalAlignment: Image.AlignLeft
                verticalAlignment: Image.AlignTop
                clip: true
                asynchronous: true
                mipmap: true
            }
        }
    }
    Corners { radius: 20 }

    Column {
        x: 32
        y: 30
        width: 330
        spacing: 0
        Txt { width: parent.width + 8; text: window.home.theme.heading; font.pixelSize: 32; font.weight: Font.DemiBold; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 24 }
        Item { width: 1; height: 6 }
        Txt { width: parent.width; text: window.home.theme.blurb; color: window.muted; wrapMode: Text.WordWrap; maximumLineCount: 2 }
        Item { width: 1; height: 28 }
        Column {
            width: parent.width
            spacing: 4
            opacity: hero.fade
            visible: hero.cards.length > 0
            Txt { width: parent.width; text: hero.app.name; font.pixelSize: 20; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: hero.app.summary; color: window.muted }
            Item { width: 1; height: 10 }
            Row {
                spacing: 12
                Pill {
                    filled: true
                    implicitHeight: 38
                    implicitWidth: progress >= 0 ? 38 : 128
                    progress: window.percentOf(hero.app.id)
                    text: window.pillText(hero.app.id)
                    onClicked: window.act(hero.app.id, null)
                }
                Pill { quiet: true; implicitHeight: 38; text: "Details"; onClicked: window.open(hero.app.id, null) }
            }
        }
    }

    // The deck: its icons grow towards the pointer, like the one on the desktop
    Rectangle {
        id: deck
        property real pointer: -1000
        x: 28
        anchors { bottom: parent.bottom; bottomMargin: 22 }
        width: icons.width + 24
        height: 72
        radius: 24
        visible: hero.cards.length > 0
        color: window.night ? "#99161920" : "#A6FFFFFF"
        border.width: 1
        border.color: window.night ? "#29FFFFFF" : "#1A14151A"
        Rectangle { x: 22; y: 1; width: parent.width - 44; height: 1; color: window.night ? "#24FFFFFF" : "#CCFFFFFF" }

        MouseArea {
            id: over
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            function under(x) { return Math.floor((x - 7) / 62) }
            onPositionChanged: mouse => { deck.pointer = mouse.x - 12; hero.pick(under(mouse.x)) }
            onExited: deck.pointer = -1000
            onClicked: mouse => {
                const i = under(mouse.x)
                if (i >= 0 && i < hero.cards.length) window.open(hero.cards[i].id, slots.itemAt(i))
            }
        }
        Row {
            id: icons
            x: 12
            y: 10
            spacing: 10
            Repeater {
                id: slots
                model: hero.cards
                Item {
                    id: slot
                    required property var modelData
                    required property int index
                    readonly property real near: Math.max(0, 1 - Math.abs(deck.pointer - (index * 62 + 26)) / 96)
                    width: 52
                    height: 52
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.name
                    onActiveFocusChanged: if (activeFocus) hero.pick(index)
                    Keys.onReturnPressed: window.open(modelData.id, slot)
                    Keys.onSpacePressed: window.open(modelData.id, slot)
                    Rectangle { anchors.fill: parent; anchors.margins: -3; radius: 16; color: "transparent"; border.width: slot.activeFocus ? 2 : 0; border.color: window.ink }
                    AppIcon {
                        width: 52
                        height: 52
                        source: slot.modelData.icon
                        name: slot.modelData.name
                        transformOrigin: Item.Bottom
                        scale: 1 + 0.42 * slot.near
                        y: -12 * slot.near
                        Behavior on scale { NumberAnimation { duration: 130 * window.motion; easing.type: Easing.OutQuad } }
                        Behavior on y { NumberAnimation { duration: 130 * window.motion; easing.type: Easing.OutQuad } }
                    }
                    Rectangle { anchors { horizontalCenter: parent.horizontalCenter; top: parent.bottom; topMargin: 2 } width: 5; height: 5; radius: 2.5; color: "#FFCC00"; visible: hero.picked === slot.index }
                }
            }
        }
    }
}
