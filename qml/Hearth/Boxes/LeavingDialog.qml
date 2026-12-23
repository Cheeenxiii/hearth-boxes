import QtQuick
import Hearth.Design
import Hearth.Boxes

// The player leaves with changes that are not saved.
DialogLayer {
    id: root

    required property Desk desk

    shown: desk.over === Boxes.Leaving
    active: shown
    buttonLabels: desk.buttonLabels
    cardWidth: 1320 * metrics.unit
    hints: []

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Title
        text: qsTr("Leave without saving?")
    }

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: qsTr("If you leave now, your games and your boxes stay as they were.")
    }

    DialogButtons {
        width: parent.width
        metrics: root.metrics
        labels: [qsTr("Stay"), qsTr("Leave"), qsTr("See the changes")]
        focusIndex: root.shown ? root.desk.overFocus : -1
    }
}
