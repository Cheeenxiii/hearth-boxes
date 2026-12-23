pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// What the player reads about what the cursor is on.
Rectangle {
    id: root

    required property Metrics metrics
    // What `View::boxes` describes, and `View::side` for each side.
    required property var view
    required property var home
    required property var game

    readonly property real unit: metrics.unit
    readonly property string gameName: game.game ? Words.game(game.game) : ""
    readonly property var current: view.atGame ? game : home

    radius: metrics.radiusLarge
    color: Greys.panel

    // Two lines after a sign.
    component Message: Row {
        id: message

        property string sign
        property alias text: first.text
        property alias details: second.text

        x: 32 * root.unit
        anchors.verticalCenter: parent.verticalCenter
        spacing: 28 * root.unit

        PathShape {
            anchors.verticalCenter: parent.verticalCenter
            visible: message.sign !== ""
            path: Icons.path(message.sign) || BoxIcons.path(message.sign)
            drawingSize: Icons.viewBoxSize
            size: 56 * root.unit
            color: Tokens.textPrimary
        }

        Column {
            anchors.verticalCenter: parent.verticalCenter

            UiText {
                id: first

                metrics: root.metrics
            }

            UiText {
                id: second

                visible: text !== ""
                metrics: root.metrics
                textStyle: UiText.Label
                color: Tokens.textSecondary
            }
        }
    }

    Loader {
        anchors.fill: parent
        sourceComponent: {
            if (root.view.note)
                return root.view.note.sorted ? sorted : stayed;
            if (root.view.cramped)
                return cramped;
            if (root.view.carried)
                return carried;
            if (root.view.banner && root.view.before)
                return neighbours;
            if (root.view.about)
                return about;
            if (root.view.unreadable)
                return unreadable;
            if (root.current.damaged)
                return damaged;
            return null;
        }
    }

    Component {
        id: stayed

        Item {
            Message {
                readonly property var names: root.view.note.names

                sign: "prohibit"
                text: {
                    if (names.length > 1)
                        return qsTr("%n Pokémon stayed where they were", "", names.length);
                    //: %1 is a creature.
                    return qsTr("%1 stayed where it was").arg(names[0] ?? "");
                }
                details: Words.refusal(root.view.note.reason, names[0] ?? "", root.gameName)
            }
        }
    }

    Component {
        id: sorted

        Item {
            Message {
                sign: "check"
                text: qsTr("The Pokémon are sorted")
                details: qsTr("The options can give them back the order that they had.")
            }
        }
    }

    Component {
        id: unreadable

        Item {
            Message {
                sign: "prohibit"
                text: qsTr("This Pokémon can't be read")
                details: qsTr("It stays as it is in the game.")
            }
        }
    }

    Component {
        id: damaged

        Item {
            Message {
                sign: "warning"
                text: qsTr("This save is damaged")
                details: qsTr("You can look at it, but nothing can go in or out.")
            }
        }
    }

    Component {
        id: cramped

        Item {
            Message {
                sign: "prohibit"
                text: qsTr("There is not enough room here")
                details: qsTr("A part of the group would be outside this box.")
            }
        }
    }

    Component {
        id: carried

        Item {
            id: hand

            readonly property var all: root.view.carried
            readonly property var refused: all.filter(one => one.refusal)

            Message {
                visible: hand.refused.length < hand.all.length
                text: {
                    if (hand.all.length > 1)
                        return qsTr("%n Pokémon taken", "", hand.all.length);
                    //: %1 is a creature.
                    return qsTr("%1 taken").arg(Words.name(hand.all[0]));
                }
                //: %1 is a box.
                details: qsTr("From %1").arg(Words.whichBox(root.view.from))
            }

            Message {
                x: hand.refused.length < hand.all.length ? hand.width - width - 32 * root.unit : 32 * root.unit
                visible: hand.refused.length > 0
                sign: "prohibit"
                text: hand.refused.length > 0 ? Words.refusal(hand.refused[0].refusal, Words.name(hand.refused[0]), root.gameName) : ""
                details: {
                    const box = Words.whichBox(root.view.from);
                    if (hand.all.length === hand.refused.length) {
                        if (hand.all.length === 1)
                            //: %1 is a box.
                            return qsTr("It stays in %1").arg(box);
                        //: %1 is a box.
                        return qsTr("They all stay in %1").arg(box);
                    }
                    if (hand.refused.length === 1)
                        //: %1 is a box.
                        return qsTr("It stays in %1, the others can go").arg(box);
                    //: %1 is a box.
                    return qsTr("%n Pokémon stay in %1, the others can go", "", hand.refused.length).arg(box);
                }
            }
        }
    }

    Component {
        id: neighbours

        Item {
            component Neighbour: Column {
                id: neighbour

                required property var box
                property int align: Text.AlignLeft
                property bool here: false

                anchors.verticalCenter: parent.verticalCenter
                width: 480 * root.unit

                UiText {
                    width: parent.width
                    horizontalAlignment: neighbour.align
                    elide: Text.ElideRight
                    metrics: root.metrics
                    textStyle: neighbour.here ? UiText.Heading : UiText.Body
                    text: Words.box(neighbour.box)
                }

                UiText {
                    width: parent.width
                    horizontalAlignment: neighbour.align
                    metrics: root.metrics
                    textStyle: UiText.Label
                    color: Tokens.textSecondary
                    //: %1 is how many places of a box are taken, %2 how many there are.
                    text: qsTr("%1 of %2").arg(neighbour.box.held).arg(neighbour.box.size)
                }
            }

            Icon {
                x: 32 * root.unit
                anchors.verticalCenter: parent.verticalCenter
                name: "caret-left"
                size: root.metrics.iconRow
                color: Tokens.textPrimary
            }

            Neighbour {
                x: 104 * root.unit
                box: root.view.before
            }

            Neighbour {
                anchors.horizontalCenter: parent.horizontalCenter
                box: root.current
                align: Text.AlignHCenter
                here: true
            }

            Neighbour {
                anchors.right: parent.right
                anchors.rightMargin: 104 * root.unit
                box: root.view.after
                align: Text.AlignRight
            }

            Icon {
                anchors.right: parent.right
                anchors.rightMargin: 32 * root.unit
                anchors.verticalCenter: parent.verticalCenter
                name: "caret-right"
                size: root.metrics.iconRow
                color: Tokens.textPrimary
            }
        }
    }

    Component {
        id: about

        About {
            metrics: root.metrics
            creature: root.view.about
            game: root.gameName
            damaged: root.current.damaged ?? false
        }
    }
}
