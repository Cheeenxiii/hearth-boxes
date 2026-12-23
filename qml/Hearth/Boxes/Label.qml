import QtQuick
import Hearth.Design

// A few words over the pictures, dark on white.
Rectangle {
    id: root

    required property Metrics metrics
    property alias text: words.text

    width: words.implicitWidth + 28 * metrics.unit
    height: words.implicitHeight + 2 * metrics.unit
    radius: metrics.radiusSmall
    color: Tokens.focusFill

    UiText {
        id: words

        anchors.centerIn: parent
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textOnFocus
    }
}
