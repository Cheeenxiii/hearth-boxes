pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The changes are saved: who arrived where.
Screen {
    id: root

    readonly property var view: desk.done
    readonly property var moved: view.trips.filter(trip => !trip.left && !trip.change)
    // The names of the games, and then none for the boxes of the player.
    readonly property var places: [...new Set(moved.map(trip => trip.game ?? ""))].sort((a, b) => b.localeCompare(a))

    title: qsTr("The changes are saved")
    hints: [
        {
            button: HintBar.Accept,
            label: qsTr("Back to the boxes")
        }
    ]

    Row {
        id: cards

        x: root.metrics.marginX
        y: root.metrics.contentTop
        spacing: root.metrics.space5

        Repeater {
            model: root.places

            delegate: Rectangle {
                id: card

                required property string modelData
                readonly property var arrived: root.moved.filter(trip => (trip.game ?? "") === modelData)

                width: (1792 * root.unit - (root.places.length - 1) * cards.spacing) / root.places.length
                height: 600 * root.unit
                radius: root.metrics.radiusLarge
                color: Greys.panel

                UiText {
                    id: heading

                    x: root.metrics.space5
                    y: root.metrics.space5
                    width: parent.width - 2 * x
                    elide: Text.ElideRight
                    metrics: root.metrics
                    textStyle: UiText.Heading
                    //: %1 is a game.
                    text: card.modelData !== "" ? qsTr("In %1").arg(Words.game(card.modelData)) : qsTr("In your boxes")
                }

                Flow {
                    id: pictures

                    // As many as fit in three rows; the last place counts the others.
                    readonly property int columns: Math.floor((width + spacing) / (tile + spacing))
                    readonly property int room: 3 * columns
                    readonly property real tile: 132 * root.unit
                    readonly property int drawn: card.arrived.length > room ? room - 1 : card.arrived.length

                    x: root.metrics.space5
                    anchors.top: heading.bottom
                    anchors.topMargin: root.metrics.space4
                    width: parent.width - 2 * x
                    spacing: root.metrics.space2

                    Repeater {
                        model: Math.max(0, pictures.drawn)

                        delegate: Rectangle {
                            id: cell

                            required property int index

                            width: pictures.tile
                            height: width
                            radius: root.metrics.radiusMedium
                            color: Greys.cell

                            Picture {
                                anchors.centerIn: parent
                                width: 104 * root.unit
                                height: width
                                metrics: root.metrics
                                creature: card.arrived[cell.index] ?? null
                            }
                        }
                    }

                    UiText {
                        width: pictures.tile
                        height: width
                        visible: card.arrived.length > pictures.drawn
                        horizontalAlignment: Text.AlignHCenter
                        metrics: root.metrics
                        //: %1 is how many more there are.
                        text: qsTr("+%1").arg(card.arrived.length - pictures.drawn)
                    }
                }
            }
        }
    }

    Column {
        x: root.metrics.marginX
        y: root.places.length > 0 ? 756 * root.unit : root.metrics.contentTop
        width: 1792 * root.unit

        UiText {
            metrics: root.metrics
            color: Tokens.textSecondary
            text: qsTr("The saves from before are kept.")
        }

        UiText {
            width: parent.width
            visible: root.view.waiting.length > 0
            elide: Text.ElideRight
            metrics: root.metrics
            color: Tokens.textSecondary
            //: %1 is the names of files.
            text: qsTr("Will be written when they are back: %1").arg(root.view.waiting.join(", "))
        }
    }

    PillButton {
        x: root.metrics.marginX
        y: 868 * root.unit
        width: 440 * root.unit
        metrics: root.metrics
        focused: true
        text: qsTr("Back to the boxes")
    }
}
