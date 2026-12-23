import QtQuick
import Hearth.Design

// The focus around an element: a gap, then the ring.
Rectangle {
    id: root

    required property Metrics metrics
    // Of the element, which is the parent.
    required property real around

    readonly property real reach: metrics.focusGap + metrics.focusRingWidth

    anchors.fill: parent
    anchors.margins: -reach
    radius: around + reach
    color: "transparent"
    border.color: Tokens.focusRing
    border.width: metrics.focusRingWidth
}
