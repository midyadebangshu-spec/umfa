import QtQuick

// A raised piece: a soft fill, a hair of an edge, and light catching the top
Rectangle {
    id: surface
    radius: 14
    color: window.card
    border.width: 1
    border.color: window.edge
    // Lifted off the page: in the light theme by a shadow under it
    Rectangle {
        visible: !window.night
        z: -1
        anchors { fill: parent; topMargin: 3; bottomMargin: -3; leftMargin: 2; rightMargin: 2 }
        radius: surface.radius
        color: "#0F14151A"
    }
    Rectangle {
        visible: window.night
        anchors { top: parent.top; topMargin: 1; horizontalCenter: parent.horizontalCenter }
        width: Math.max(0, parent.width - 2 * surface.radius)
        height: 1
        color: "#16FFFFFF"
    }
}
