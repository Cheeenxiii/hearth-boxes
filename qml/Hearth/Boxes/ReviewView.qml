pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// What saving will do: the creatures that change place or become others, and what each
// one takes along.
Screen {
    id: root

    readonly property var view: desk.review
    readonly property var trips: view.trips
    readonly property var one: trips[view.trip] ?? null
    readonly property string game: Words.game(one?.game ?? "")

    function change(change: string): string {
        switch (change) {
        case "evolved":
            return qsTr("Evolves");
        case "renamed":
            return qsTr("Changes its name");
        case "edited":
            return qsTr("Is changed");
        case "released":
            return qsTr("Is released");
        default:
            return qsTr("Is as it was again");
        }
    }

    title: qsTr("Save the changes")
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: view.button >= 0 ? qsTr("Select") : ""
        }
    ]

    // The names of moves, one under the other.
    component Moves: Column {
        id: list

        property alias title: heading.text
        property list<string> moves

        width: 410 * root.unit
        spacing: root.metrics.space3
        visible: moves.length > 0

        UiText {
            id: heading

            metrics: root.metrics
            textStyle: UiText.Label
            color: Tokens.textSecondary
        }

        Repeater {
            model: list.moves

            delegate: UiText {
                required property string modelData

                width: list.width
                elide: Text.ElideRight
                metrics: root.metrics
                text: modelData
            }
        }
    }

    ListView {
        x: 36 * root.unit
        y: root.metrics.contentTop
        width: 800 * root.unit
        height: 712 * root.unit
        clip: true
        interactive: false
        spacing: root.metrics.space2
        model: root.trips.length
        currentIndex: root.view.trip
        highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

        delegate: RowFrame {
            id: row

            required property int index
            readonly property var trip: root.trips[index] ?? {}

            width: ListView.view.width
            height: 136 * root.unit
            metrics: root.metrics
            focused: index === root.view.trip && root.view.button < 0
            selected: index === root.view.trip

            Picture {
                id: picture

                x: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter
                width: 104 * root.unit
                height: width
                metrics: root.metrics
                creature: row.trip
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
                    text: Words.name(row.trip)
                }

                UiText {
                    width: parent.width
                    elide: Text.ElideRight
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    text: {
                        if (row.trip.change)
                            return root.change(row.trip.change);
                        if (row.trip.left)
                            //: %1 is a game.
                            return qsTr("Leaves %1").arg(Words.game(row.trip.left));
                        if (row.trip.game)
                            //: %1 is a game.
                            return qsTr("Goes to %1").arg(Words.game(row.trip.game));
                        return qsTr("Goes to your boxes");
                    }
                }
            }
        }
    }

    UiText {
        anchors.centerIn: parent
        width: 1000 * root.unit
        visible: root.trips.length === 0
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: qsTr("No Pokémon goes from one game to another. Only the boxes change.")
    }

    Rectangle {
        x: 900 * root.unit
        y: root.metrics.contentTop
        width: 956 * root.unit
        height: Math.max(details.height + 2 * 40 * root.unit, 480 * root.unit)
        visible: root.one !== null
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Column {
            id: details

            x: 44 * root.unit
            y: 40 * root.unit
            width: parent.width - 2 * x
            spacing: root.metrics.space5

            Column {
                width: parent.width

                UiText {
                    width: parent.width
                    elide: Text.ElideRight
                    metrics: root.metrics
                    textStyle: UiText.Heading
                    text: {
                        if (root.one?.former)
                            //: %1 and %2 are species, or names.
                            return qsTr("%1 becomes %2").arg(root.one.former).arg(root.one.change === "renamed" ? Words.name(root.one) : root.one.species);
                        if (root.one?.change)
                            return Words.name(root.one);
                        if (root.one?.left)
                            //: %1 is a creature.
                            return qsTr("Only one %1").arg(Words.name(root.one));
                        if (root.game !== "")
                            //: %1 is a creature, %2 a game.
                            return qsTr("%1 in %2").arg(Words.name(root.one)).arg(root.game);
                        //: %1 is a creature.
                        return qsTr("%1 in your boxes").arg(Words.name(root.one));
                    }
                }

                UiText {
                    width: parent.width
                    visible: text !== ""
                    wrapMode: Text.Wrap
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    text: {
                        if (root.one?.change === "renamed")
                            return qsTr("Your games find it with this name the next time it goes there.");
                        if (root.one?.former)
                            return qsTr("It keeps its level, its moves and its trainer.");
                        if (root.one?.change === "edited")
                            return qsTr("You changed it. Your games find it like this the next time it goes there.");
                        if (root.one?.change === "released")
                            return qsTr("It leaves for good.");
                        if (root.one?.change === "restored")
                            return qsTr("It is as it was before you changed it.");
                        if (root.one?.replaced)
                            //: %1 is a game.
                            return qsTr("The one of %1 takes the place of the one of your boxes.").arg(Words.game(root.one.left));
                        if (root.one?.left)
                            //: %1 is a game.
                            return qsTr("The one of %1 is removed. Yours stays as it is.").arg(Words.game(root.one.left));
                        // What is below says otherwise.
                        if (root.one?.putsItemDown || (root.game === "" && (root.one?.recalled || root.one?.learnedMoves > 0)))
                            return "";
                        return root.game !== "" ? qsTr("When it comes back, it finds everything again.") : qsTr("It keeps everything that it has.");
                    }
                }
            }

            Row {
                spacing: root.metrics.space6

                Moves {
                    title: root.one?.left || root.one?.change ? qsTr("Its moves") : qsTr("Goes with it")
                    moves: root.one?.moves ?? []
                }

                Moves {
                    title: qsTr("Waits in your boxes")
                    moves: root.one?.waitingMoves ?? []
                }
            }

            Fact {
                width: parent.width
                visible: root.one?.waitingItem !== undefined
                metrics: root.metrics
                name: qsTr("Its item stays in your boxes")
                value: root.one?.waitingItem ?? ""
            }

            Fact {
                width: parent.width
                visible: root.one?.usedItem !== undefined
                metrics: root.metrics
                name: qsTr("Its item is used")
                value: root.one?.usedItem ?? ""
            }

            Repeater {
                model: [[root.one?.recalled, qsTr("It is as it was when it left. What it lived since then stays in the game that had it.")], [root.one?.putsItemDown, qsTr("Its item can't follow it: nothing like it exists in later games.")], [root.one?.learnedMoves > 0, qsTr("It learned %n move(s) in the game that it left, and keeps its own instead.", "", root.one?.learnedMoves ?? 0)], [root.one?.abilityChanges, qsTr("It has another ability there.")], [root.one?.nameStays, qsTr("The name that you gave it can't be written there.")], [root.one?.trainerChanges, qsTr("The name of its trainer can't be wholly written there.")]].filter(note => note[0])

                delegate: UiText {
                    required property var modelData

                    width: details.width
                    wrapMode: Text.Wrap
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    text: modelData[1]
                }
            }
        }
    }

    Row {
        x: root.metrics.marginX
        y: 868 * root.unit
        spacing: root.metrics.rowPadding

        PillButton {
            width: 360 * root.unit
            metrics: root.metrics
            focused: root.view.button === 0
            text: qsTr("Save")
        }

        PillButton {
            width: 400 * root.unit
            metrics: root.metrics
            focused: root.view.button === 1
            text: qsTr("Go on moving")
        }
    }

    UiText {
        x: 900 * root.unit
        y: 868 * root.unit + (root.metrics.buttonHeight - height) / 2
        width: 956 * root.unit
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        text: qsTr("A copy of each save is kept before it is written.")
    }
}
