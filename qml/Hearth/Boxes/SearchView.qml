pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// Every creature of the boxes, sorted and filtered.
Screen {
    id: root

    readonly property var view: desk.search
    readonly property bool sorting: view.row >= 0

    function name(row: string): string {
        switch (row) {
        case "by":
            return qsTr("By");
        case "order":
            return qsTr("Order");
        case "passage":
            return qsTr("Can go to");
        case "origin":
            return qsTr("Comes from");
        case "type":
            return qsTr("Type");
        case "check":
            return qsTr("Check");
        default:
            return qsTr("Shiny");
        }
    }

    function value(row: string, value: string): string {
        switch (row) {
        case "by":
            return Words.sorting(value);
        case "order":
            return Words.order(value);
        case "passage":
        case "origin":
            return value ? Words.game(value) : qsTr("Any");
        case "type":
            return value ? Words.type(value) : qsTr("Any");
        case "check":
            return value === "possible" ? qsTr("Possible") : value === "other" ? qsTr("To look at") : qsTr("Any");
        default:
            return value ? qsTr("Only") : qsTr("Any");
        }
    }

    title: qsTr("Search")
    busy: view.trying
    hints: [
        {
            button: HintBar.LeftRight,
            label: sorting ? qsTr("Change") : ""
        },
        {
            button: HintBar.Menu,
            label: desk.choices.length > 0 ? qsTr("Options") : ""
        },
        {
            button: HintBar.Action,
            label: sorting ? "" : qsTr("Sort and filter")
        },
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: sorting || view.count === 0 ? "" : qsTr("Go to its box")
        }
    ]

    Rectangle {
        x: 64 * root.unit
        y: 112 * root.unit
        width: 1160 * root.unit
        height: 690 * root.unit
        radius: root.metrics.radiusLarge
        color: root.sorting ? Greys.restingPanel : Greys.panel

        UiText {
            x: 24 * root.unit
            height: 72 * root.unit
            verticalAlignment: Text.AlignVCenter
            metrics: root.metrics
            visible: !root.view.trying
            color: root.sorting ? Tokens.textSecondary : Tokens.textPrimary
            //: %1 is how many are found, %2 how many there are.
            text: qsTr("%1 of %2 Pokémon").arg(root.view.count).arg(root.view.total)
        }

        UiText {
            anchors.centerIn: parent
            visible: root.view.count === 0 && !root.view.trying
            metrics: root.metrics
            color: Tokens.textSecondary
            text: qsTr("No Pokémon matches")
        }

        GridView {
            id: cells

            x: 24 * root.unit
            y: 72 * root.unit
            width: root.view.columns * cellWidth
            height: 5 * cellHeight
            clip: true
            interactive: false
            cellWidth: 140 * root.unit
            cellHeight: 120 * root.unit
            model: root.view.count
            currentIndex: root.view.focus
            highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase

            delegate: Item {
                id: place

                required property int index

                width: cells.cellWidth
                height: cells.cellHeight

                SlotCell {
                    metrics: root.metrics
                    slot: root.view.around[place.index - root.view.first] ?? {}
                    focused: !root.sorting && place.index === root.view.focus
                    active: !root.sorting
                }
            }
        }

        // Over the others, and not cut at the edge.
        Item {
            x: cells.x + root.view.focus % root.view.columns * cells.cellWidth
            y: cells.y + Math.floor(root.view.focus / root.view.columns) * cells.cellHeight - cells.contentY
            width: 132 * root.unit
            height: 114 * root.unit
            visible: !root.sorting && root.view.count > 0

            Ring {
                metrics: root.metrics
                around: root.metrics.radiusMedium
            }

            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                y: parent.height - 10 * root.unit
                metrics: root.metrics
                text: Words.name(root.view.about)
            }
        }
    }

    Column {
        x: 1240 * root.unit
        y: 112 * root.unit
        width: 644 * root.unit

        Repeater {
            model: root.view.rows.length

            delegate: Column {
                id: line

                required property int index
                readonly property var row: root.view.rows[index]

                width: parent.width

                UiText {
                    x: root.metrics.rowPadding
                    height: root.metrics.labelLine + (line.index === 0 ? 0 : root.metrics.space4) + root.metrics.space1
                    verticalAlignment: Text.AlignBottom
                    visible: line.row.part !== undefined
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    text: line.row.part === "sort" ? qsTr("Sort") : qsTr("Filter")
                }

                RowFrame {
                    id: frame

                    width: parent.width
                    metrics: root.metrics
                    focused: line.index === root.view.row

                    UiText {
                        id: label

                        x: frame.contentX
                        anchors.verticalCenter: parent.verticalCenter
                        metrics: root.metrics
                        text: root.name(line.row.name)
                    }

                    Row {
                        id: choice

                        anchors.right: parent.right
                        anchors.rightMargin: root.metrics.rowPadding
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: root.metrics.space2

                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: frame.focused
                            name: "caret-left"
                            size: root.metrics.chevronSize
                            color: Tokens.textPrimary
                        }

                        UiText {
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(implicitWidth, frame.width - label.width - 2 * frame.contentX - 3 * root.metrics.space2 - 2 * root.metrics.chevronSize)
                            elide: Text.ElideRight
                            metrics: root.metrics
                            color: line.row.value ? Tokens.textPrimary : Tokens.textSecondary
                            text: root.value(line.row.name, line.row.value)
                        }

                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: frame.focused
                            name: "caret-right"
                            size: root.metrics.chevronSize
                            color: Tokens.textPrimary
                        }
                    }
                }
            }
        }
    }

    Rectangle {
        x: 64 * root.unit
        y: 818 * root.unit
        width: 1792 * root.unit
        height: 154 * root.unit
        visible: root.view.about !== undefined
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Loader {
            anchors.fill: parent
            active: root.view.about !== undefined
            sourceComponent: About {
                metrics: root.metrics
                creature: root.view.about
                place: Words.whichBox(root.view.within)
            }
        }
    }
}
