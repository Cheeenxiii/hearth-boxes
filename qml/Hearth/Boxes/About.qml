pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// A creature in two lines and a half: who it is and where it can go, then what
// it is worth.
Item {
    id: root

    required property Metrics metrics
    // What `View::about` describes.
    required property var creature
    // Of the other side, where it could go.
    property string game
    property bool damaged: false
    // Where it is, told instead of where it can go.
    property string place

    readonly property real unit: metrics.unit
    readonly property var passage: creature.passage ?? null
    readonly property list<string> statNames: [qsTr("HP"), qsTr("Attack"), qsTr("Defense"), qsTr("Sp. Atk"), qsTr("Sp. Def"), qsTr("Speed")]
    // Each column of the second line: pairs of a name and a value.
    readonly property var facts: {
        if (creature.egg)
            return [];
        const known = [[qsTr("Nature"), creature.nature], [qsTr("Ability"), creature.ability]].filter(fact => fact[1]);
        const stats = creature.stats.map((value, index) => [statNames[index], value]);
        // The two attacks and the two defenses are side by side.
        return [known, ...[[0, 5], [1, 3], [2, 4]].map(pair => pair.map(index => stats[index]))].filter(column => column.length > 0);
    }

    function verdict(): string {
        if (place !== "")
            return place;
        if (damaged)
            return qsTr("This save is damaged: it stays there");
        if (creature.twin)
            return qsTr("It looks like one of yours");
        if (!passage)
            return "";
        if (passage.refusal)
            return Words.refusal(passage.refusal, Words.name(creature), game);
        const count = creature.moves.length;
        const known = count - passage.moves;
        // The game is next to it: what stays has to be read first.
        if (passage.moves > 0 && passage.item)
            //: %1 is how many of its moves go there.
            return qsTr("Can go there, with %1 of its %n move(s) and without its item", "", count).arg(known);
        if (passage.moves > 0)
            //: %1 is how many of its moves go there.
            return qsTr("Can go there, with %1 of its %n move(s)", "", count).arg(known);
        if (passage.item)
            return qsTr("Can go there, without its item");
        //: %1 is a game.
        return qsTr("Can go to %1").arg(game);
    }

    component Detail: UiText {
        anchors.verticalCenter: parent.verticalCenter
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
    }

    Row {
        id: who

        x: 24 * root.unit
        y: 9 * root.unit
        height: 52 * root.unit
        spacing: 20 * root.unit

        UiText {
            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
            textStyle: UiText.Heading
            text: Words.name(root.creature)
        }

        Detail {
            visible: text !== ""
            text: Words.level(root.creature)
        }

        Detail {
            visible: !root.creature.egg && root.creature.name !== root.creature.species
            text: root.creature.species
        }

        Repeater {
            model: root.creature.egg ? [] : root.creature.types

            delegate: Rectangle {
                id: type

                required property string modelData

                anchors.verticalCenter: parent.verticalCenter
                width: typeName.implicitWidth + 28 * root.unit
                height: 40 * root.unit
                radius: root.metrics.radiusSmall
                color: Tokens.stroke

                UiText {
                    id: typeName

                    anchors.centerIn: parent
                    metrics: root.metrics
                    textStyle: UiText.Caption
                    color: Tokens.textSecondary
                    text: Words.type(type.modelData)
                }
            }
        }

        Detail {
            visible: root.creature.shiny
            text: qsTr("Shiny")
        }
    }

    Row {
        anchors.right: parent.right
        anchors.rightMargin: 24 * root.unit
        y: who.y
        height: who.height
        spacing: 16 * root.unit

        PathShape {
            readonly property string sign: root.creature.twin || root.damaged ? "warning" : root.passage?.refusal ? "prohibit" : "check"

            anchors.verticalCenter: parent.verticalCenter
            visible: verdict.text !== "" && root.place === ""
            path: Icons.path(sign) || BoxIcons.path(sign)
            drawingSize: Icons.viewBoxSize
            size: root.metrics.chevronSize
            color: Tokens.textPrimary
        }

        UiText {
            id: verdict

            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, root.width - who.width - 140 * root.unit)
            elide: Text.ElideRight
            metrics: root.metrics
            textStyle: UiText.Label
            text: root.verdict()
        }
    }

    Item {
        x: 24 * root.unit
        y: 63 * root.unit
        width: parent.width - 2 * x

        Row {
            spacing: 40 * root.unit

            Repeater {
                model: root.facts

                delegate: Row {
                    id: column

                    required property var modelData

                    spacing: 16 * root.unit

                    Column {
                        Repeater {
                            model: column.modelData

                            delegate: UiText {
                                required property var modelData

                                metrics: root.metrics
                                textStyle: UiText.Label
                                color: Tokens.textSecondary
                                text: modelData[0]
                            }
                        }
                    }

                    Column {
                        Repeater {
                            model: column.modelData

                            delegate: UiText {
                                required property var modelData

                                metrics: root.metrics
                                textStyle: UiText.Label
                                text: modelData[1]
                            }
                        }
                    }
                }
            }
        }

        Grid {
            anchors.right: parent.right
            columns: 2
            columnSpacing: 40 * root.unit

            Repeater {
                model: root.creature.egg ? [] : root.creature.moves

                delegate: UiText {
                    required property string modelData

                    metrics: root.metrics
                    textStyle: UiText.Label
                    text: modelData
                }
            }
        }
    }
}
