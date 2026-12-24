import QtQuick
import Hearth.Design
import Hearth.Boxes

// A place of a box, and the creature that it holds.
Rectangle {
    id: root

    required property Metrics metrics
    // What `View::slot` describes.
    required property var slot
    required property bool focused
    // The panel that it is in has the cursor.
    required property bool active
    // What it holds is carried, or gives way to what is.
    property bool leaving: slot.away ?? false

    readonly property real unit: metrics.unit

    width: 132 * unit
    height: 114 * unit
    radius: metrics.radiusMedium
    color: {
        if (focused)
            return Greys.focused;
        if (slot.held)
            return active ? Greys.cell : Greys.restingCell;
        return active ? Greys.empty : Greys.restingEmpty;
    }

    Picture {
        anchors.centerIn: parent
        width: 104 * root.unit
        height: width
        visible: root.slot.held ?? false
        opacity: root.leaving ? Greys.takenPicture : root.active ? 1 : Greys.restingPicture
        metrics: root.metrics
        creature: root.slot.held ? root.slot : null
    }

    BoxIcon {
        anchors.centerIn: parent
        visible: root.slot.unreadable ?? false
        name: "prohibit"
        size: root.metrics.iconSize
        color: root.focused ? Tokens.textPrimary : Tokens.textTertiary
    }

    // The player has something to decide about it.
    Mark {
        visible: root.slot.twin ?? false
        metrics: root.metrics
        name: "warning"
    }
}
