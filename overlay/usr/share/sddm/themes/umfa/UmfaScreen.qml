// The one screen behind both the login screen (Main.qml, run by SDDM) and the lock
// screen (LockScreen.qml, run by Plasma). Plain QtQuick: it only shows things and
// says what was asked for; whoever holds it does the logging in.
import QtQuick
import "../../../plasma/plasmoids/org.umfa.home/contents/ui" as Home

Item {
    id: screen

    property bool lockMode: false     // one user, already logged in
    property bool light: false
    property url picture              // wallpaper; empty for the plain background
    property Item behind: null        // a wallpaper already drawn by the caller
    property var users                // model with name, realName, icon, needsPassword
    property int startIndex: 0
    property bool capsLock: false
    property bool passwordless: false // lock screen only: nothing to type
    property bool waiting: false      // a moment's pause after a wrong password
    property string message
    property var actions: []          // [{ id, text, confirm }]

    signal submit(string name, string password)
    signal unlock()                   // the button shown when there is no password
    signal action(string id)
    signal stirred()                  // the user did something

    // "list": choose a user. "password": type for the chosen one. "other": type both.
    property string page: "list"
    property var chosen: ({ name: "", realName: "", icon: "", needsPassword: true })

    readonly property real s: Math.max(0.75, Math.min(width / 1440, height / 900))
    readonly property real lift: (height - 900 * s) / 2
    readonly property real middle: width / 2

    readonly property color ink: light ? "#16181d" : "#f2f3f5"
    readonly property color faint: light ? "#414958" : "#b4bac4"
    readonly property color edge: light ? "#30000000" : "#40ffffff"
    readonly property color accent: "#ffcc00"
    readonly property string font: "Inter"

    property date now: new Date()

    focus: true

    function choose(user) {
        chosen = user
        message = ""
        secret.text = ""
        page = "password"
        focusPage()
    }
    function someoneElse() {
        message = ""
        secret.text = ""
        nameField.text = ""
        page = "other"
        focusPage()
    }
    function back() {
        if (lockMode) return
        message = ""
        secret.text = ""
        page = "list"
        focusPage()
    }
    function focusPage() {
        if (page === "list") list.forceActiveFocus()
        else if (page === "other") nameField.forceActiveFocus()
        else if (passwordless || !chosen.needsPassword) go.forceActiveFocus()
        else secret.forceActiveFocus()
    }
    function send() {
        if (waiting) return
        if (passwordless) { unlock(); return }
        const name = page === "other" ? nameField.text.trim() : chosen.name
        if (name === "") { nameField.forceActiveFocus(); return }
        message = ""
        submit(name, secret.text)
    }
    function fail(text) {
        message = text
        secret.selectAll()
        shake.restart()
        focusPage()
    }
    function clear() { secret.text = "" }

    onPasswordlessChanged: focusPage()

    // The lock screen starts on its one user
    function begin(user) {
        chosen = user
        page = "password"
        focusPage()
    }
    Component.onCompleted: focusPage()

    Timer { interval: 1000; repeat: true; running: true; onTriggered: screen.now = new Date() }

    Keys.onPressed: event => {
        screen.stirred()
        if (event.key === Qt.Key_Escape) { screen.back(); event.accepted = true }
    }
    HoverHandler { onPointChanged: screen.stirred() }

    // ---- what lies behind the glass --------------------------------------------
    Item {
        id: backdrop
        anchors.fill: parent

        readonly property bool plain: screen.behind === null && still.status !== Image.Ready

        Rectangle {
            anchors.fill: parent
            visible: backdrop.plain
            gradient: Gradient {
                GradientStop { position: 0; color: screen.light ? "#f7f8fa" : "#050506" }
                GradientStop { position: 1; color: screen.light ? "#dfe2e9" : "#15181e" }
            }
        }
        Image {
            id: still
            anchors.fill: parent
            source: screen.behind === null ? screen.picture : ""
            fillMode: Image.PreserveAspectCrop
        }
        ShaderEffectSource {
            anchors.fill: parent
            visible: screen.behind !== null
            sourceItem: screen.behind
        }
        // The wallpaper is bright: veil it so that the lettering reads
        Rectangle {
            anchors.fill: parent
            visible: !backdrop.plain
            color: screen.light ? "#b8f4f5f8" : "#b30a0b0e"
        }
    }

    // A pane of the deck's glass, tinted where the glass cannot be drawn
    component Pane: Item {
        id: pane
        property real corner: 0
        property bool lit: false
        property color line: screen.edge
        property point at: Qt.point(x, y)   // where it lies on the screen

        Home.LiquidGlass {
            id: glass
            anchors.fill: parent
            source: backdrop.plain ? null : backdrop
            area: Qt.rect(pane.at.x, pane.at.y, pane.width, pane.height)
            corner: pane.corner
            light: screen.light
            frost: 14
            thicken: 0.08
        }
        Rectangle {
            anchors.fill: parent
            radius: pane.corner > 0 ? pane.corner : height / 2
            color: glass.active ? "transparent" : screen.light ? "#d9ffffff" : "#cc171a20"
            border.width: 1
            border.color: pane.line
        }
        Rectangle {
            anchors.fill: parent
            radius: pane.corner > 0 ? pane.corner : height / 2
            visible: pane.lit
            color: screen.light ? "#14000000" : "#1affffff"
        }
    }

    component Label: Text {
        color: screen.ink
        font.family: screen.font
        font.pixelSize: Math.round(15 * screen.s)
        textFormat: Text.PlainText
    }

    // A user's picture in a circle, or their initial
    component Face: Item {
        id: face
        property var user
        readonly property string source: {
            const icon = user && user.icon ? String(user.icon) : ""
            // SDDM hands out its own blank head to users without a picture
            if (icon === "" || icon.indexOf("/sddm/faces/") >= 0) return ""
            return icon.indexOf(":") > 0 ? icon : "file://" + icon
        }
        readonly property bool drawn: photo.status === Image.Ready

        Rectangle {
            anchors.fill: parent
            radius: width / 2
            visible: !face.drawn
            color: screen.light ? "#e4e6ec" : "#2b2f38"
            Label {
                anchors.centerIn: parent
                text: face.user ? String(face.user.realName || face.user.name).charAt(0).toUpperCase() : ""
                font.pixelSize: Math.round(face.height * 0.42)
                font.weight: Font.DemiBold
            }
        }
        Image { id: photo; source: face.source; visible: false }
        // Drawn at twice the size and shrunk, so that the edge of the circle is smooth
        Canvas {
            anchors.centerIn: parent
            width: face.width * 2
            height: face.height * 2
            scale: 0.5
            smooth: true
            // A canvas draws a picture only after it has loaded it itself
            property string picture: face.source
            function fetch() {
                if (picture !== "" && !isImageLoaded(picture)) loadImage(picture)
                requestPaint()
            }
            onPaint: {
                const c = getContext("2d")
                c.reset()
                if (picture === "" || !isImageLoaded(picture)) return
                c.beginPath()
                c.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI)
                c.clip()
                c.drawImage(picture, 0, 0, width, height)
            }
            Component.onCompleted: fetch()
            onPictureChanged: fetch()
            onImageLoaded: requestPaint()
            onVisibleChanged: requestPaint()   // asked while hidden, it would not paint
            onAvailableChanged: requestPaint()
            onWidthChanged: requestPaint()
        }
        Rectangle {
            anchors.fill: parent
            radius: width / 2
            color: "transparent"
            border.width: 1
            border.color: screen.edge
        }
    }

    // ---- the fixed parts -------------------------------------------------------
    Image {
        source: screen.light ? "umfa-mark-on-light.svg" : "umfa-mark-on-dark.svg"
        width: 147 * screen.s
        height: 161 * screen.s
        sourceSize: Qt.size(width, height)
        x: screen.middle - width / 2
        y: screen.lift + 84 * screen.s
    }
    Label {
        x: screen.middle - width / 2
        y: screen.lift + 343 * screen.s - height / 2
        text: Qt.formatTime(screen.now, "HH:mm")
        font.pixelSize: Math.round(118 * screen.s)
        font.weight: Font.DemiBold
    }
    Label {
        x: screen.middle - width / 2
        y: screen.lift + 434 * screen.s - height / 2
        text: Qt.formatDate(screen.now, "dddd, d MMMM")
        color: screen.faint
        font.pixelSize: Math.round(22 * screen.s)
    }
    Image {
        source: screen.light ? "umfa-wordmark-light.svg" : "umfa-wordmark-dark.svg"
        width: 120 * screen.s
        height: 47 * screen.s
        sourceSize: Qt.size(width, height)
        x: screen.middle - width / 2
        y: screen.lift + 773 * screen.s
    }

    // ---- choosing a user -------------------------------------------------------
    ListView {
        id: list
        readonly property real row: Math.round(52 * screen.s)
        readonly property real gap: Math.round(8 * screen.s)
        readonly property real side: 40   // room for the glass's shadow
        visible: screen.page === "list"
        width: Math.round(320 * screen.s) + 2 * side
        height: Math.min(count, 4) * (row + gap) - gap
        x: Math.round(screen.middle - width / 2)
        y: Math.round(screen.lift + 476 * screen.s)
        spacing: gap
        clip: count > 4   // only when there is something to scroll
        boundsBehavior: Flickable.StopAtBounds
        model: screen.lockMode ? null : screen.users
        currentIndex: Math.max(0, Math.min(screen.startIndex, count - 1))
        highlightFollowsCurrentItem: false
        keyNavigationEnabled: true
        onCountChanged: currentIndex = Math.max(0, Math.min(screen.startIndex, count - 1))
        onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)

        Keys.onReturnPressed: if (currentItem) screen.choose(currentItem.user)
        Keys.onEnterPressed: if (currentItem) screen.choose(currentItem.user)
        Keys.onTabPressed: other.forceActiveFocus()

        delegate: Item {
            id: entry
            required property var model
            required property int index
            readonly property var user: ({
                name: model.name,
                realName: model.realName || model.name,
                icon: String(model.icon || ""),
                needsPassword: model.needsPassword === undefined || model.needsPassword
            })
            width: list.width
            height: list.row

            Pane {
                x: list.side
                width: parent.width - 2 * list.side
                height: parent.height
                at: Qt.point(list.x + x, list.y + entry.y - list.contentY)
            }
            Face {
                user: entry.user
                width: Math.round(38 * screen.s)
                height: width
                x: list.side + Math.round(7 * screen.s)
                anchors.verticalCenter: parent.verticalCenter
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                x: list.side + Math.round(58 * screen.s)
                width: parent.width - x - list.side - Math.round(24 * screen.s)
                elide: Text.ElideRight
                text: entry.user.realName
                font.weight: Font.Medium
            }
            MouseArea {
                anchors.fill: parent
                anchors.leftMargin: list.side
                anchors.rightMargin: list.side
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                // Only a pointer that moves takes the choice from the keyboard
                onPositionChanged: list.currentIndex = entry.index
                onClicked: screen.choose(entry.user)
            }
        }
    }
    // The drop that glides to the chosen user
    Item {
        visible: list.visible && list.currentItem !== null
        x: list.x
        y: list.y
        width: list.width
        height: list.height
        clip: true
        Rectangle {
            x: list.side
            width: parent.width - 2 * list.side
            height: list.row
            radius: height / 2
            y: list.currentItem ? list.currentItem.y - list.contentY : 0
            color: screen.light ? "#14000000" : "#1fffffff"
            border.width: 1
            border.color: screen.light ? "#40000000" : "#66ffffff"
            Behavior on y { NumberAnimation { duration: 190; easing.type: Easing.OutCubic } }
        }
    }
    Label {
        id: other
        visible: screen.page === "list"
        x: screen.middle - width / 2
        y: screen.lift + 732 * screen.s - height / 2
        text: "Not listed?"
        color: activeFocus || otherArea.containsMouse ? screen.ink : screen.faint
        font.pixelSize: Math.round(14 * screen.s)
        font.underline: activeFocus
        activeFocusOnTab: true
        Keys.onReturnPressed: screen.someoneElse()
        Keys.onEnterPressed: screen.someoneElse()
        Keys.onSpacePressed: screen.someoneElse()
        Keys.onTabPressed: list.forceActiveFocus()
        MouseArea {
            id: otherArea
            anchors.fill: parent
            anchors.margins: -8
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: screen.someoneElse()
        }
    }

    // ---- typing the password ---------------------------------------------------
    Item {
        id: form
        anchors.fill: parent
        visible: screen.page !== "list"
        property real nudge: 0
        SequentialAnimation {
            id: shake
            NumberAnimation { target: form; property: "nudge"; to: -10; duration: 50 }
            NumberAnimation { target: form; property: "nudge"; to: 10; duration: 80 }
            NumberAnimation { target: form; property: "nudge"; to: -6; duration: 70 }
            NumberAnimation { target: form; property: "nudge"; to: 0; duration: 60 }
        }

        readonly property real fieldWidth: Math.round(340 * screen.s)
        readonly property real fieldHeight: Math.round(52 * screen.s)
        readonly property real fieldX: Math.round(screen.middle - fieldWidth / 2)
        readonly property real fieldY: Math.round(screen.lift + (screen.page === "other" ? 584 : 632) * screen.s)

        Face {
            visible: screen.page === "password"
            user: screen.chosen
            width: Math.round(72 * screen.s)
            height: width
            x: screen.middle - width / 2
            y: screen.lift + 508 * screen.s
        }
        Label {
            visible: screen.page === "password"
            x: screen.middle - width / 2
            y: screen.lift + 603 * screen.s - height / 2
            text: screen.chosen.realName || screen.chosen.name
            font.pixelSize: Math.round(16 * screen.s)
            font.weight: Font.DemiBold
        }

        Pane {
            id: nameBox
            visible: screen.page === "other"
            x: form.fieldX
            y: Math.round(screen.lift + 520 * screen.s)
            width: form.fieldWidth
            height: form.fieldHeight
            line: nameField.activeFocus ? screen.ink : screen.edge

            TextInput {
                id: nameField
                anchors.fill: parent
                anchors.leftMargin: Math.round(22 * screen.s)
                anchors.rightMargin: anchors.leftMargin
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                color: screen.ink
                font.family: screen.font
                font.pixelSize: Math.round(15 * screen.s)
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
                activeFocusOnTab: true
                KeyNavigation.tab: secret
                onAccepted: secret.forceActiveFocus()
                onTextEdited: screen.stirred()
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: parent.text === ""
                    text: "User name"
                    color: screen.faint
                }
            }
        }

        Pane {
            id: secretBox
            x: form.fieldX + form.nudge
            y: form.fieldY
            width: form.fieldWidth
            height: form.fieldHeight
            line: secret.activeFocus ? screen.ink : screen.edge
            visible: !screen.passwordless && screen.chosen.needsPassword || screen.page === "other"

            TextInput {
                id: secret
                anchors.fill: parent
                anchors.leftMargin: Math.round(22 * screen.s)
                anchors.rightMargin: parent.height
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                color: screen.ink
                selectionColor: screen.edge
                selectedTextColor: screen.ink
                font.family: screen.font
                font.pixelSize: Math.round(15 * screen.s)
                echoMode: TextInput.Password
                passwordCharacter: "\u2022"
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                activeFocusOnTab: true
                onAccepted: screen.send()
                onTextEdited: screen.stirred()
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: parent.text === ""
                    text: "Password"
                    color: screen.faint
                }
            }
        }

        // The one yellow button
        Rectangle {
            id: go
            readonly property bool alone: !secretBox.visible
            x: alone ? screen.middle - width / 2 : secretBox.x + secretBox.width - width - (secretBox.height - height) / 2
            y: alone ? form.fieldY : secretBox.y + (secretBox.height - height) / 2
            width: alone ? Math.round(160 * screen.s) : Math.round(38 * screen.s)
            height: alone ? form.fieldHeight : width
            radius: height / 2
            color: screen.accent
            opacity: screen.waiting ? 0.45 : goArea.pressed ? 0.8 : 1
            border.width: activeFocus ? 2 : 0
            border.color: screen.ink
            activeFocusOnTab: true
            Keys.onReturnPressed: screen.send()
            Keys.onEnterPressed: screen.send()
            Keys.onSpacePressed: screen.send()
            Accessible.role: Accessible.Button
            Accessible.name: screen.lockMode ? "Unlock" : "Log in"

            Label {
                anchors.centerIn: parent
                text: go.alone ? (screen.lockMode ? "Unlock" : "Log in") : "\u2192"
                color: "#14151a"
                font.pixelSize: Math.round((go.alone ? 15 : 19) * screen.s)
                font.weight: Font.DemiBold
            }
            MouseArea {
                id: goArea
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: screen.send()
            }
        }

        // Back to the list
        Pane {
            id: backBox
            visible: !screen.lockMode
            width: Math.round(40 * screen.s)
            height: width
            x: form.fieldX - width - Math.round(12 * screen.s)
            y: form.fieldY + (form.fieldHeight - height) / 2
            lit: backArea.containsMouse || activeFocus
            activeFocusOnTab: true
            Keys.onReturnPressed: screen.back()
            Keys.onEnterPressed: screen.back()
            Keys.onSpacePressed: screen.back()
            Accessible.role: Accessible.Button
            Accessible.name: "Choose another user"
            Label {
                anchors.centerIn: parent
                text: "\u2190"
                font.pixelSize: Math.round(17 * screen.s)
            }
            MouseArea {
                id: backArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: screen.back()
            }
        }

        Label {
            x: screen.middle - width / 2
            y: form.fieldY + form.fieldHeight + 24 * screen.s - height / 2
            horizontalAlignment: Text.AlignHCenter
            width: Math.round(520 * screen.s)
            wrapMode: Text.WordWrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: screen.message !== "" || screen.capsLock ? screen.ink : screen.faint
            font.pixelSize: Math.round(13 * screen.s)
            text: {
                const parts = []
                if (screen.capsLock) parts.push("Caps Lock is on")
                if (screen.message !== "") parts.push(screen.message)
                if (parts.length > 0) return parts.join(" \u00b7 ")
                return screen.lockMode ? "Press Enter to unlock" : "Press Enter to log in"
            }
        }
    }

    // ---- the line of actions at the bottom -------------------------------------
    Row {
        id: footer
        x: Math.round(screen.middle - width / 2)
        y: screen.lift + 854 * screen.s - height / 2
        spacing: Math.round(12 * screen.s)

        Repeater {
            model: screen.actions
            delegate: Row {
                id: item
                required property var modelData
                required property int index
                spacing: footer.spacing
                // Shutting down ends other people's sessions too, so ask twice
                property bool armed: false
                function press() {
                    if (modelData.confirm && !armed) { armed = true; disarm.restart(); return }
                    armed = false
                    screen.action(modelData.id)
                }
                Timer { id: disarm; interval: 4000; onTriggered: item.armed = false }

                Label {
                    visible: item.index > 0
                    text: "\u00b7"
                    color: screen.faint
                    font.pixelSize: Math.round(13 * screen.s)
                }
                Label {
                    text: item.armed ? item.modelData.confirm : item.modelData.text
                    color: item.armed || activeFocus || area.containsMouse ? screen.ink : screen.faint
                    font.pixelSize: Math.round(13 * screen.s)
                    font.underline: activeFocus
                    activeFocusOnTab: true
                    Keys.onReturnPressed: item.press()
                    Keys.onEnterPressed: item.press()
                    Keys.onSpacePressed: item.press()
                    Accessible.role: Accessible.Button
                    MouseArea {
                        id: area
                        anchors.fill: parent
                        anchors.margins: -8
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: item.press()
                    }
                }
            }
        }
    }
}
