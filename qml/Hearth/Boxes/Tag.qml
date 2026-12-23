import QtQuick
import Hearth.Design

// A word in a box, such as a type.
Rectangle {
    id: root

    required property Metrics metrics
    property alias text: words.text

    width: words.implicitWidth + 28 * metrics.unit
    height: 40 * metrics.unit
    radius: metrics.radiusSmall
    color: Tokens.stroke

    UiText {
        id: words

        anchors.centerIn: parent
        metrics: root.metrics
        textStyle: UiText.Caption
        color: Tokens.textSecondary
    }
}
