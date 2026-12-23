pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The moves of a creature, and all those that can take their place.
Screen {
    id: root

    readonly property var view: desk.moves

    //: %1 is a creature.
    title: qsTr("Moves of %1").arg(Words.name(desk.editor))
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: view.choosing ? qsTr("Select") : qsTr("Change")
        }
    ]

    Shoulders {
        desk: root.desk
        metrics: root.metrics
        visible: root.view.choosing ?? false
        text: qsTr("By letter")
    }

    // A move and its type.
    component Line: RowFrame {
        id: line

        required property var move
        property string none

        metrics: root.metrics
        height: 76 * root.unit

        UiText {
            x: root.metrics.rowPadding
            anchors.verticalCenter: parent.verticalCenter
            width: (kind.visible ? kind.x : parent.width) - x - root.metrics.space3
            elide: Text.ElideRight
            metrics: root.metrics
            color: line.move?.name ? Tokens.textPrimary : Tokens.textSecondary
            text: line.move?.name ?? line.none
        }

        Tag {
            id: kind

            anchors.right: parent.right
            anchors.rightMargin: root.metrics.rowPadding
            anchors.verticalCenter: parent.verticalCenter
            visible: line.move?.type !== undefined
            metrics: root.metrics
            text: Words.type(line.move?.type ?? "")
        }
    }

    Column {
        x: 36 * root.unit
        y: root.metrics.contentTop
        width: 800 * root.unit

        Repeater {
            model: root.view.slots.length

            delegate: Line {
                required property int index

                width: parent.width
                move: root.view.slots[index]
                none: qsTr("Free")
                focused: index === root.view.slot && !root.view.choosing && !root.covered
                selected: index === root.view.slot
            }
        }
    }

    Rectangle {
        x: 900 * root.unit
        y: root.metrics.contentTop
        width: 956 * root.unit
        height: 836 * root.unit
        radius: root.metrics.radiusLarge
        color: root.view.choosing ? Greys.panel : Greys.restingPanel

        ListView {
            x: root.metrics.space3
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 2 * x
            // Whole lines.
            height: 760 * root.unit
            clip: true
            interactive: false
            model: root.view.count ?? 0
            currentIndex: root.view.focus ?? 0
            preferredHighlightBegin: height / 2 - 76 * root.unit
            preferredHighlightEnd: height / 2 + 76 * root.unit
            highlightRangeMode: ListView.ApplyRange
            highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

            delegate: Line {
                required property int index

                width: ListView.view.width
                move: root.view.around[index - root.view.first]
                none: index === 0 ? qsTr("No move") : ""
                focused: index === root.view.focus && root.view.choosing && !root.covered
            }
        }
    }
}
