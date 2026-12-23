pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// A creature of a game looks to be one of the player: which one to keep.
Screen {
    id: root

    readonly property var view: desk.asking
    readonly property string name: Words.name(view)
    readonly property string game: Words.game(view.game ?? "")

    function answer(name: string): string {
        switch (name) {
        case "mine":
            return qsTr("Keep the one of your boxes");
        case "theirs":
            //: %1 is a game.
            return qsTr("Keep the one of %1").arg(game);
        case "another":
            return qsTr("They are two different Pokémon");
        default:
            return qsTr("Decide later");
        }
    }

    function consequence(name: string): string {
        switch (name) {
        case "mine":
            if (view.isTwin)
                //: %1 is a game.
                return qsTr("The one of %1 will be removed from this game. A copy of the save is kept.").arg(game);
            //: %1 is a game.
            return qsTr("The one of %1 becomes again what it was in your boxes.").arg(game);
        case "theirs":
            return view.isTwin ? qsTr("It leaves this game and replaces the one of your boxes. A copy of the save is kept.") : qsTr("What it did since then in your boxes is lost.");
        case "another":
            return qsTr("Both stay where they are.");
        default:
            return qsTr("Until then, it can't be moved.");
        }
    }

    title: {
        if (view.isTwin)
            //: %1 is a creature.
            return qsTr("%1 may be there twice").arg(name);
        //: %1 is a creature.
        return qsTr("%1 comes from an earlier save").arg(name);
    }
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Later")
        },
        {
            button: HintBar.Accept,
            label: qsTr("Select")
        }
    ]

    UiText {
        x: root.metrics.marginX
        y: 124 * root.unit
        width: 1792 * root.unit
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: {
            if (root.view.isTwin)
                //: %1 is a creature, %2 a game.
                return qsTr("The %1 of %2 looks like one that you already have in your boxes. The game may have gone back to a save from before you moved it.").arg(root.name).arg(root.game);
            //: %1 is a creature, %2 a game.
            return qsTr("%2 went back to a save from before. The %1 there is older than what your boxes know about it.").arg(root.name).arg(root.game);
        }
    }

    Rectangle {
        x: root.metrics.marginX
        y: 240 * root.unit
        width: 1792 * root.unit
        height: 300 * root.unit
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Picture {
            id: picture

            x: root.metrics.space5
            anchors.verticalCenter: parent.verticalCenter
            width: 208 * root.unit
            height: width
            metrics: root.metrics
            creature: root.view
        }

        About {
            anchors.left: picture.right
            anchors.leftMargin: root.metrics.space4
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            height: 154 * root.unit
            metrics: root.metrics
            creature: root.view
            game: root.game
        }
    }

    Column {
        x: 36 * root.unit
        y: 588 * root.unit
        width: 1240 * root.unit
        spacing: root.metrics.space1

        Repeater {
            model: root.view.answers.length

            delegate: RowFrame {
                id: row

                required property int index

                width: parent.width
                metrics: root.metrics
                focused: index === root.view.focus

                UiText {
                    x: row.contentX
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    text: root.answer(root.view.answers[row.index] ?? "")
                }
            }
        }
    }

    UiText {
        x: 64 * root.unit
        y: 948 * root.unit
        width: 1240 * root.unit
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        text: root.consequence(root.view.answers[root.view.focus] ?? "")
    }
}
