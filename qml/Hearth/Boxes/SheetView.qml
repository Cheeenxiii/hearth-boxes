pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// All about a creature, on one page.
Screen {
    id: root

    readonly property var one: desk.sheet
    readonly property bool egg: one.egg ?? false
    readonly property var stats: egg ? [] : one.stats ?? []

    function gender(name: string): string {
        return name === "male" ? qsTr("Male") : name === "female" ? qsTr("Female") : "";
    }

    title: Words.name(one)
    subtitle: egg || one.number === undefined ? "" : one.name === one.species ? Words.level(one) : [one.species, Words.level(one)].join(", ")
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: qsTr("See the check")
        }
    ]

    Row {
        anchors.right: parent.right
        anchors.rightMargin: root.metrics.marginX
        y: root.metrics.marginTop + (root.metrics.titleLine - height) / 2
        visible: root.one.total > 1
        spacing: root.metrics.space3

        ControllerGlyph {
            place: Controller.L1Button
            buttonLabels: root.desk.buttonLabels
            size: root.metrics.glyphSize
            color: Tokens.textPrimary
        }

        UiText {
            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
            textStyle: UiText.Label
            color: Tokens.textSecondary
            //: %1 is the place of a creature among those that are shown, %2 how many there are.
            text: qsTr("%1 of %2").arg((root.one.index ?? 0) + 1).arg(root.one.total ?? 0)
        }

        ControllerGlyph {
            place: Controller.R1Button
            buttonLabels: root.desk.buttonLabels
            size: root.metrics.glyphSize
            color: Tokens.textPrimary
        }
    }

    component Heading: UiText {
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        bottomPadding: root.metrics.space2
    }

    Rectangle {
        x: 64 * root.unit
        y: 132 * root.unit
        width: 520 * root.unit
        height: 836 * root.unit
        radius: root.metrics.radiusLarge
        color: Greys.panel

        Picture {
            id: picture

            anchors.horizontalCenter: parent.horizontalCenter
            y: root.metrics.space5
            width: 384 * root.unit
            height: width
            metrics: root.metrics
            creature: root.one
        }

        Row {
            id: tags

            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: picture.bottom
            anchors.topMargin: root.metrics.space3
            spacing: root.metrics.space3

            Repeater {
                model: root.egg ? [] : [...(root.one.types ?? []).map(type => Words.type(type)), root.one.shiny ? qsTr("Shiny") : "", root.one.edited ? qsTr("Changed") : ""].filter(tag => tag !== "")

                delegate: Tag {
                    required property string modelData

                    metrics: root.metrics
                    text: modelData
                }
            }
        }

        Column {
            x: root.metrics.space5
            anchors.top: tags.bottom
            anchors.topMargin: root.metrics.space4
            width: parent.width - 2 * x
            spacing: root.metrics.space2

            Repeater {
                model: [[qsTr("Trainer"), root.egg ? "" : root.one.trainer], [qsTr("Sex"), root.egg ? "" : root.gender(root.one.gender ?? "")], [qsTr("Nature"), root.egg ? "" : root.one.nature], [qsTr("Ability"), root.egg ? "" : root.one.ability], [qsTr("Item"), root.one.item]].filter(line => line[1])

                delegate: Fact {
                    required property var modelData

                    width: parent.width
                    metrics: root.metrics
                    name: modelData[0]
                    value: modelData[1]
                }
            }
        }
    }

    Column {
        x: 648 * root.unit
        y: 132 * root.unit
        width: 560 * root.unit
        visible: !root.egg

        Heading {
            text: qsTr("Moves")
        }

        Repeater {
            model: root.one.moves ?? []

            delegate: Item {
                id: move

                required property int index
                required property string modelData

                width: parent.width
                height: 60 * root.unit

                UiText {
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    text: move.modelData
                }

                Tag {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    text: Words.type(root.one.moveTypes?.[move.index] ?? "")
                }
            }
        }

        Repeater {
            model: root.one.elsewhere ?? []

            delegate: Column {
                id: visit

                required property var modelData

                width: parent.width
                topPadding: root.metrics.space4

                UiText {
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    //: %1 is a game.
                    text: visit.modelData.game ? qsTr("In %1").arg(Words.game(visit.modelData.game)) : qsTr("In your boxes")
                }

                UiText {
                    width: parent.width
                    wrapMode: Text.Wrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                    metrics: root.metrics
                    textStyle: UiText.Label
                    text: visit.modelData.moves.join(", ")
                }
            }
        }

        UiText {
            topPadding: root.metrics.space4
            visible: root.one.more > 0
            metrics: root.metrics
            textStyle: UiText.Label
            color: Tokens.textSecondary
            text: qsTr("And in %n other game(s)", "", root.one.more ?? 0)
        }
    }

    Column {
        x: 1272 * root.unit
        y: 132 * root.unit
        width: 584 * root.unit

        Heading {
            visible: root.stats.length > 0
            text: qsTr("Stats")
        }

        Repeater {
            model: root.stats.length

            delegate: Item {
                id: stat

                required property int index
                readonly property int value: root.stats[index] ?? 0

                width: parent.width
                height: 54 * root.unit

                UiText {
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    text: Words.stats[stat.index]
                }

                Rectangle {
                    id: whole

                    x: 180 * root.unit
                    anchors.verticalCenter: parent.verticalCenter
                    width: 310 * root.unit
                    height: 12 * root.unit
                    radius: height / 2
                    color: Tokens.stroke

                    // Beside the best of them.
                    Rectangle {
                        width: parent.width * stat.value / Math.max(1, ...root.stats)
                        height: parent.height
                        radius: parent.radius
                        color: Tokens.textPrimary
                    }
                }

                UiText {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    metrics: root.metrics
                    textStyle: UiText.Label
                    text: stat.value
                }
            }
        }

        Heading {
            topPadding: root.stats.length > 0 ? root.metrics.space5 : 0
            visible: journey.count > 0
            text: qsTr("Its journey")
        }

        Repeater {
            id: journey

            model: {
                const met = root.one.metPlace;
                return [[qsTr("Comes from"), Words.game(root.one.origin ?? "")], [qsTr("Met at"), met], [qsTr("Level then"), met && root.one.metLevel > 0 ? root.one.metLevel : ""]].filter(line => line[1]);
            }

            delegate: Fact {
                required property var modelData

                width: parent.width
                height: 52 * root.unit
                metrics: root.metrics
                name: modelData[0]
                value: modelData[1]
            }
        }

        Item {
            width: 1
            height: root.metrics.space4
        }

        RowFrame {
            id: check

            x: -root.metrics.rowPadding
            width: parent.width + 2 * root.metrics.rowPadding
            metrics: root.metrics
            icon: root.one.truth === "possible" ? "check" : root.one.truth === "impossible" ? "warning" : "info"
            focused: true

            UiText {
                x: check.contentX
                anchors.verticalCenter: parent.verticalCenter
                width: chevron.x - x - root.metrics.space2
                elide: Text.ElideRight
                metrics: root.metrics
                text: Words.truth(root.one.truth ?? "")
            }

            Icon {
                id: chevron

                anchors.right: parent.right
                anchors.rightMargin: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter
                name: "caret-right"
                size: root.metrics.chevronSize
                color: Tokens.textPrimary
            }
        }
    }
}
