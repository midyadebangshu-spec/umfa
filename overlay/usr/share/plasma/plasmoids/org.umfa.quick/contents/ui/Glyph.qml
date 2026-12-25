import QtQuick
import QtQuick.Controls.impl

// One of the widget's line icons, in any colour
IconImage {
    property string mark: ""
    property int size: 18
    width: size
    height: size
    sourceSize: Qt.size(size, size)
    source: mark ? Qt.resolvedUrl("../images/" + mark + ".svg") : ""
}
