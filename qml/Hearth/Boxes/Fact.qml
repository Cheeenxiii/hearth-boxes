import QtQuick
import Hearth.Design

// A name, and what it stands for at the end of the line.
Item {
    id: root

    required property Metrics metrics
    required property string name
    required property string value

    implicitHeight: metrics.labelLine

    UiText {
        id: label

        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        text: root.name
    }

    UiText {
        anchors.left: label.right
        anchors.leftMargin: root.metrics.iconGap
        anchors.right: parent.right
        horizontalAlignment: Text.AlignRight
        metrics: root.metrics
        textStyle: UiText.Label
        elide: Text.ElideMiddle
        text: root.value
    }
}
