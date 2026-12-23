pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The creatures that a game was lent and that are not seen in its boxes: the player
// may have them along, or can take them back as they left.
Screen {
    id: root

    readonly property var view: desk.absent
    readonly property var creatures: view.creatures
    readonly property var one: creatures[view.focus] ?? null
    readonly property string game: Words.game(view.game)

    title: qsTr("Not found in the game")
    subtitle: game
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: one ? qsTr("Take back") : ""
        }
    ]

    ListView {
        x: 36 * root.unit
        y: root.metrics.contentTop
        width: 800 * root.unit
        height: 860 * root.unit
        clip: true
        interactive: false
        spacing: root.metrics.space2
        model: root.creatures.length
        currentIndex: root.view.focus
        highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

        delegate: RowFrame {
            id: row

            required property int index
            readonly property var creature: root.creatures[index] ?? {}

            width: ListView.view.width
            height: 136 * root.unit
            metrics: root.metrics
            focused: index === root.view.focus

            Picture {
                id: picture

                x: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter
                width: 104 * root.unit
                height: width
                metrics: root.metrics
                creature: row.creature
            }

            Column {
                anchors.left: picture.right
                anchors.leftMargin: root.metrics.rowPadding
                anchors.right: parent.right
                anchors.rightMargin: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter

                UiText {
                    width: parent.width
                    elide: Text.ElideRight
                    metrics: root.metrics
                    text: Words.name(row.creature)
                }

                UiText {
                    visible: !(row.creature.egg ?? false)
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    //: %1 is a level.
                    text: qsTr("Level %1 when it left").arg(row.creature.level ?? "")
                }
            }
        }
    }

    Rectangle {
        x: 900 * root.unit
        y: root.metrics.contentTop
        width: 956 * root.unit
        height: details.height + 2 * details.y
        visible: root.one !== null
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Column {
            id: details

            x: 44 * root.unit
            y: 40 * root.unit
            width: parent.width - 2 * x
            spacing: root.metrics.space5

            UiText {
                width: parent.width
                wrapMode: Text.Wrap
                metrics: root.metrics
                textStyle: UiText.Heading
                //: %1 is a creature.
                text: qsTr("Do you have %1 along?").arg(Words.name(root.one))
            }

            UiText {
                width: parent.width
                wrapMode: Text.Wrap
                metrics: root.metrics
                color: Tokens.textSecondary
                text: qsTr("If it is in your team, put it in a box of the game and save there, then open the game again here: it can come back with all that it lived.")
            }

            UiText {
                width: parent.width
                visible: root.view.unreadable
                wrapMode: Text.Wrap
                metrics: root.metrics
                color: Tokens.textSecondary
                text: qsTr("The game holds something that can't be read: it may be this one.")
            }

            UiText {
                width: parent.width
                wrapMode: Text.Wrap
                metrics: root.metrics
                color: Tokens.textSecondary
                text: qsTr("If the game does not have it any more, take it back as it was when it left. Should it show up there again, you will be asked about it.")
            }
        }
    }
}
