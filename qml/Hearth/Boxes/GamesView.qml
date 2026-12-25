pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The saves of the folder, or of the games that the console lends, and what the one with the focus holds.
Screen {
    id: root

    readonly property var view: desk.games
    readonly property var found: view.found
    readonly property var one: found[view.focus] ?? null
    readonly property bool looking: desk.waiting === Boxes.Looking
    function accept(): string {
        if (looking)
            return "";
        if (!none)
            return qsTr("Open");
        if (!view.isRead)
            return qsTr("Try again");
        return view.lent ? "" : qsTr("Change folder");
    }

    readonly property bool none: found.length === 0 && !looking

    title: qsTr("Which game to open?")
    subtitle: view.count > 0 ? Words.count(view.count) : ""
    action: view.changes > 0 && !looking ? qsTr("Save the changes") : ""
    hints: [
        {
            button: HintBar.Menu,
            label: looking ? "" : qsTr("Options")
        },
        {
            button: HintBar.Back,
            label: looking && view.changes > 0 ? "" : qsTr("Quit")
        },
        {
            button: HintBar.Accept,
            label: accept()
        }
    ]

    Column {
        anchors.centerIn: parent
        width: 1000 * root.unit
        visible: root.none
        spacing: root.metrics.space3

        UiText {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            metrics: root.metrics
            textStyle: UiText.Title
            text: {
                if (root.view.lent)
                    return root.view.isRead ? qsTr("No game with Pokémon yet") : qsTr("Your games could not be read");
                if (!root.view.isRead)
                    //: %1 is a folder.
                    return qsTr("The folder %1 could not be read").arg(root.view.folder);
                //: %1 is a folder.
                return qsTr("No save in the folder %1").arg(root.view.folder);
            }
        }

        UiText {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            visible: root.view.isRead
            wrapMode: Text.Wrap
            metrics: root.metrics
            color: Tokens.textSecondary
            text: {
                if (root.view.lent)
                    return qsTr("Choose your games in the options of Hearth Boxes on your console, among those that you have already saved in. They are here the next time you open it.");
                return qsTr("The files that your games save to are looked for there and in the folders inside it.");
            }
        }
    }

    // Room for the ring of the first row.
    GridView {
        id: tiles

        readonly property real gap: 40 * root.unit
        readonly property real reach: 12 * root.unit

        x: root.metrics.marginX - reach
        y: root.metrics.contentTop - reach
        width: 3 * cellWidth + reach
        height: 860 * root.unit
        topMargin: reach
        leftMargin: reach
        clip: true
        interactive: false
        cellWidth: 300 * root.unit + gap
        cellHeight: 220 * root.unit + gap
        model: root.found.length
        currentIndex: root.view.focus
        highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

        delegate: Item {
            id: place

            required property int index
            readonly property var save: root.found[index] ?? {}
            readonly property bool focused: index === root.view.focus

            width: tiles.cellWidth
            height: tiles.cellHeight

            Rectangle {
                id: tile

                width: parent.width - tiles.gap
                height: parent.height - tiles.gap
                radius: root.metrics.radiusLarge
                color: place.focused ? Greys.cell : Greys.panel
                transform: Lift {
                    target: tile
                    focused: place.focused
                }

                Column {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.margins: root.metrics.space4
                    spacing: root.metrics.space1

                    UiText {
                        width: parent.width
                        metrics: root.metrics
                        textStyle: UiText.Heading
                        wrapMode: Text.Wrap
                        maximumLineCount: 2
                        elide: Text.ElideRight
                        text: Words.game(place.save.game ?? "")
                    }

                    UiText {
                        width: parent.width
                        metrics: root.metrics
                        textStyle: UiText.Caption
                        color: Tokens.textSecondary
                        elide: Text.ElideRight
                        text: place.save.damaged ? qsTr("Damaged") : place.save.trainer ?? ""
                    }
                }

                FocusRing {
                    visible: place.focused
                    metrics: root.metrics
                    targetRadius: tile.radius
                }
            }
        }
    }

    Rectangle {
        x: 1140 * root.unit
        y: root.metrics.contentTop
        width: 716 * root.unit
        height: details.height + 2 * root.metrics.space5
        visible: root.one !== null
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Column {
            id: details

            x: root.metrics.space5
            y: root.metrics.space5
            width: parent.width - 2 * x
            spacing: root.metrics.space3

            UiText {
                width: parent.width
                metrics: root.metrics
                textStyle: UiText.Heading
                wrapMode: Text.Wrap
                text: Words.game(root.one?.game ?? "")
            }

            Repeater {
                model: root.one ? [[qsTr("Player"), root.one.trainer], [qsTr("Play time"), Words.played(root.one.minutes)], [qsTr("Seen in the Pokédex"), root.one.seen], [qsTr("Pokémon in the boxes"), root.one.creatures], [qsTr("Free places"), root.one.free], [qsTr("Saved"), root.one.modified ? Words.day(root.one.modified) : ""], [qsTr("File"), root.one.file]].filter(line => line[1] !== "") : []

                delegate: Fact {
                    required property var modelData

                    width: details.width
                    metrics: root.metrics
                    name: modelData[0]
                    value: modelData[1]
                }
            }

            UiText {
                width: parent.width
                visible: root.one?.damaged ?? false
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textSecondary
                wrapMode: Text.Wrap
                text: qsTr("This save is damaged. You can look at it, but nothing can go in or out.")
            }
        }
    }
}
