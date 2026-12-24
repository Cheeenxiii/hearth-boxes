pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// Sorts a box, or all of them, and shows what it gives before.
Screen {
    id: root

    readonly property var view: desk.sorter
    readonly property bool all: view.total !== undefined
    readonly property bool onButton: view.line === view.rows.length

    function name(row: string): string {
        switch (row) {
        case "what":
            return qsTr("What");
        case "by":
            return qsTr("By");
        case "named":
            return qsTr("Boxes with a name");
        default:
            return qsTr("Order");
        }
    }

    function value(row: string, value: string): string {
        switch (row) {
        case "what":
            return value === "all" ? qsTr("All the boxes") : qsTr("This box");
        case "by":
            return Words.sorting(value);
        case "named":
            return value === "sorted" ? qsTr("Sort them too") : qsTr("Leave them");
        default:
            return Words.order(value);
        }
    }

    title: qsTr("Sort")
    subtitle: view.within ? all && view.within.game ? Words.game(view.within.game) : all ? qsTr("Your boxes") : Words.whichBox(view.within) : ""
    action: view.now ? qsTr("See it sorted") : qsTr("See it as it is now")
    hints: [
        {
            button: HintBar.LeftRight,
            label: onButton ? "" : qsTr("Change")
        },
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: onButton && view.moving > 0 ? qsTr("Sort") : ""
        }
    ]

    Column {
        id: rows

        x: 36 * root.unit
        y: root.metrics.contentTop
        width: 880 * root.unit

        Repeater {
            model: root.view.rows.length

            delegate: ChoiceRow {
                required property int index
                readonly property var row: root.view.rows[index]

                width: parent.width
                metrics: root.metrics
                focused: index === root.view.line && !root.covered
                name: root.name(row.name)
                value: root.value(row.name, row.value)
            }
        }
    }

    PillButton {
        x: root.metrics.marginX
        anchors.top: rows.bottom
        anchors.topMargin: root.metrics.space5
        width: 360 * root.unit
        metrics: root.metrics
        focused: root.onButton && !root.covered
        held: root.view.moving === 0
        text: qsTr("Sort")
    }

    Rectangle {
        x: 976 * root.unit
        y: 112 * root.unit
        width: 880 * root.unit
        height: 690 * root.unit
        radius: root.metrics.radiusLarge
        color: Greys.panel

        UiText {
            x: 24 * root.unit
            height: 72 * root.unit
            verticalAlignment: Text.AlignVCenter
            metrics: root.metrics
            text: root.view.now ? qsTr("Now") : qsTr("Once sorted")
        }

        Row {
            anchors.right: parent.right
            anchors.rightMargin: 24 * root.unit
            height: 72 * root.unit
            spacing: root.metrics.space3

            component Shoulder: ControllerGlyph {
                anchors.verticalCenter: parent.verticalCenter
                visible: root.all && root.view.total > root.view.boxes.length
                buttonLabels: root.desk.buttonLabels
                size: root.metrics.glyphSize
                color: Tokens.textPrimary
            }

            Shoulder {
                place: Controller.L1Button
            }

            UiText {
                anchors.verticalCenter: parent.verticalCenter
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textSecondary
                text: {
                    const boxes = root.view.boxes;
                    if (root.all && root.view.total > boxes.length && boxes.length > 0)
                        //: %1 and %2 are the numbers of the first and the last box that are shown, %3 how many there are.
                        return qsTr("Boxes %1 to %2 of %3").arg(boxes[0].index + 1).arg(boxes[boxes.length - 1].index + 1).arg(root.view.total);
                    return qsTr("%n Pokémon", "", root.view.count ?? 0);
                }
            }

            Shoulder {
                place: Controller.R1Button
            }
        }

        Grid {
            x: 24 * root.unit
            y: 72 * root.unit
            columns: 6
            columnSpacing: 8 * root.unit
            rowSpacing: 6 * root.unit

            Repeater {
                model: root.view.slots.length

                delegate: SlotCell {
                    required property int index

                    metrics: root.metrics
                    slot: root.view.slots[index] ?? {}
                    focused: false
                    active: true
                }
            }
        }

        Grid {
            x: 24 * root.unit
            y: 72 * root.unit
            columns: 3
            spacing: 14 * root.unit

            Repeater {
                model: root.view.boxes.length

                delegate: Rectangle {
                    id: tile

                    required property int index
                    readonly property var box: root.view.boxes[index] ?? null

                    width: 268 * root.unit
                    height: 186 * root.unit
                    radius: root.metrics.radiusMedium
                    color: box?.kept ? Greys.empty : Greys.cell

                    UiText {
                        id: name

                        x: root.metrics.space4
                        y: root.metrics.space3
                        width: parent.width - 2 * x
                        elide: Text.ElideRight
                        metrics: root.metrics
                        textStyle: UiText.Label
                        text: tile.box ? Words.box(tile.box) : ""
                    }

                    UiText {
                        x: name.x
                        anchors.top: name.bottom
                        metrics: root.metrics
                        textStyle: UiText.Caption
                        color: Tokens.textSecondary
                        text: tile.box?.kept ? qsTr("Stays as it is") : tile.box?.held ? qsTr("%n Pokémon", "", tile.box.held) : qsTr("Empty")
                    }

                    Row {
                        x: name.x
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: root.metrics.space3
                        spacing: root.metrics.space1
                        opacity: tile.box?.kept ? Greys.restingPicture : 1

                        Repeater {
                            model: tile.box?.first.length ?? 0

                            delegate: Picture {
                                required property int index

                                width: 72 * root.unit
                                height: width
                                metrics: root.metrics
                                creature: tile.box.first[index] ?? null
                            }
                        }
                    }
                }
            }
        }
    }

    Rectangle {
        x: root.metrics.marginX
        y: 818 * root.unit
        width: 1792 * root.unit
        height: 154 * root.unit
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Column {
            x: 32 * root.unit
            anchors.verticalCenter: parent.verticalCenter

            UiText {
                metrics: root.metrics
                text: {
                    if (root.view.moving > 0)
                        return qsTr("%n Pokémon change places", "", root.view.moving);
                    return root.view.count > 0 ? qsTr("They are in this order already") : qsTr("There is nothing to sort");
                }
            }

            UiText {
                visible: root.view.moving > 0 || root.all && root.view.kept > 0
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textSecondary
                text: {
                    if (!root.all)
                        return qsTr("None of them leaves the box.");
                    if (root.view.unreadable > 0)
                        return qsTr("%n box(es) can't be read whole and stay as they are.", "", root.view.unreadable);
                    if (root.view.kept > 0)
                        return qsTr("%n box(es) with a name stay as they are.", "", root.view.kept);
                    return qsTr("They follow each other from the first box, with no free place between them.");
                }
            }
        }
    }
}
