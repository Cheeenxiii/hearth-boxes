import QtQuick
import Hearth.Design

// A creature: its picture, from a game of the player, or its name without one.
Item {
    id: root

    required property Metrics metrics
    // As `src/bridge/view.rs` describes it.
    required property var creature
    // On the pictures, which are alike in all sizes.
    readonly property bool drawn: image.status === Image.Ready

    Image {
        id: image

        anchors.fill: parent
        source: root.creature?.picture ?? ""
        fillMode: Image.PreserveAspectFit
        sourceSize: Qt.size(0, 0)
        smooth: true
        mipmap: true
        asynchronous: true
    }

    UiText {
        anchors.fill: parent
        visible: !root.drawn && image.status !== Image.Loading
        metrics: root.metrics
        textStyle: UiText.Caption
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.WordWrap
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 18 * root.metrics.unit
        text: Words.name(root.creature)
    }
}
