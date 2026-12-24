pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// Every box of the player, or of a game, and what the one with the focus holds.
Screen {
    id: root

    readonly property var view: desk.all
    readonly property var boxes: view.boxes
    readonly property var one: boxes[view.focus] ?? null
    readonly property string game: one?.game ?? ""

    title: {
        if (game !== "")
            //: %1 is a game.
            return qsTr("Boxes of %1").arg(Words.game(game));
        return qsTr("Your boxes");
    }
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: view.searching ? qsTr("Search") : qsTr("Open")
        }
    ]

    RowFrame {
        id: search

        x: root.metrics.marginX - root.metrics.rowPadding
        y: root.metrics.contentTop
        width: 3 * tiles.cellWidth - tiles.gap + 2 * root.metrics.rowPadding
        metrics: root.metrics
        leadingWidth: metrics.iconRow
        focused: root.view.searching

        BoxIcon {
            x: root.metrics.rowPadding
            anchors.verticalCenter: parent.verticalCenter
            name: "magnifying-glass"
            size: root.metrics.iconRow
            color: Tokens.textPrimary
        }

        UiText {
            x: search.contentX
            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
            text: qsTr("Search all the boxes")
        }
    }

    // Room for the ring of the first row.
    GridView {
        id: tiles

        readonly property real gap: 16 * root.unit
        readonly property real reach: 12 * root.unit

        x: root.metrics.marginX - reach
        y: search.y + search.height + root.metrics.space3 - reach
        width: 3 * cellWidth + reach
        height: root.metrics.contentTop + 860 * root.unit - y
        topMargin: reach
        leftMargin: reach
        clip: true
        interactive: false
        cellWidth: 380 * root.unit
        cellHeight: 136 * root.unit
        model: root.boxes.length
        currentIndex: root.view.focus
        highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

        delegate: Item {
            id: place

            required property int index
            readonly property var box: root.boxes[index] ?? null
            readonly property bool focused: !root.view.searching && index === root.view.focus

            width: tiles.cellWidth
            height: tiles.cellHeight

            Rectangle {
                id: tile

                width: parent.width - tiles.gap
                height: parent.height - tiles.gap
                radius: root.metrics.radiusMedium
                color: place.focused ? Greys.cell : Greys.panel

                Column {
                    x: root.metrics.space4
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 2 * x

                    UiText {
                        width: parent.width
                        elide: Text.ElideRight
                        metrics: root.metrics
                        text: place.box ? Words.box(place.box) : ""
                    }

                    UiText {
                        metrics: root.metrics
                        textStyle: UiText.Label
                        color: Tokens.textSecondary
                        text: {
                            if (!place.box?.held)
                                return qsTr("Empty");
                            //: %1 is how many places of a box are taken, %2 how many there are.
                            return qsTr("%1 of %2").arg(place.box.held).arg(place.box.size);
                        }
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
        x: 1240 * root.unit
        y: root.metrics.contentTop
        width: 616 * root.unit
        height: preview.y + preview.height + root.metrics.space5
        radius: root.metrics.radiusLarge
        color: Greys.panel

        UiText {
            id: name

            x: root.metrics.space5
            y: root.metrics.space5
            width: parent.width - 2 * x
            elide: Text.ElideRight
            metrics: root.metrics
            textStyle: UiText.Heading
            text: root.one ? Words.box(root.one) : ""
        }

        Grid {
            id: preview

            readonly property real tile: (name.width - 5 * spacing) / 6

            x: root.metrics.space5
            anchors.top: name.bottom
            anchors.topMargin: root.metrics.space4
            columns: 6
            spacing: root.metrics.space1

            Repeater {
                model: root.view.slots.length

                delegate: Rectangle {
                    id: cell

                    required property int index
                    readonly property var slot: root.view.slots[index] ?? {}

                    width: preview.tile
                    height: width
                    radius: root.metrics.radiusMedium
                    color: slot.held ? Greys.cell : Greys.empty

                    Picture {
                        anchors.fill: parent
                        anchors.margins: 4 * root.unit
                        visible: cell.slot.held ?? false
                        opacity: cell.slot.away ? Greys.takenPicture : 1
                        metrics: root.metrics
                        creature: cell.slot.held ? cell.slot : null
                    }

                    BoxIcon {
                        anchors.centerIn: parent
                        visible: cell.slot.unreadable ?? false
                        name: "prohibit"
                        size: root.metrics.iconSize
                        color: Tokens.textTertiary
                    }
                }
            }
        }
    }
}
