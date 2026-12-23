pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// A creature would evolve as if it was traded.
DialogLayer {
    id: root

    required property Desk desk

    // Kept while the dialog fades out.
    property var evolution: ({})

    shown: desk.over === Boxes.Evolving
    active: shown
    buttonLabels: desk.buttonLabels
    cardWidth: 1100 * metrics.unit
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Cancel")
        },
        {
            button: HintBar.Accept,
            label: qsTr("Select")
        }
    ]
    onShownChanged: {
        if (shown)
            evolution = desk.evolution;
    }

    component State: Column {
        id: state

        property var creature

        Picture {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 240 * root.metrics.unit
            height: width
            metrics: root.metrics
            creature: state.creature
        }

        UiText {
            width: 320 * root.metrics.unit
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            metrics: root.metrics
            text: state.creature?.species ?? ""
        }
    }

    UiText {
        width: parent.width
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Title
        //: %1 is a creature.
        text: qsTr("Make %1 evolve?").arg(Words.name(root.evolution.now))
    }

    Row {
        id: states

        anchors.horizontalCenter: parent.horizontalCenter
        spacing: root.metrics.space5

        State {
            creature: root.evolution.now
        }

        PathShape {
            y: (240 * root.metrics.unit - height) / 2
            path: Icons.path("caret-right")
            drawingSize: Icons.viewBoxSize
            size: root.metrics.iconRow
            color: Tokens.textSecondary
        }

        State {
            creature: root.evolution.then
        }
    }

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: {
            const told = [qsTr("In the games, this evolution takes a trade. It keeps its level, its moves and its trainer.")];
            if (root.evolution.item)
                //: %1 is an object that a creature holds.
                told.push(qsTr("Its item is used: %1.").arg(root.evolution.item));
            told.push(qsTr("Once the changes are saved, an evolution can't be undone."));
            return told.join(" ");
        }
    }

    DialogButtons {
        width: parent.width
        metrics: root.metrics
        labels: [qsTr("Cancel"), qsTr("Evolve")]
        focusIndex: root.shown ? root.desk.overFocus : -1
    }
}
