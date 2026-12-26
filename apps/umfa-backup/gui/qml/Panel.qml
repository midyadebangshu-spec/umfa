import QtQuick

// Rows that belong together, on one raised piece
Rectangle {
    default property alias rows: column.data
    height: column.height
    radius: 14
    color: window.card
    border.color: window.edge
    Column { id: column; width: parent.width }
}
