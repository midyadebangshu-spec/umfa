import QtQuick
import QtQuick.Controls.impl

// One app
Page {
    id: detail
    property alias sheet: sheet
    property alias icon: bigIcon
    property alias shots: shots
    property bool unfolded: false
    readonly property bool working: backend.jobId !== "" && backend.jobId === window.app.id
    readonly property bool queued: window.waiting.indexOf(window.app.id) >= 0
    readonly property bool here: window.source.installed === true
    // The size at the chosen source, once it has been worked out
    readonly property var weighed: JSON.parse(backend.sizes || "{}")
    readonly property var size: weighed.id === window.app.id && weighed.of ? weighed.of[window.source.name] : null
    readonly property string sizeShown: size ? (here ? size.disk : size.download) : backend.sizing ? "…" : ""
    readonly property string sizeNote: {
        if (!size) return ""
        if (here) return size.disk && window.source.name === "Debian" ? "Not counting the system libraries it shares with other apps." : ""
        if (!size.disk) return ""
        return (size.shared ? "The download includes " + size.shared + " of shared parts, fetched once for all apps that use them. " : "") + "Takes " + size.disk + " on disk."
    }

    function reset() { unfolded = false; sheet.contentY = 0; shots.positionViewAtBeginning() }

    Flickable {
        id: sheet
        anchors.fill: parent
        contentHeight: about.height + 56
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: about
            x: window.margin
            y: 24
            width: window.inner
            spacing: 24
            Txt {
                text: "‹ Back"
                color: window.muted
                font.weight: Font.DemiBold
                activeFocusOnTab: true
                font.underline: activeFocus
                Accessible.role: Accessible.Button
                Keys.onReturnPressed: window.back()
                MouseArea { anchors.fill: parent; anchors.margins: -8; cursorShape: Qt.PointingHandCursor; onClicked: window.back() }
            }
            Row {
                spacing: 24
                AppIcon { id: bigIcon; width: 112; height: 112; source: window.app.icon || ""; name: window.app.name || "" }
                Column {
                    width: about.width - 136
                    spacing: 6
                    Txt { width: parent.width; text: window.app.name || ""; font.pixelSize: 32; font.weight: Font.DemiBold }
                    Txt { width: parent.width; text: window.app.summary || ""; color: window.muted }
                    Row {
                        spacing: 6
                        visible: !!window.app.developer
                        Txt { text: window.app.developer || ""; font.pixelSize: 12; color: window.muted; width: Math.min(implicitWidth, about.width - 236) }
                        IconImage { visible: window.app.verified === true; width: 16; height: 16; sourceSize: Qt.size(16, 16); source: "icons/verified.svg"; color: window.muted }
                        Txt { visible: window.app.verified === true; text: "Verified"; color: window.muted; font.pixelSize: 12 }
                    }
                    // Both have it: say which to take it from
                    Row {
                        visible: window.sources.length > 1 && !detail.working
                        spacing: 10
                        topPadding: 4
                        Txt { anchors.verticalCenter: parent.verticalCenter; text: "From"; color: window.muted; font.pixelSize: 12 }
                        Segmented {
                            options: window.sources.map(s => s.name)
                            current: window.source.name
                            onChosen: name => window.chosen = name
                        }
                    }
                    Row {
                        spacing: 12
                        topPadding: 8
                        Pill {
                            filled: true
                            implicitHeight: 38
                            implicitWidth: progress >= 0 ? 38 : 128
                            progress: detail.working ? backend.jobPercent : -1
                            enabled: !detail.queued
                            text: detail.queued ? "Waiting" : detail.here ? "Open" : "Install"
                            onClicked: {
                                if (detail.working) return
                                if (detail.here) backend.launch(window.app.id, window.source.name)
                                else backend.install(window.app.id, window.source.name)
                            }
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: detail.working
                            text: (backend.jobKind === "remove" ? "Removing… " : "Installing… ") + backend.jobPercent + "%"
                            font.weight: Font.DemiBold
                        }
                        Pill { implicitHeight: 38; visible: detail.queued || detail.working; text: "Cancel"; onClicked: backend.cancel(window.app.id) }
                        Pill { quiet: true; implicitHeight: 38; visible: !!window.app.homepage && !detail.working; text: "Website"; onClicked: backend.openWebsite(window.app.id) }
                        // Asks once more, in place, before removing
                        Pill {
                            id: removal
                            property string sureOf: ""
                            readonly property bool sure: sureOf !== "" && sureOf === window.app.id
                            quiet: !sure
                            implicitHeight: 38
                            visible: detail.here && !detail.queued && !detail.working
                            text: sure ? "Confirm remove" : "Remove"
                            onClicked: {
                                if (!sure) { sureOf = window.app.id; forget.restart(); return }
                                sureOf = ""
                                backend.remove(window.app.id, window.source.name)
                            }
                            Timer { id: forget; interval: 4000; onTriggered: removal.sureOf = "" }
                        }
                    }
                    Txt {
                        width: parent.width
                        visible: detail.sizeNote !== ""
                        text: detail.sizeNote
                        wrapMode: Text.WordWrap
                        elide: Text.ElideNone
                        font.pixelSize: 12
                        color: window.muted
                        topPadding: 4
                    }
                    // Said once and quietly, for anything that is not from Flathub
                    Txt {
                        width: parent.width
                        visible: !!window.source.note && !window.source.installed
                        text: "ⓘ " + (window.source.note || "")
                        wrapMode: Text.WordWrap
                        elide: Text.ElideNone
                        font.pixelSize: 12
                        color: window.muted
                        topPadding: 4
                    }
                }
            }

            // The facts, side by side
            Item {
                id: facts
                readonly property var list: [[detail.here ? "On disk" : "Download", detail.sizeShown],
                    ["Source", window.sources.length > 1 ? "" : window.source.name], ["Version", window.source.version], ["Licence", window.app.license],
                    ["Runs in", window.source.name === "Flathub" ? "Its own sandbox" : window.source.name === "Snap Store" && !window.app.classic ? "Snap sandbox" : ""]].filter(f => f[1])
                width: parent.width
                height: 62
                Rectangle { width: parent.width; height: 1; color: window.line }
                Rectangle { width: parent.width; height: 1; color: window.line; anchors.bottom: parent.bottom }
                Row {
                    anchors.fill: parent
                    Repeater {
                        model: facts.list
                        Item {
                            required property var modelData
                            required property int index
                            width: facts.width / facts.list.length
                            height: 62
                            Rectangle { width: 1; height: parent.height; color: window.line; visible: parent.index > 0 }
                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 16
                                spacing: 2
                                Txt { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: parent.parent.modelData[0]; color: window.muted; font.pixelSize: 12 }
                                Txt { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: parent.parent.modelData[1]; font.weight: Font.DemiBold }
                            }
                        }
                    }
                }
            }

            Item {
                width: parent.width
                height: visible ? 250 : 0
                visible: shots.count > 0
            ListView {
                id: shots
                anchors.fill: parent
                // How far there is left to go, each way
                readonly property bool before: contentX > originX + 2
                readonly property bool after: contentX < originX + contentWidth - width - 2
                function slide(way) {
                    const end = originX + Math.max(0, contentWidth - width)
                    glide.to = Math.max(originX, Math.min(end, contentX + way * width * 0.75))
                    glide.restart()
                }
                NumberAnimation { id: glide; target: shots; property: "contentX"; duration: 320 * window.motion; easing.type: Easing.OutCubic }
                orientation: ListView.Horizontal
                spacing: 14
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: window.app.screenshots || []
                delegate: Item {
                    id: shot
                    required property string modelData
                    required property int index
                    width: picture.status === Image.Ready ? Math.round(height * picture.implicitWidth / picture.implicitHeight) : 360
                    height: shots.height
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: "Screenshot " + (index + 1)
                    Keys.onReturnPressed: window.enlarge(index)
                    Rectangle { anchors.fill: parent; color: window.soft }
                    Txt { anchors.centerIn: parent; color: window.muted; font.pixelSize: 12; text: picture.status === Image.Error ? "Screenshot not available" : "Screenshot"; visible: picture.status !== Image.Ready }
                    // Fetched only while this page is open
                    Image {
                        id: picture
                        anchors.fill: parent
                        source: detail.current ? shot.modelData : ""
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                        mipmap: true
                    }
                    Corners { radius: 12 }
                    Rectangle { anchors.fill: parent; radius: 12; color: "transparent"; border.width: shot.activeFocus ? 2 : 0; border.color: window.ink }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.enlarge(shot.index) }
                }
            }
                RoundButton { x: 10; anchors.verticalCenter: parent.verticalCenter; icon: "prev"; label: "Earlier screenshots"; visible: shots.before; onClicked: shots.slide(-1) }
                RoundButton { anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } icon: "next"; label: "More screenshots"; visible: shots.after; onClicked: shots.slide(1) }
            }

            // Long descriptions are folded
            Column {
                width: Math.min(640, parent.width)
                spacing: 10
                visible: !!window.app.description
                Item {
                    readonly property bool long_: words.height > 110
                    width: parent.width
                    height: !long_ || detail.unfolded ? words.height : 88
                    clip: true
                    Behavior on height { NumberAnimation { duration: 320 * window.motion; easing.type: Easing.InOutCubic } }
                    Txt { id: words; width: parent.width; text: window.app.description || ""; wrapMode: Text.WordWrap; elide: Text.ElideNone; lineHeight: 1.4 }
                    Rectangle {
                        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                        height: 36
                        visible: parent.long_ && !detail.unfolded
                        gradient: Gradient {
                            GradientStop { position: 0; color: Qt.rgba(window.paper.r, window.paper.g, window.paper.b, 0) }
                            GradientStop { position: 1; color: window.paper }
                        }
                    }
                }
                Txt {
                    visible: words.height > 110
                    text: detail.unfolded ? "Show less" : "Read more"
                    font.weight: Font.DemiBold
                    font.underline: true
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Keys.onReturnPressed: detail.unfolded = !detail.unfolded
                    MouseArea { anchors.fill: parent; anchors.margins: -6; cursorShape: Qt.PointingHandCursor; onClicked: detail.unfolded = !detail.unfolded }
                }
            }

            Column {
                width: parent.width
                spacing: 8
                visible: (window.app.similar || []).length > 0
                Txt { text: "Similar apps"; font.pixelSize: 18; font.weight: Font.DemiBold }
                Grid {
                    columns: 2
                    columnSpacing: 12
                    rowSpacing: 4
                    Repeater {
                        model: window.app.similar || []
                        AppRow {
                            required property var modelData
                            width: (about.width - 12) / 2
                            appId: modelData.id
                            name: modelData.name
                            summary: modelData.summary
                            icon: modelData.icon
                        }
                    }
                }
            }
        }
    }
}
