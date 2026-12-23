import QtQuick
import Hearth.Design

// Something to choose, and its value: left and right change it.
RowFrame {
    id: root

    required property string name
    required property string value
    property bool neutral: false

    UiText {
        id: label

        x: root.contentX
        anchors.verticalCenter: parent.verticalCenter
        metrics: root.metrics
        text: root.name
    }

    Row {
        anchors.right: parent.right
        anchors.rightMargin: root.metrics.rowPadding
        anchors.verticalCenter: parent.verticalCenter
        spacing: root.metrics.space2

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.focused
            name: "caret-left"
            size: root.metrics.chevronSize
            color: Tokens.textPrimary
        }

        UiText {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, root.width - label.width - 2 * root.contentX - 3 * root.metrics.space2 - 2 * root.metrics.chevronSize)
            elide: Text.ElideRight
            metrics: root.metrics
            color: root.neutral ? Tokens.textSecondary : Tokens.textPrimary
            text: root.value
        }

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.focused
            name: "caret-right"
            size: root.metrics.chevronSize
            color: Tokens.textPrimary
        }
    }
}
