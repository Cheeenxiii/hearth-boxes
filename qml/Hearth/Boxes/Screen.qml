import QtQuick
import Hearth.Design
import Hearth.Boxes

// What every page has: a title, a content of 1920 by 1080 units in the middle,
// and the hints.
Item {
    id: root

    required property Desk desk
    required property Metrics metrics
    // Something else has the focus.
    required property bool covered
    required property string title
    property string subtitle
    // What the action button does; empty for nothing.
    property string action
    property var hints: []
    // Something is still being looked for, though the buttons already act.
    property bool busy: false
    readonly property real unit: metrics.unit
    default property alias content: stage.data

    Item {
        id: stage

        anchors.centerIn: parent
        width: 1920 * root.unit
        height: 1080 * root.unit

        Row {
            x: root.metrics.marginX
            y: root.metrics.marginTop
            spacing: root.metrics.rowPadding

            UiText {
                metrics: root.metrics
                textStyle: UiText.Title
                text: root.title
            }

            UiText {
                anchors.verticalCenter: parent.verticalCenter
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textTertiary
                text: root.subtitle
            }

            Waiting {
                anchors.verticalCenter: parent.verticalCenter
                metrics: root.metrics
                // Saving has its own dialog.
                expected: root.busy || root.desk.waiting !== Boxes.NotWaiting && root.desk.waiting !== Boxes.Saving
            }
        }

        Row {
            anchors.right: parent.right
            anchors.rightMargin: root.metrics.marginX
            y: root.metrics.marginTop + (root.metrics.titleLine - height) / 2
            visible: root.action !== ""
            spacing: root.metrics.hintGlyphGap

            ControllerGlyph {
                place: Controller.TopButton
                buttonLabels: root.desk.buttonLabels
                size: root.metrics.glyphSize
                color: Tokens.textPrimary
            }

            UiText {
                anchors.verticalCenter: parent.verticalCenter
                metrics: root.metrics
                textStyle: UiText.Label
                text: root.action
            }
        }

        HintBar {
            anchors.right: parent.right
            anchors.rightMargin: root.metrics.marginX
            visible: !root.covered
            metrics: root.metrics
            buttonLabels: root.desk.buttonLabels
            confirmsRight: root.desk.confirmsRight
            hints: root.hints.filter(hint => hint.label !== "")
        }
    }
}
