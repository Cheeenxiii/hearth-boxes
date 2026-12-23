pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// Whether a real game could have made a creature, point by point.
Screen {
    id: root

    readonly property var one: desk.sheet

    function point(name: string, wrong: bool): var {
        switch (name) {
        case "encounter":
            return [qsTr("Encounter"), wrong ? qsTr("No game gives it like this") : qsTr("A game can give it like this")];
        case "level":
            return [qsTr("Level and evolution"), wrong ? qsTr("One of them doesn't fit how it was met") : qsTr("They fit how it was met")];
        case "moves":
            return [qsTr("Moves"), wrong ? qsTr("It can't learn all of them") : qsTr("It can learn all of them")];
        case "ability":
            return [qsTr("Ability"), wrong ? qsTr("It can't have this one") : qsTr("It can have this one")];
        case "genes":
            return [qsTr("Values at birth"), wrong ? qsTr("A game doesn't draw them together") : qsTr("A game can draw them together")];
        case "training":
            return [qsTr("Training"), wrong ? qsTr("It got more than a game allows") : qsTr("It got no more than a game allows")];
        case "belongings":
            return [qsTr("Item, ball, ribbons and form"), wrong ? qsTr("It can't have one of them") : qsTr("It can have them")];
        default:
            return [qsTr("Trainer and name"), wrong ? qsTr("A game doesn't write them like this") : qsTr("A game can write them like this")];
        }
    }

    readonly property string explanation: {
        switch (one.truth) {
        case "possible":
            return qsTr("A real game could have given it just as it is. That does not prove that one did.");
        case "unsure":
            return qsTr("It says that it was given at an event, and nothing here can tell whether it was. You can keep it as it is.");
        case "copy":
            return qsTr("It was not born in this game, so the game would not have given it like this. The one of your boxes is what counts: it comes back there with what it lived.");
        default:
            return qsTr("You can keep it as it is. It may be refused in an online trade or in a tournament.");
        }
    }

    //: %1 is a creature.
    title: qsTr("Check of %1").arg(Words.name(one))
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        }
    ]

    Column {
        x: 64 * root.unit
        y: 132 * root.unit
        width: 900 * root.unit

        Repeater {
            model: root.one.points

            delegate: Item {
                id: row

                required property var modelData
                readonly property var words: root.point(modelData.name, modelData.wrong)

                width: parent.width
                height: 104 * root.unit

                Icon {
                    id: sign

                    anchors.verticalCenter: parent.verticalCenter
                    name: row.modelData.wrong ? "warning" : "check"
                    size: root.metrics.iconRow
                    color: row.modelData.wrong ? Tokens.warning : Tokens.textPrimary
                }

                Column {
                    anchors.left: sign.right
                    anchors.leftMargin: root.metrics.rowPadding
                    anchors.verticalCenter: parent.verticalCenter

                    UiText {
                        metrics: root.metrics
                        text: row.words[0]
                    }

                    UiText {
                        metrics: root.metrics
                        textStyle: UiText.Label
                        color: Tokens.textSecondary
                        text: row.words[1]
                    }
                }
            }
        }
    }

    Rectangle {
        x: 1040 * root.unit
        y: 132 * root.unit
        width: 816 * root.unit
        height: details.height + 2 * details.y
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Column {
            id: details

            x: 44 * root.unit
            y: 40 * root.unit
            width: parent.width - 2 * x
            spacing: root.metrics.space4

            UiText {
                width: parent.width
                wrapMode: Text.Wrap
                metrics: root.metrics
                textStyle: UiText.Heading
                text: Words.truth(root.one.truth ?? "")
            }

            UiText {
                width: parent.width
                wrapMode: Text.Wrap
                metrics: root.metrics
                color: Tokens.textSecondary
                text: root.explanation
            }
        }
    }
}
