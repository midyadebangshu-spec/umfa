import QtQuick

Page {
    Column {
        x: window.margin
        y: 24
        width: Math.min(640, window.inner)
        spacing: 12
        Txt { text: "Updates"; font.pixelSize: 28; font.weight: Font.DemiBold }
        Item { width: 1; height: 4 }
        Panel {
            id: appUpdates
            readonly property bool updating: backend.jobKind === "update" && backend.jobId === "*"
            readonly property bool queued: window.waiting.indexOf("*") >= 0
            readonly property bool found: window.pending.apps.length > 0 || window.pending.parts > 0
            function summary() {
                if (updating) return "Updating… " + backend.jobPercent + "%"
                if (queued) return "Waiting for the current job to finish"
                if (backend.checking) return "Checking…"
                if (window.pending.problem) return "Could not check. " + window.pending.problem
                const apps = window.pending.apps
                if (apps.length === 1) return "1 app has an update: " + apps[0]
                if (apps.length > 1) return apps.length + " apps have updates: " + apps.join(", ")
                if (window.pending.parts > 0) return "Shared parts that apps run on have updates."
                return window.pending.checked ? "Everything is up to date." : ""
            }
            height: Math.max(76, told.height + 32)
            Column {
                id: told
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 176
                spacing: 6
                Txt { text: "Apps"; font.weight: Font.DemiBold }
                Txt { width: parent.width; text: appUpdates.summary(); color: window.muted; wrapMode: Text.WordWrap; maximumLineCount: 4 }
                Txt { width: parent.width; text: "Debian's apps update with the system, below."; color: window.muted; font.pixelSize: 12 }
            }
            Pill {
                anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                visible: !backend.checking
                text: appUpdates.updating || appUpdates.queued ? "Cancel" : appUpdates.found ? "Update all" : "Check again"
                filled: appUpdates.found && !appUpdates.updating && !appUpdates.queued
                onClicked: {
                    if (appUpdates.updating || appUpdates.queued) backend.cancel("*")
                    else if (appUpdates.found) backend.updateAll()
                    else backend.checkUpdates()
                }
            }
        }
        Panel {
            Column {
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                spacing: 4
                Txt { text: "System"; font.weight: Font.DemiBold }
                Txt { text: "Updates for Umfa itself"; color: window.muted }
            }
            Pill { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } text: "Open"; onClicked: backend.systemUpdates() }
        }
    }
}
