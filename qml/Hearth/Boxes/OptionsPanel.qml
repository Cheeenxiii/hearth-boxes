pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// What can be done on the page, on the left.
Item {
    id: root

    required property Desk desk
    required property Metrics metrics

    readonly property bool shown: desk.over === Boxes.Options
    readonly property list<string> choices: desk.choices

    function choice(name: string): var {
        switch (name) {
        case "sheet":
            return ["eye", qsTr("See all about it")];
        case "several":
            return ["selection-plus", qsTr("Take several")];
        case "rename":
            return ["textbox", qsTr("Give it a name")];
        case "name-box":
            return ["tag", qsTr("Name the box")];
        case "evolve":
            return ["arrow-clockwise", qsTr("Make it evolve"), qsTr("by trade")];
        case "sort":
            return ["sort-ascending", qsTr("Sort")];
        case "edit":
            return ["pencil-simple", qsTr("Change its traits")];
        case "duplicate":
            return ["copy", qsTr("Make a second one")];
        case "release":
            return ["trash", qsTr("Release")];
        case "settings":
            return ["gear-six", qsTr("Settings")];
        case "undo":
            return ["arrow-counter-clockwise", qsTr("Undo the last change")];
        case "find":
            return ["magnifying-glass", qsTr("Find lent Pokémon")];
        default:
            return ["folder", qsTr("Change folder")];
        }
    }

    opacity: shown ? 1 : 0
    visible: opacity > 0

    Behavior on opacity {
        NumberAnimation {
            duration: Tokens.durationBase
            easing.type: root.shown ? Tokens.easingEnter : Tokens.easingExit
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Tokens.scrim
    }

    Rectangle {
        x: root.shown || Motion.reduced ? 0 : -root.metrics.panelSlide
        width: root.metrics.overlayPanelWidth
        height: parent.height
        color: Tokens.bgOverlay

        Behavior on x {
            enabled: !Motion.reduced

            SpringAnimation {
                spring: Tokens.panelSpring
                damping: Tokens.panelDamping
                epsilon: root.metrics.travelEpsilon
            }
        }

        // The spring goes a little further than its end.
        Rectangle {
            anchors.right: parent.left
            width: root.metrics.panelSlide
            height: parent.height
            color: parent.color
        }

        Column {
            x: root.metrics.panelPaddingX
            y: root.metrics.panelPaddingY
            width: parent.width - 2 * x
            spacing: root.metrics.space1

            UiText {
                x: root.metrics.rowPadding
                height: root.metrics.titleLine + root.metrics.space4
                verticalAlignment: Text.AlignTop
                metrics: root.metrics
                textStyle: UiText.Title
                text: qsTr("Options")
            }

            Repeater {
                model: root.choices

                delegate: RowFrame {
                    id: row

                    required property int index
                    required property string modelData

                    width: parent.width
                    metrics: root.metrics
                    leadingWidth: metrics.iconRow
                    focused: root.shown && index === root.desk.overFocus

                    PathShape {
                        readonly property string sign: root.choice(row.modelData)[0]

                        x: root.metrics.rowPadding
                        anchors.verticalCenter: parent.verticalCenter
                        path: Icons.path(sign) || BoxIcons.path(sign)
                        drawingSize: Icons.viewBoxSize
                        size: root.metrics.iconRow
                        color: Tokens.textPrimary
                    }

                    UiText {
                        x: row.contentX
                        anchors.verticalCenter: parent.verticalCenter
                        width: note.x - x - root.metrics.space3
                        elide: Text.ElideRight
                        metrics: root.metrics
                        text: root.choice(row.modelData)[1]
                    }

                    UiText {
                        id: note

                        anchors.right: parent.right
                        anchors.rightMargin: root.metrics.rowPadding
                        anchors.verticalCenter: parent.verticalCenter
                        metrics: root.metrics
                        textStyle: UiText.Label
                        color: Tokens.textSecondary
                        text: root.choice(row.modelData)[2] ?? ""
                    }
                }
            }
        }
    }

    HintBar {
        anchors.right: parent.right
        anchors.rightMargin: root.metrics.marginX
        metrics: root.metrics
        buttonLabels: root.desk.buttonLabels
        confirmsRight: root.desk.confirmsRight
        hints: [
            {
                button: HintBar.Back,
                label: qsTr("Back")
            },
            {
                button: HintBar.Accept,
                label: qsTr("Select")
            }
        ]
    }
}
