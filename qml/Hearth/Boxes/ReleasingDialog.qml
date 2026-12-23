pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The player lets a creature go.
DialogLayer {
    id: root

    required property Desk desk

    // Kept while the dialog fades out.
    property var leaver: ({})

    shown: desk.over === Boxes.Releasing
    active: shown
    buttonLabels: desk.buttonLabels
    cardWidth: 900 * metrics.unit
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
            leaver = desk.leaver;
    }

    UiText {
        width: parent.width
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Title
        //: %1 is a creature.
        text: qsTr("Release %1?").arg(Words.name(root.leaver))
    }

    Picture {
        anchors.horizontalCenter: parent.horizontalCenter
        width: 240 * root.metrics.unit
        height: width
        metrics: root.metrics
        creature: root.leaver
    }

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: {
            const told = [qsTr("It leaves for good.")];
            if (root.leaver.item)
                //: %1 is an object that a creature holds.
                told.push(qsTr("Its item goes with it: %1.").arg(root.leaver.item));
            if (root.leaver.waitingItem)
                //: %1 is an object that a creature had to leave.
                told.push(qsTr("What waits for it in your boxes goes too, with its item: %1.").arg(root.leaver.waitingItem));
            else if (root.leaver.copy)
                told.push(qsTr("What waits for it in your boxes goes too."));
            told.push(qsTr("Once the changes are saved, this can't be undone."));
            return told.join(" ");
        }
    }

    DialogButtons {
        width: parent.width
        metrics: root.metrics
        labels: [qsTr("Cancel"), qsTr("Release")]
        focusIndex: root.shown ? root.desk.overFocus : -1
    }
}
