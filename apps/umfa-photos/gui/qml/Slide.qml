import QtQuick

// A slider from -100 to 100, filled from the middle, which is the photo as it was
Item {
    id: slide
    property string name
    property int value: 0
    signal began()
    signal moved(int to)
    signal ended()
    width: 224
    height: 38
    activeFocusOnTab: true
    Accessible.role: Accessible.Slider
    Accessible.name: name
    function step(to) { began(); moved(Math.max(-100, Math.min(100, to))); ended() }
    Keys.onLeftPressed: step(value - 5)
    Keys.onRightPressed: step(value + 5)

    Txt { text: slide.name; font.pixelSize: 12; font.underline: slide.activeFocus }
    Txt { anchors.right: parent.right; text: (slide.value > 0 ? "+" : "") + slide.value; font.pixelSize: 12; opacity: 0.65 }
    Rectangle { y: 26; width: parent.width; height: 4; radius: 2; color: app.ink; opacity: 0.22 }
    Rectangle { y: 26; x: parent.width / 2 + Math.min(0, slide.value) / 200 * parent.width; width: Math.abs(slide.value) / 200 * parent.width; height: 4; color: app.ink }
    Rectangle { y: 20; x: (slide.value + 100) / 200 * parent.width - 8; width: 16; height: 16; radius: 8; color: "#FFFFFF"; border.color: "#5914151A" }
    MouseArea {
        anchors.fill: parent
        preventStealing: true
        cursorShape: Qt.PointingHandCursor
        function to(x) {
            const v = Math.round(x / width * 200 - 100)
            // The middle catches
            slide.moved(Math.abs(v) < 4 ? 0 : Math.max(-100, Math.min(100, v)))
        }
        onPressed: mouse => { slide.began(); to(mouse.x) }
        onPositionChanged: mouse => { if (pressed) to(mouse.x) }
        onReleased: slide.ended()
        onDoubleClicked: slide.step(0)
    }
}
