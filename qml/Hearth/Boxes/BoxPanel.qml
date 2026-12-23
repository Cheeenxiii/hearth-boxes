pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design

// A box: its banner, with the focus or not, and its slots.
Rectangle {
    id: root

    required property Metrics metrics
    required property int buttonLabels
    // What `View::side` describes, and `View::boxes`.
    required property var box
    required property var cursor
    // It has the cursor.
    required property bool active

    readonly property real unit: metrics.unit
    readonly property var slots: box.slots
    readonly property var carried: active ? cursor.carried ?? [] : []
    readonly property bool bannerFocused: active && cursor.banner
    readonly property bool slotsFocused: active && !cursor.banner
    readonly property bool single: cursor.frame.rows === 1 && cursor.frame.columns === 1
    readonly property int focusedSlot: slotsFocused && single ? cursor.frame.row * 6 + cursor.frame.column : -1
    // The slots under what is carried.
    readonly property var under: slotsFocused ? carried.map(one => (cursor.frame.row + one.at.row) * 6 + cursor.frame.column + one.at.column) : []
    readonly property bool turns: (box.boxes ?? 0) > 1

    width: 880 * unit
    height: 690 * unit
    radius: metrics.radiusLarge
    color: active ? Greys.panel : Greys.restingPanel

    component Turn: Icon {
        anchors.verticalCenter: parent.verticalCenter
        visible: root.turns
        size: root.metrics.chevronSize
        color: root.active ? Tokens.textPrimary : Tokens.textSecondary
    }

    component Shoulder: ControllerGlyph {
        anchors.verticalCenter: parent.verticalCenter
        visible: root.active && root.turns
        buttonLabels: root.buttonLabels
        size: root.metrics.glyphSize
        color: Tokens.textPrimary
    }

    Item {
        x: 24 * root.unit
        width: parent.width - 2 * x
        height: 72 * root.unit

        Shoulder {
            id: previous

            place: Controller.L1Button
        }

        Turn {
            anchors.right: banner.left
            anchors.rightMargin: root.metrics.space2
            name: "caret-left"
        }

        Rectangle {
            id: banner

            // As wide whether the panel has the cursor or not.
            anchors.fill: parent
            anchors.leftMargin: 100 * root.unit
            anchors.rightMargin: 100 * root.unit
            anchors.topMargin: 11 * root.unit
            anchors.bottomMargin: 11 * root.unit
            radius: height / 2
            color: root.bannerFocused ? Greys.focused : Qt.rgba(1, 1, 1, root.active ? 0.09 : 0.05)

            UiText {
                id: name

                anchors.left: parent.left
                anchors.leftMargin: 24 * root.unit
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, parent.width - held.width - 72 * root.unit)
                metrics: root.metrics
                elide: Text.ElideRight
                color: root.active ? Tokens.textPrimary : Tokens.textSecondary
                text: root.box.index === undefined ? "" : Words.whichBox(root.box)
            }

            UiText {
                id: held

                anchors.right: parent.right
                anchors.rightMargin: 24 * root.unit
                anchors.verticalCenter: parent.verticalCenter
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textSecondary
                //: %1 is how many places of a box are taken, %2 how many there are.
                text: qsTr("%1 of %2").arg(root.box.held ?? 0).arg(root.slots.length)
            }

            Ring {
                visible: root.bannerFocused
                metrics: root.metrics
                around: banner.radius
            }
        }

        Turn {
            anchors.left: banner.right
            anchors.leftMargin: root.metrics.space2
            name: "caret-right"
        }

        Shoulder {
            anchors.right: parent.right
            place: Controller.R1Button
        }
    }

    Item {
        id: grid

        readonly property real stepX: 140 * root.unit
        readonly property real stepY: 120 * root.unit
        readonly property real cellWidth: 132 * root.unit
        readonly property real cellHeight: 114 * root.unit

        x: 24 * root.unit
        y: 72 * root.unit

        Repeater {
            model: root.slots.length

            delegate: Rectangle {
                id: cell

                required property int index
                readonly property var slot: root.slots[index] ?? {}
                readonly property bool focused: index === root.focusedSlot

                x: index % 6 * grid.stepX
                y: Math.floor(index / 6) * grid.stepY
                width: grid.cellWidth
                height: grid.cellHeight
                radius: root.metrics.radiusMedium
                color: {
                    if (focused)
                        return Greys.focused;
                    if (slot.held)
                        return root.active ? Greys.cell : Greys.restingCell;
                    return root.active ? Greys.empty : Greys.restingEmpty;
                }

                Picture {
                    anchors.centerIn: parent
                    width: 104 * root.unit
                    height: width
                    visible: cell.slot.held ?? false
                    opacity: {
                        if (cell.slot.away || root.under.includes(cell.index))
                            return Greys.takenPicture;
                        return root.active ? 1 : Greys.restingPicture;
                    }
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

                // The player has something to decide about it.
                Mark {
                    visible: cell.slot.twin ?? false
                    metrics: root.metrics
                    name: "warning"
                }
            }
        }

        Item {
            x: root.cursor.frame.column * grid.stepX
            y: root.cursor.frame.row * grid.stepY
            width: root.cursor.frame.columns * grid.stepX - 8 * root.unit
            height: root.cursor.frame.rows * grid.stepY - 6 * root.unit
            visible: root.slotsFocused

            Repeater {
                model: root.carried.length

                delegate: Item {
                    id: moving

                    required property int index
                    readonly property var creature: root.carried[index] ?? null

                    x: (creature?.at.column ?? 0) * grid.stepX
                    y: (creature?.at.row ?? 0) * grid.stepY
                    width: grid.cellWidth
                    height: grid.cellHeight

                    Picture {
                        anchors.centerIn: parent
                        width: 104 * root.unit
                        height: width
                        opacity: moving.creature?.refusal ? 0.4 : 1
                        metrics: root.metrics
                        creature: moving.creature
                    }

                    Mark {
                        visible: moving.creature?.refusal !== undefined
                        metrics: root.metrics
                        name: "prohibit"
                    }
                }
            }

            Ring {
                metrics: root.metrics
                around: root.metrics.radiusMedium
            }

            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                y: parent.height - 10 * root.unit
                visible: root.single && text !== ""
                metrics: root.metrics
                text: root.carried.length === 1 ? Words.name(root.carried[0]) : Words.name(root.slots[root.focusedSlot]?.held ? root.slots[root.focusedSlot] : null)
            }

            Label {
                x: parent.width - width / 2
                y: -height / 2
                visible: root.carried.length > 1
                metrics: root.metrics
                text: root.carried.length
            }
        }
    }
}
