import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Window
import org.umfa.firstrun

// Card with the logo on the left and one step at a time on the right.
// 8 px grid; type is 28 / 16 / 14 px in two weights.
Window {
    id: window
    visible: true
    width: 896
    height: 576
    minimumWidth: width
    minimumHeight: height
    maximumWidth: width
    maximumHeight: height
    title: "Welcome to Umfa"
    flags: Qt.Window | Qt.FramelessWindowHint
    color: "transparent"
    // 3: the same typeface as the desktop

    readonly property color accent: "#FFCC00"
    readonly property color accentInk: "#14151A"
    property color accentText: backend.dark ? "#FFCC00" : "#7A5600"
    property color ink: backend.dark ? "#F1F3F6" : "#14151A"
    property color muted: backend.dark ? "#9BA3AF" : "#5F6673"
    property color surface: backend.dark ? "#15181E" : "#F4F5F7"
    property color edge: backend.dark ? "#2A2F3A" : "#D8DBE1"
    property color paper: backend.dark ? "#0E1014" : "#FFFFFF"
    Behavior on accentText { ColorAnimation { duration: window.fade } }
    Behavior on ink { ColorAnimation { duration: window.fade } }
    Behavior on muted { ColorAnimation { duration: window.fade } }
    Behavior on surface { ColorAnimation { duration: window.fade } }
    Behavior on edge { ColorAnimation { duration: window.fade } }
    Behavior on paper { ColorAnimation { duration: window.fade } }

    property int step: 0
    // Full: everything. Balanced: no one-by-one arrivals or breathing glow. Lite: quick fades only.
    readonly property bool rich: backend.level !== "Lite"
    readonly property bool full: backend.level === "Full"
    readonly property int motion: rich ? 220 : 0
    readonly property int fade: rich ? 220 : 90

    // Milliseconds since the current step appeared, and since the window opened
    property real clock: 0
    property real intro: 0
    NumberAnimation { id: arrival; target: window; property: "clock"; from: 0; to: 480; duration: 480 }
    onStepChanged: arrival.restart()

    function ease(p) { return 1 - Math.pow(1 - Math.max(0, Math.min(1, p)), 3) }
    // How far the thing at this place in the reading order has arrived, 0 to 1
    function arrive(order) { return ease((clock - (full ? order * 40 : 0)) / fade) }

    ParallelAnimation {
        id: opening
        NumberAnimation { target: window.contentItem; property: "opacity"; from: 0; to: 1; duration: window.fade * 1.5 }
        NumberAnimation { target: window.contentItem; property: "scale"; from: window.rich ? 0.96 : 1; to: 1; duration: window.fade * 1.5; easing.type: Easing.OutCubic }
        NumberAnimation { target: window; property: "intro"; from: window.rich ? 0 : 1000; to: 1000; duration: window.rich ? 1000 : 0 }
    }
    readonly property var titles: ["Welcome to Umfa", "Choose your look", "How you type and scroll", "Pick your search engine", "Your data stays yours", "You’re all set"]
    readonly property var intros: [
        "A calm, private Linux desktop for everyday work. Let’s set up a few things.",
        "You can change both later.",
        "Your keyboard stays. Add your own language beside it if you like.",
        "For the search bar on your home screen. Firefox keeps its own setting.",
        "Umfa doesn’t collect usage data, so there is nothing to switch off.",
        "Umfa is ready. Here are a few good places to start."
    ]

    Backend { id: backend }
    Component.onCompleted: {
        backend.start()
        opening.start()
        arrival.start()
    }
    Timer { interval: 500; running: true; repeat: true; onTriggered: backend.poll() }

    component Arrive: Translate {
        property int order: 0
        x: window.rich ? (1 - window.arrive(order)) * 24 : 0
    }

    component Body: Text {
        color: window.ink
        font.family: "Inter"
        font.pixelSize: 16
        wrapMode: Text.WordWrap
    }
    component Caption: Text {
        color: window.muted
        font.family: "Inter"
        font.pixelSize: 14
        wrapMode: Text.WordWrap
    }
    component FocusRing: Rectangle {
        anchors.fill: parent
        anchors.margins: -4
        radius: 12
        color: "transparent"
        border.width: 2
        border.color: window.accentText
    }

    component Action: Button {
        id: action
        property bool primary: false
        height: 40
        leftPadding: 24
        rightPadding: 24
        font.family: "Inter"
        font.pixelSize: 14
        font.weight: Font.DemiBold
        Keys.onReturnPressed: clicked()
        Keys.onEnterPressed: clicked()
        scale: down && window.rich ? 0.96 : 1
        Behavior on scale { NumberAnimation { duration: window.motion / 2 } }
        transform: Translate {
            y: action.hovered && !action.down && window.rich ? -2 : 0
            Behavior on y { NumberAnimation { duration: window.motion / 2 } }
        }
        contentItem: Text {
            text: action.text
            font: action.font
            color: action.primary ? window.accentInk : window.ink
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: height / 2
            color: action.primary ? window.accent : action.hovered ? window.surface : "transparent"
            border.width: action.primary ? 0 : 1
            border.color: window.edge
            opacity: !action.enabled ? 0.5 : action.down ? 0.8 : 1
            FocusRing { visible: action.visualFocus; radius: height / 2 }
        }
    }

    // A title, a line of explanation and whatever control belongs to it
    component Line: Rectangle {
        id: line
        property string title
        property string detail
        default property alias control: slot.data
        property int order: 2
        opacity: window.arrive(order)
        transform: Arrive { order: line.order }
        width: parent.width
        height: 72
        radius: 12
        color: window.surface
        Column {
            x: 16
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - slot.width - 48
            spacing: 4
            Body { text: line.title; width: parent.width; font.weight: Font.DemiBold }
            Caption { text: line.detail; width: parent.width; elide: Text.ElideRight; wrapMode: Text.NoWrap }
        }
        Item {
            id: slot
            anchors.right: parent.right
            anchors.rightMargin: 16
            anchors.verticalCenter: parent.verticalCenter
            width: childrenRect.width
            height: childrenRect.height
        }
    }

    // 2: a look you can see before choosing it
    component Look: AbstractButton {
        id: look
        property bool selected: false
        property bool night: false
        property string detail
        width: 232
        height: 160
        enabled: !backend.busy
        Accessible.name: text
        Keys.onReturnPressed: clicked()
        scale: down && window.rich ? 0.98 : 1
        Behavior on scale { NumberAnimation { duration: window.motion / 2 } }
        background: Rectangle {
            radius: 12
            color: window.surface
            border.width: look.selected ? 2 : 1
            border.color: look.selected ? window.accentText : window.edge
            FocusRing { visible: look.visualFocus; radius: 16 }
        }
        contentItem: Item {
            Rectangle {
                id: desk
                x: 8; y: 8
                width: parent.width - 16
                height: 96
                radius: 8
                color: look.night ? "#05060A" : "#D9DEE8"
                Rectangle {
                    x: 40; y: 12; width: 136; height: 58; radius: 6
                    color: look.night ? "#15181E" : "#FFFFFF"
                    Rectangle { width: 36; height: parent.height; radius: 6; color: look.night ? "#1E222A" : "#ECEEF2" }
                    Rectangle { x: 48; y: 12; width: 64; height: 6; radius: 3; color: look.night ? "#F1F3F6" : "#14151A" }
                    Rectangle { x: 48; y: 26; width: 76; height: 4; radius: 2; color: "#9BA3AF" }
                    Rectangle { x: 48; y: 40; width: 32; height: 10; radius: 5; color: window.accent }
                }
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 76; width: 112; height: 12; radius: 6
                    color: look.night ? "#1E222A" : "#FFFFFF"
                    Row {
                        anchors.centerIn: parent
                        spacing: 6
                        Repeater { model: 5; Rectangle { required property int index; width: 6; height: 6; radius: 3; color: index ? "#9BA3AF" : window.accent } }
                    }
                }
            }
            Rectangle {
                anchors.right: parent.right
                anchors.rightMargin: 16
                y: 120
                width: 24
                height: 24
                radius: 12
                color: window.accent
                scale: look.selected ? 1 : 0
                visible: scale > 0
                Behavior on scale { NumberAnimation { duration: window.motion * 1.5; easing.type: Easing.OutBack } }
                Text { anchors.centerIn: parent; text: "\u2713"; color: window.accentInk; font.pixelSize: 14; font.weight: Font.DemiBold }
            }
            Column {
                x: 16
                y: 112
                spacing: 2
                Body { text: look.text; font.pixelSize: 14; font.weight: Font.DemiBold }
                Caption { text: look.detail; font.pixelSize: 12 }
            }
        }
    }

    // 5: one choice among several, drawn as a single control
    component Segments: Rectangle {
        id: segments
        property var options: []
        property string current
        signal picked(string name)
        height: 40
        radius: height / 2
        color: window.surface
        border.width: 1
        border.color: window.edge
        readonly property real cell: (width - 8) / options.length
        Rectangle {
            x: 4 + segments.cell * Math.max(0, segments.options.indexOf(segments.current))
            y: 4
            width: segments.cell
            height: 32
            radius: height / 2
            color: window.accent
            Behavior on x { NumberAnimation { duration: window.motion; easing.type: Easing.OutCubic } }
        }
        Row {
            x: 4
            y: 4
            Repeater {
                model: segments.options
                AbstractButton {
                    id: segment
                    required property string modelData
                    width: segments.cell
                    height: 32
                    enabled: !backend.busy
                    Accessible.name: modelData
                    onClicked: segments.picked(modelData)
                    Keys.onReturnPressed: clicked()
                    background: FocusRing { visible: segment.visualFocus; anchors.margins: 0; radius: height / 2 }
                    contentItem: Body {
                        text: segment.modelData
                        color: segments.current === segment.modelData ? window.accentInk : window.ink
                        font.pixelSize: 14
                        font.weight: segments.current === segment.modelData ? Font.DemiBold : Font.Normal
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }
        }
    }

    component Toggle: Switch {
        id: toggle
        padding: 0
        enabled: !backend.busy
        indicator: Rectangle {
            implicitWidth: 40
            implicitHeight: 24
            radius: 12
            color: toggle.checked ? window.accent : window.edge
            FocusRing { visible: toggle.visualFocus; radius: 16 }
            Rectangle {
                width: 16
                height: 16
                radius: 8
                y: 4
                x: toggle.checked ? 20 : 4
                Behavior on x { NumberAnimation { duration: window.motion; easing.type: Easing.OutCubic } }
                color: toggle.checked ? window.accentInk : "#FFFFFF"
            }
        }
    }

    // 8: the card; drag it anywhere that is not a control
    Rectangle {
        anchors.fill: parent
        radius: 16
        color: window.paper
        DragHandler { target: null; onActiveChanged: if (active) window.startSystemMove() }
    }

    // Left side: black in the dark look, very light grey in "Clean white"
    Item {
        id: side
        width: 320
        height: parent.height
        property color fill: backend.dark ? "#000000" : "#F4F5F7"
        Behavior on fill { ColorAnimation { duration: window.fade } }
        Rectangle { width: parent.width; height: parent.height; radius: 16; color: side.fill }
        Rectangle { x: parent.width - 16; width: 16; height: parent.height; color: side.fill }
        // 7: a soft glow, painted once
        Canvas {
            id: glow
            anchors.centerIn: parent
            SequentialAnimation on opacity {
                running: window.full
                loops: Animation.Infinite
                onRunningChanged: if (!running) glow.opacity = 1
                NumberAnimation { to: 0.45; duration: 2400; easing.type: Easing.InOutSine }
                NumberAnimation { to: 1; duration: 2400; easing.type: Easing.InOutSine }
            }
            width: 320
            height: 420
            onPaint: {
                var c = getContext("2d")
                var g = c.createRadialGradient(160, 175, 0, 160, 175, 160)
                g.addColorStop(0, "rgba(255, 204, 0, 0.16)")
                g.addColorStop(0.55, "rgba(255, 204, 0, 0.05)")
                g.addColorStop(1, "rgba(255, 204, 0, 0)")
                c.fillStyle = g
                c.fillRect(0, 0, width, height)
            }
        }
        Column {
            anchors.centerIn: parent
            spacing: 32
            Item {
                id: mark
                anchors.horizontalCenter: parent.horizontalCenter
                width: 128
                height: 140
                readonly property real gold: window.ease(window.intro / 450)
                readonly property real white: window.ease((window.intro - 300) / 450)
                Item {
                    width: parent.width
                    height: parent.height * mark.gold
                    clip: true
                    Image { source: "file:///usr/share/umfa/first-run/mark-gold.svg"; width: 128; height: 140; sourceSize: Qt.size(256, 280) }
                }
                Item {
                    y: parent.height - height
                    width: parent.width
                    height: parent.height * mark.white
                    clip: true
                    Image { y: -parent.y; source: "file:///usr/share/umfa/first-run/" + (backend.dark ? "mark-white.svg" : "mark-ink.svg"); width: 128; height: 140; sourceSize: Qt.size(256, 280) }
                }
            }
            Image {
                anchors.horizontalCenter: parent.horizontalCenter
                source: "file:///usr/share/umfa/first-run/" + (backend.dark ? "wordmark.svg" : "wordmark-ink.svg")
                opacity: window.ease((window.intro - 700) / 300)
                width: 112
                sourceSize.width: 224
                fillMode: Image.PreserveAspectFit
            }
        }
    }

    // Without a title bar we provide the way out; unfinished setup returns at the next login
    AbstractButton {
        id: close
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: 8
        width: 32
        height: 32
        z: 1
        Accessible.name: "Close"
        onClicked: Qt.quit()
        background: Rectangle {
            radius: 8
            color: close.hovered ? window.surface : "transparent"
            FocusRing { visible: close.visualFocus; anchors.margins: 0; radius: 8 }
        }
        contentItem: Text {
            text: "\u2715"
            color: window.muted
            font.pixelSize: 14
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
        }
    }

    Item {
        anchors.left: side.right
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.margins: 48

        Column {
            id: header
            width: parent.width
            spacing: 8
            Caption { text: "Step " + (window.step + 1) + " of " + window.titles.length; opacity: window.arrive(0) }
            Row {
                width: parent.width
                spacing: 16
                opacity: window.arrive(0)
                transform: Arrive { order: 0 }
                Canvas {
                    id: done
                    property real drawn: 0
                    readonly property bool last: window.step === window.titles.length - 1
                    visible: last
                    width: 32
                    height: 32
                    anchors.verticalCenter: parent.verticalCenter
                    onDrawnChanged: requestPaint()
                    onLastChanged: if (last) draw.restart()
                    SequentialAnimation {
                        id: draw
                        PropertyAction { target: done; property: "drawn"; value: window.rich ? 0 : 1 }
                        PauseAnimation { duration: window.motion }
                        NumberAnimation { target: done; property: "drawn"; to: 1; duration: window.motion * 2 }
                    }
                    onPaint: {
                        var c = getContext("2d")
                        c.reset()
                        c.lineWidth = 3
                        c.lineCap = "round"
                        c.lineJoin = "round"
                        c.strokeStyle = window.accentText
                        // circle first, then the two strokes of the tick
                        var ring = Math.min(1, drawn / 0.6)
                        c.beginPath()
                        c.arc(16, 16, 14, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * ring)
                        c.stroke()
                        var t = Math.max(0, (drawn - 0.6) / 0.4)
                        if (t > 0) {
                            var a = Math.min(1, t * 2), b = Math.max(0, t * 2 - 1)
                            c.beginPath()
                            c.moveTo(10, 16)
                            c.lineTo(10 + 4 * a, 16 + 4 * a)
                            if (b > 0) c.lineTo(14 + 8 * b, 20 - 8 * b)
                            c.stroke()
                        }
                    }
                }
                Body { text: window.titles[window.step]; font.pixelSize: 28; font.weight: Font.DemiBold }
            }
            Caption { text: window.intros[window.step]; width: parent.width; opacity: window.arrive(1); transform: Arrive { order: 1 } }
        }

        Item {
            id: stage
            anchors.top: header.bottom
            anchors.bottom: footer.top
            anchors.topMargin: 16
            anchors.bottomMargin: 32
            width: parent.width

        Column {
            width: parent.width
            anchors.verticalCenter: parent.verticalCenter
            // Step 1
            Column {
                visible: window.step === 0
                width: parent.width
                spacing: 8
                Line { title: "No telemetry"; detail: "Umfa never collects or sends usage data."; order: 2 }
                Line { title: "Apps from one place"; detail: "Install and update apps from the Software Store."; order: 3 }
                Line { title: "Set up for this computer"; detail: "Visual effects match what your hardware can do."; order: 4 }
            }

            // Step 2
            Column {
                visible: window.step === 1
                width: parent.width
                spacing: 8
                Row {
                    spacing: 16
                    opacity: window.arrive(2)
                    transform: Arrive { order: 2 }
                    Look { text: "Light"; detail: "Bright and clean"; selected: !backend.dark; onClicked: backend.chooseTheme(false) }
                    Look { text: "Dark"; detail: "Deep and calm"; night: true; selected: backend.dark; onClicked: backend.chooseTheme(true) }
                }
                Item { width: 1; height: 8 }
                Body { text: "Visual effects"; font.weight: Font.DemiBold; opacity: window.arrive(3); transform: Arrive { order: 3 } }
                Segments {
                    width: parent.width
                    options: ["Automatic", "Lite", "Balanced", "Full"]
                    current: backend.choice
                    opacity: window.arrive(4)
                    transform: Arrive { order: 4 }
                    onPicked: name => backend.chooseLevel(name)
                }
                Caption {
                    width: parent.width
                    opacity: window.arrive(5)
                    text: (backend.choice === "Automatic" ? "Chosen for this computer: " + backend.level + ". " : "")
                          + ({ "Lite": "No blur and quick animations, so it stays fast.",
                               "Balanced": "Light blur and normal animations.",
                               "Full": "All effects." })[backend.level]
                }
            }

            // Step 3
            Column {
                visible: window.step === 2
                width: parent.width
                spacing: 8
                Body { text: "Second keyboard language"; font.weight: Font.DemiBold; opacity: window.arrive(2); transform: Arrive { order: 2 } }
                Flow {
                    width: parent.width
                    spacing: 8
                    opacity: window.arrive(3)
                    transform: Arrive { order: 3 }
                    Repeater {
                        model: ["None", "Hindi", "Bengali", "Tamil", "Telugu", "Marathi", "Gujarati", "Kannada", "Malayalam", "Punjabi", "Odia", "Urdu"]
                        AbstractButton {
                            id: tongue
                            required property string modelData
                            readonly property bool selected: backend.keyboard === modelData
                            width: (parent.width - 3 * 8) / 4
                            height: 32
                            Accessible.name: modelData
                            Accessible.role: Accessible.RadioButton
                            Accessible.checked: selected
                            onClicked: backend.chooseKeyboard(modelData)
                            Keys.onReturnPressed: clicked()
                            background: Rectangle {
                                radius: height / 2
                                color: window.surface
                                border.width: tongue.selected ? 2 : 1
                                border.color: tongue.selected ? window.accentText : window.edge
                                FocusRing { visible: tongue.visualFocus; radius: height / 2 }
                            }
                            contentItem: Body {
                                text: tongue.modelData
                                font.pixelSize: 14
                                font.weight: tongue.selected ? Font.DemiBold : Font.Normal
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                    }
                }
                Caption {
                    width: parent.width
                    text: backend.keyboard === "None" ? "Only the keyboard chosen at installation." : "Switch between the two with Win+Alt+K."
                }
                Item { width: 1; height: 8; visible: backend.touchpad }
                Body { visible: backend.touchpad; text: "Touchpad scrolling"; font.weight: Font.DemiBold; opacity: window.arrive(4) }
                Segments {
                    visible: backend.touchpad
                    width: parent.width
                    options: ["Like a mouse wheel", "Like a phone"]
                    current: backend.naturalScroll ? options[1] : options[0]
                    opacity: window.arrive(5)
                    onPicked: name => backend.chooseNaturalScroll(name === options[1])
                }
                Caption {
                    visible: backend.touchpad
                    width: parent.width
                    text: backend.naturalScroll ? "Two fingers up moves the page up." : "Two fingers up takes you up the page."
                }
            }

            // Step 4
            Column {
                visible: window.step === 3
                width: parent.width
                spacing: 8
                Repeater {
                    model: ["DuckDuckGo", "Google", "Bing", "Brave Search", "Startpage"]
                    AbstractButton {
                        id: engine
                        required property string modelData
                        required property int index
                        opacity: window.arrive(2 + index)
                        transform: Arrive { order: 2 + engine.index }
                        scale: down && window.rich ? 0.98 : 1
                        Behavior on scale { NumberAnimation { duration: window.motion / 2 } }
                        readonly property bool selected: backend.engine === modelData
                        width: parent.width
                        height: 40
                        Accessible.name: modelData
                        Accessible.role: Accessible.RadioButton
                        Accessible.checked: selected
                        onClicked: backend.chooseEngine(modelData)
                        Keys.onReturnPressed: clicked()
                        background: Rectangle {
                            radius: height / 2
                            color: window.surface
                            border.width: engine.selected ? 2 : 1
                            border.color: engine.selected ? window.accentText : window.edge
                            FocusRing { visible: engine.visualFocus; radius: height / 2 }
                        }
                        contentItem: Item {
                            // White disc, so every logo reads on both looks
                            Rectangle {
                                id: badge
                                x: 8
                                anchors.verticalCenter: parent.verticalCenter
                                width: 24
                                height: 24
                                radius: 12
                                color: "#FFFFFF"
                                readonly property string file: ({ "DuckDuckGo": "duckduckgo", "Google": "google",
                                    "Brave Search": "brave", "Startpage": "startpage" })[engine.modelData] || ""
                                Image {
                                    anchors.centerIn: parent
                                    visible: badge.file !== ""
                                    source: badge.file ? "file:///usr/share/umfa/first-run/" + badge.file + ".svg" : ""
                                    width: 16
                                    height: 16
                                    sourceSize: Qt.size(32, 32)
                                }
                                // No logo file for Bing: its initial stands in
                                Text {
                                    anchors.centerIn: parent
                                    visible: badge.file === ""
                                    text: engine.modelData.charAt(0)
                                    color: "#14151A"
                                    font.family: "Inter"
                                    font.pixelSize: 14
                                    font.weight: Font.DemiBold
                                }
                            }
                            Body {
                                x: 40
                                anchors.verticalCenter: parent.verticalCenter
                                text: engine.modelData
                                font.pixelSize: 14
                                font.weight: engine.selected ? Font.DemiBold : Font.Normal
                            }
                            Rectangle {
                                anchors.right: parent.right
                                anchors.rightMargin: 16
                                anchors.verticalCenter: parent.verticalCenter
                                width: 16
                                height: 16
                                radius: 8
                                color: "transparent"
                                border.width: engine.selected ? 2 : 1
                                border.color: engine.selected ? window.accentText : window.muted
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: 8
                                    height: 8
                                    radius: 4
                                    color: window.accentText
                                    scale: engine.selected ? 1 : 0
                                    Behavior on scale { NumberAnimation { duration: window.motion; easing.type: Easing.OutBack } }
                                }
                            }
                        }
                    }
                }
            }

            // Step 5
            Column {
                visible: window.step === 4
                width: parent.width
                spacing: 16
                Line {
                    title: "Usage data and telemetry"
                    detail: "Never collected."
                    Body { text: "Off"; color: window.muted; font.pixelSize: 14 }
                }
                Line {
                    title: "Automatic security updates"
                    order: 3
                    detail: "Install important fixes in the background."
                    Toggle {
                        checked: backend.autoUpdates
                        Accessible.name: "Automatic security updates"
                        // The switch follows the system, not the click
                        onToggled: {
                            var wanted = checked
                            checked = Qt.binding(() => backend.autoUpdates)
                            backend.chooseAutoUpdates(wanted)
                        }
                    }
                }
            }

            // Step 6
            Column {
                visible: window.step === 5
                width: parent.width
                spacing: 8
                Repeater {
                    // Bringing files over comes first, where there is a drive to bring them from
                    model: (backend.windowsDrive ? [["Bring my files", "Copy your files from the Windows drive.", "bring"]] : []).concat(
                           [["Files", "Your documents, pictures and downloads.", "files"],
                            ["Software Store", "Find more apps for work and play.", "store"],
                            ["Settings", "Display, sound, network and more.", "settings"]])
                    Line {
                        required property var modelData
                        required property int index
                        order: 2 + index
                        title: modelData[0]
                        detail: modelData[1]
                        Action {
                            width: 96
                            text: "Open"
                            Accessible.name: "Open " + parent.parent.title
                            onClicked: backend.openPlace(modelData[2])
                        }
                    }
                }
            }
        }

        }

        Caption {
            anchors.bottom: footer.top
            anchors.bottomMargin: 8
            width: parent.width
            text: backend.message
        }

        Item {
            id: footer
            anchors.bottom: parent.bottom
            width: parent.width
            height: 40
            Row {
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8
                Repeater {
                    model: window.titles.length
                    Rectangle {
                        required property int index
                        width: index === window.step ? 24 : 8
                        height: 8
                        radius: 4
                        color: index === window.step ? window.accentText : window.edge
                        Behavior on width { NumberAnimation { duration: window.motion; easing.type: Easing.OutCubic } }
                    }
                }
            }
            Row {
                anchors.right: parent.right
                spacing: 16
                Action {
                    text: "Back"
                    opacity: window.step > 0 ? 1 : 0
                    visible: opacity > 0
                    enabled: window.step > 0
                    Behavior on opacity { NumberAnimation { duration: window.fade } }
                    onClicked: window.step--
                }
                Action {
                    primary: true
                    focus: true
                    text: window.step === 0 ? "Get started" : window.step === window.titles.length - 1 ? "Start using Umfa" : "Continue"
                    onClicked: {
                        if (window.step < window.titles.length - 1) {
                            window.step++
                        } else {
                            backend.finish()
                            Qt.quit()
                        }
                    }
                }
            }
        }
    }
}
