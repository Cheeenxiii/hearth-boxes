import QtQuick
import Hearth.Design
import Hearth.Boxes

// What the shoulder buttons go through, at the top right of a page.
Row {
    id: root

    required property Desk desk
    required property Metrics metrics
    property alias text: words.text

    anchors.right: parent.right
    anchors.rightMargin: metrics.marginX
    y: metrics.marginTop + (metrics.titleLine - height) / 2
    spacing: metrics.space3

    ControllerGlyph {
        place: Controller.L1Button
        buttonLabels: root.desk.buttonLabels
        size: root.metrics.glyphSize
        color: Tokens.textPrimary
    }

    UiText {
        id: words

        anchors.verticalCenter: parent.verticalCenter
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
    }

    ControllerGlyph {
        place: Controller.R1Button
        buttonLabels: root.desk.buttonLabels
        size: root.metrics.glyphSize
        color: Tokens.textPrimary
    }
}
