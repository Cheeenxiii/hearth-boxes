import QtQuick
import Hearth.Design
import Hearth.Boxes

// The saves are being written.
DialogLayer {
    id: root

    required property Desk desk

    shown: desk.waiting === Boxes.Saving
    active: shown
    buttonLabels: desk.buttonLabels
    cardWidth: 900 * metrics.unit
    hints: []

    Row {
        width: parent.width
        spacing: root.metrics.space4

        Spinner {
            id: spinner

            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
        }

        UiText {
            width: parent.width - spinner.width - parent.spacing
            wrapMode: Text.Wrap
            metrics: root.metrics
            textStyle: UiText.Title
            text: qsTr("Saving")
        }
    }

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: qsTr("If the power is cut now, no Pokémon is lost.")
    }
}
