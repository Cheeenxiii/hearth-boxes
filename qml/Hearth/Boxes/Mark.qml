import QtQuick
import Hearth.Design
import Hearth.Boxes

// A sign in the corner of a cell.
Rectangle {
    id: root

    required property Metrics metrics
    required property string name

    anchors.left: parent.left
    anchors.bottom: parent.bottom
    anchors.margins: 6 * metrics.unit
    width: 34 * metrics.unit
    height: width
    radius: width / 2
    color: Tokens.bgBase

    PathShape {
        anchors.centerIn: parent
        path: Icons.path(root.name) || BoxIcons.path(root.name)
        drawingSize: Icons.viewBoxSize
        size: 30 * root.metrics.unit
        color: Tokens.warning
    }
}
