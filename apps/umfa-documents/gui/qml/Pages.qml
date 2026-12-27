import QtQuick

// The pages, one under another. Only those in sight exist, each at a place
// worked out beforehand, so a long file is as quick as a short one.
Flickable {
    id: view
    readonly property var sizes: window.pages
    readonly property int gap: 12
    // Screen pixels for one point of paper
    readonly property real scale_: {
        if (window.fit === "free") return window.zoom * 96 / 72
        let widest = 1, tallest = 1
        for (const s of sizes) { widest = Math.max(widest, s[0]); tallest = Math.max(tallest, s[1]) }
        const across = Math.max(0.1, (width - 2 * gap) / widest)
        return window.fit === "width" ? across : Math.min(across, Math.max(0.1, (height - 2 * gap) / tallest))
    }
    readonly property var tops: {
        const at = []
        let y = gap
        for (const s of sizes) { at.push(y); y += Math.round(s[1] * scale_) + gap }
        at.push(y)
        return at
    }
    readonly property real widest_: sizes.reduce((most, s) => Math.max(most, Math.round(s[0] * scale_)), 0)

    // The page at height `y`
    function pageAt(y) {
        let low = 0, high = Math.max(0, sizes.length - 1)
        while (low < high) {
            const middle = Math.ceil((low + high) / 2)
            if (tops[middle] <= y) low = middle
            else high = middle - 1
        }
        return low
    }
    readonly property int first: pageAt(contentY)
    readonly property int last: pageAt(contentY + height)
    // The one that fills most of the upper part
    readonly property int current: pageAt(contentY + height / 3)

    contentWidth: Math.max(width, widest_ + 2 * gap)
    contentHeight: tops.length ? tops[tops.length - 1] : 0
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    // Kept in place when the size of the pages changes
    property int heldPage: 0
    property real heldPart: 0
    property bool holding: false
    onContentYChanged: if (!holding && sizes.length) {
        heldPage = pageAt(contentY)
        heldPart = (contentY - tops[heldPage]) / Math.max(1, tops[heldPage + 1] - tops[heldPage])
    }
    onTopsChanged: {
        holding = true
        if (sizes.length && heldPage < sizes.length)
            scrollTo(heldPart === 0 ? tops[heldPage] - gap : tops[heldPage] + heldPart * (tops[heldPage + 1] - tops[heldPage]))
        holding = false
        later.restart()
    }
    function scrollTo(y) { contentY = Math.max(0, Math.min(y, contentHeight - height)) }
    function go(page) {
        const to = Math.max(0, Math.min(page, sizes.length - 1))
        // Scrolling would note the page above, whose foot shows in the gap
        holding = true
        scrollTo(tops[to] - gap)
        holding = false
        heldPage = to
        heldPart = 0
    }
    function show(page, part) { scrollTo(tops[page] + part * (tops[page + 1] - tops[page]) - height / 3) }
    // Brings a field into sight, with room under it
    function reveal(page, at) {
        const wide = Math.round(sizes[page][0] * scale_), high = Math.round(sizes[page][1] * scale_)
        const top = tops[page] + at[1] * high, left = Math.round((contentWidth - wide) / 2) + at[0] * wide
        if (top < contentY + 20 || top + at[3] * high > contentY + height - 60) scrollTo(top - height / 3)
        if (left < contentX || left + at[2] * wide > contentX + width)
            contentX = Math.max(0, Math.min(left - 20, contentWidth - width))
    }
    property alias editor: filling
    FieldEditor { id: filling; scroller: view; z: 2 }

    // Asked for a moment after things settle, not at every step of a scroll
    Timer { id: later; interval: 40; onTriggered: view.ask() }
    onFirstChanged: later.restart()
    onLastChanged: later.restart()
    function ask() {
        // Those in sight last, so that they are drawn first
        const around = [last + 1, first - 1]
        for (let p = last; p >= first; p--) around.push(p)
        for (const p of around)
            if (p >= 0 && p < sizes.length) window.want(p, Math.min(2400, Math.round(sizes[p][0] * scale_)), false)
    }

    Repeater {
        model: view.sizes.length ? Math.max(0, view.last - view.first + 1) : 0
        Rectangle {
            id: sheet
            required property int index
            readonly property int page: view.first + index
            readonly property var size: view.sizes[page] || [1, 1]
            readonly property var picture: window.drawn[page]
            width: Math.round(size[0] * view.scale_)
            height: Math.round(size[1] * view.scale_)
            x: Math.round((view.contentWidth - width) / 2)
            y: view.tops[page] || 0
            color: "#FFFFFF"

            Image { anchors.fill: parent; source: sheet.picture || ""; asynchronous: false; cache: false; smooth: true }

            // The pen line, from the drag until the page shows it
            property var pen: []
            property var sent: []
            onPictureChanged: sent = []
            Canvas {
                id: ink
                anchors.fill: parent
                visible: sheet.pen.length > 0 || sheet.sent.length > 0
                onPaint: {
                    const c = getContext("2d")
                    c.reset()
                    c.strokeStyle = window.paint
                    c.lineWidth = 2 * view.scale_
                    c.lineCap = "round"
                    c.lineJoin = "round"
                    for (const l of sheet.sent.concat([sheet.pen])) {
                        if (!l.length) continue
                        c.beginPath()
                        c.moveTo(l[0][0] * width, l[0][1] * height)
                        for (const p of l) c.lineTo(p[0] * width, p[1] * height)
                        c.stroke()
                    }
                }
            }

            // Where a form can be filled in
            Repeater {
                model: window.tool === "" ? window.fields[sheet.page] || [] : []
                Rectangle {
                    required property var modelData
                    x: modelData.at[0] * sheet.width; y: modelData.at[1] * sheet.height
                    width: modelData.at[2] * sheet.width; height: modelData.at[3] * sheet.height
                    radius: modelData.kind === "radio" ? width / 2 : 2
                    color: "#1F3D7DD9"
                }
            }

            // What was looked for, and what is selected
            Repeater {
                model: window.hits[sheet.page] || []
                Rectangle {
                    required property var modelData
                    required property int index
                    readonly property bool here: window.hitPage === sheet.page && window.hitIndex === index
                    x: modelData[0] * sheet.width; y: modelData[1] * sheet.height
                    width: modelData[2] * sheet.width; height: modelData[3] * sheet.height
                    color: here ? "#80FF8A00" : "#66FFCC00"
                }
            }
            Repeater {
                model: window.selectionPage === sheet.page ? window.selection : []
                Rectangle {
                    required property var modelData
                    x: modelData[0] * sheet.width; y: modelData[1] * sheet.height
                    width: modelData[2] * sheet.width; height: modelData[3] * sheet.height
                    color: "#553D7DD9"
                }
            }
            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                // A drag selects; it does not pull the page along
                preventStealing: true
                property point from
                property bool dragged: false
                function under(list, x, y) {
                    return (list || []).find(m => (Array.isArray(m.at[0]) ? m.at : [m.at]).some(a =>
                        x >= a[0] * width && x <= (a[0] + a[2]) * width && y >= a[1] * height && y <= (a[1] + a[3]) * height))
                }
                // Of marks one over another, the last made is on top
                function markAt(x, y) { return under((window.marks[sheet.page] || []).slice().reverse(), x, y) }
                function linkAt(x, y) { return window.tool === "" ? under(window.links[sheet.page], x, y) : undefined }
                function fieldAt(x, y) { return window.tool === "" ? under(window.fields[sheet.page], x, y) : undefined }
                readonly property var over: markAt(mouseX, mouseY)
                readonly property var field: fieldAt(mouseX, mouseY)
                cursorShape: window.tool === "draw" || window.tool === "note" ? Qt.CrossCursor
                    : window.tool === "erase" ? (over ? Qt.PointingHandCursor : Qt.ArrowCursor)
                    : field ? (field.kind === "line" || field.kind === "lines" || field.kind === "password" ? Qt.IBeamCursor : Qt.PointingHandCursor)
                    : linkAt(mouseX, mouseY) || (over && over.kind === "note") ? Qt.PointingHandCursor : Qt.IBeamCursor
                onPressed: event => {
                    view.forceActiveFocus()
                    from = Qt.point(event.x, event.y)
                    dragged = false
                    window.clearSelection()
                    if (window.tool === "draw") sheet.pen = [[event.x / width, event.y / height]]
                }
                onPositionChanged: event => {
                    if (!pressed) return
                    if (window.tool === "draw") {
                        const last = sheet.pen[sheet.pen.length - 1]
                        if (Math.abs(event.x - last[0] * width) + Math.abs(event.y - last[1] * height) < 2) return
                        sheet.pen.push([event.x / width, event.y / height])
                        ink.requestPaint()
                        return
                    }
                    if (window.tool === "erase" || window.tool === "note") return
                    if (!dragged && Math.abs(event.x - from.x) + Math.abs(event.y - from.y) < 4) return
                    dragged = true
                    window.select(sheet.page, from.x / width, from.y / height, event.x / width, event.y / height)
                }
                onReleased: event => {
                    if (window.tool === "draw") {
                        window.draw(sheet.page, sheet.pen)
                        sheet.sent = sheet.sent.concat([sheet.pen])
                        sheet.pen = []
                        ink.requestPaint()
                        return
                    }
                    if (dragged) {
                        if (window.textTool) window.markText(sheet.page, from.x / width, from.y / height, event.x / width, event.y / height)
                        return
                    }
                    const mark = markAt(event.x, event.y)
                    const field = fieldAt(event.x, event.y)
                    if (field) {
                        view.editor.open(sheet.page, field)
                        view.editor.cursorAt(event.x - field.at[0] * width, event.y - field.at[1] * height)
                        if (view.editor.boxed) view.editor.toggle()
                        return
                    }
                    if (window.tool === "erase") {
                        if (mark) window.erase(sheet.page, mark.number)
                    } else if (mark && mark.kind === "note") {
                        window.editNote(sheet.page, mark)
                    } else if (window.tool === "note") {
                        window.newNote(sheet.page, event.x / width, event.y / height)
                    } else {
                        const link = linkAt(event.x, event.y)
                        if (!link) return
                        if (link.web !== undefined) Qt.openUrlExternally(link.web)
                        else view.go(link.page)
                    }
                }
            }
        }
    }
}
