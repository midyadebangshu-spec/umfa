import QtQuick

// Rows that belong together, on one raised piece
Surface {
    id: card
    default property alias rows: column.data
    width: parent ? parent.width : 0
    height: column.height
    Column { id: column; width: card.width }
}
