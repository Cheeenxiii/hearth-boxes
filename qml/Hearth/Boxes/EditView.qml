pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// What the player changes on a creature, though no game lets them.
Screen {
    id: root

    readonly property var view: desk.editor
    readonly property var line: view.lines[view.line] ?? null
    // The lines where left and right change something.
    readonly property list<string> turning: ["nature", "ability", "gene"]

    function label(line: var): string {
        switch (line.name) {
        case "shiny":
            return qsTr("Shiny");
        case "nature":
            return qsTr("Nature");
        case "ability":
            return qsTr("Ability");
        case "moves":
            return qsTr("Moves");
        case "gene":
            return view.oneSpecial && line.gene === 3 ? qsTr("Special") : Words.stats[line.gene];
        default:
            return qsTr("Give it back what it had");
        }
    }

    // What the accept button does on a line.
    function accepts(name: string): string {
        switch (name) {
        case "shiny":
            return qsTr("Change");
        case "moves":
        case "restore":
            return qsTr("Select");
        default:
            return "";
        }
    }

    //: %1 is a creature.
    title: qsTr("Change %1").arg(Words.name(view))
    subtitle: view.edited ? qsTr("Changed") : ""
    hints: [
        {
            button: HintBar.LeftRight,
            label: turning.includes(line?.name) ? qsTr("Change") : ""
        },
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: root.accepts(line?.name)
        }
    ]

    Shoulders {
        desk: root.desk
        metrics: root.metrics
        visible: root.line?.name === "gene"
        text: qsTr("Lowest, highest")
    }

    Rectangle {
        x: root.metrics.marginX
        y: root.metrics.contentTop
        width: 520 * root.unit
        height: 836 * root.unit
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Picture {
            id: picture

            anchors.horizontalCenter: parent.horizontalCenter
            y: 32 * root.unit
            width: 384 * root.unit
            height: width
            metrics: root.metrics
            creature: root.view
        }

        UiText {
            id: level

            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: picture.bottom
            anchors.topMargin: root.metrics.space3
            metrics: root.metrics
            textStyle: UiText.Label
            color: Tokens.textSecondary
            text: root.view.level ? Words.level(root.view) : ""
        }

        Icon {
            id: sign

            x: root.metrics.space5
            anchors.top: level.bottom
            anchors.topMargin: root.metrics.space5
            visible: root.view.truth === "impossible"
            name: "warning"
            size: root.metrics.iconRow
            color: Tokens.warning
        }

        UiText {
            x: sign.visible ? sign.x + sign.width + root.metrics.iconGap : root.metrics.space5
            anchors.top: sign.top
            width: parent.width - x - root.metrics.space5
            wrapMode: Text.Wrap
            metrics: root.metrics
            textStyle: UiText.Label
            color: Tokens.textSecondary
            text: {
                switch (root.view.truth) {
                case "impossible":
                    return qsTr("It could not exist like this in a real game. You can keep it.");
                case "unsure":
                    return qsTr("Nothing here can tell whether a real game gave it.");
                default:
                    return qsTr("It could exist like this in a real game.");
                }
            }
        }
    }

    Column {
        x: 620 * root.unit
        y: root.metrics.contentTop - root.metrics.space3
        width: 1236 * root.unit

        Repeater {
            model: root.view.lines.length

            delegate: RowFrame {
                id: row

                required property int index
                readonly property var line: root.view.lines[index] ?? {}
                readonly property bool turns: focused && root.turning.includes(line.name)

                width: parent.width
                height: 76 * root.unit
                metrics: root.metrics
                focused: index === root.view.line && !root.covered

                UiText {
                    id: label

                    x: root.metrics.rowPadding
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    text: root.label(row.line)
                }

                Rectangle {
                    id: bar

                    x: 420 * root.unit
                    anchors.verticalCenter: parent.verticalCenter
                    visible: row.line.name === "gene"
                    width: 540 * root.unit
                    height: 10 * root.unit
                    radius: height / 2
                    color: Tokens.stroke

                    Rectangle {
                        width: parent.width * (row.line.amount ?? 0) / (row.line.most ?? 1)
                        height: parent.height
                        radius: height / 2
                        color: Tokens.textPrimary
                    }
                }

                Toggle {
                    anchors.right: parent.right
                    anchors.rightMargin: root.metrics.rowPadding
                    anchors.verticalCenter: parent.verticalCenter
                    visible: row.line.name === "shiny"
                    metrics: root.metrics
                    on: row.line.on ?? false
                }

                Icon {
                    id: after

                    anchors.right: parent.right
                    anchors.rightMargin: root.metrics.rowPadding
                    anchors.verticalCenter: parent.verticalCenter
                    visible: row.turns
                    name: "caret-right"
                    size: root.metrics.iconRow
                    color: Tokens.textPrimary
                }

                UiText {
                    id: value

                    anchors.right: row.turns ? after.left : parent.right
                    anchors.rightMargin: row.turns ? root.metrics.space3 : root.metrics.rowPadding
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, 800 * root.unit)
                    elide: Text.ElideRight
                    metrics: root.metrics
                    color: row.focused ? Tokens.textPrimary : Tokens.textSecondary
                    text: row.line.name === "gene" ? row.line.amount : row.line.value ?? ""
                }

                Icon {
                    anchors.right: value.left
                    anchors.rightMargin: root.metrics.space3
                    anchors.verticalCenter: parent.verticalCenter
                    visible: row.turns
                    name: "caret-left"
                    size: root.metrics.iconRow
                    color: Tokens.textPrimary
                }
            }
        }
    }
}
