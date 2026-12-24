import QtQuick
import Hearth.Design
import Hearth.Boxes

// Names a creature or a box, with the on-screen keyboard (docs/design/keyboard.md of Hearth).
Screen {
    id: root

    readonly property var view: desk.naming
    readonly property TextEntryView entry: desk.textEntry
    // What it is called without a name.
    readonly property string plainName: view.species ?? Words.box({
        name: "",
        index: view.box ?? 0
    })
    // Where the hints start: the page is less high than the screen when this one is not 16:9.
    readonly property real floor: 1080 * unit - (metrics.viewHeight - metrics.contentBottom)
    readonly property bool variantsOpen: entry.variants.length > 0

    title: view.species ? qsTr("Name of the Pokémon") : qsTr("Name of the box")
    // A finger has the Cancel button.
    hints: entry.touch ? [] : [
        {
            button: HintBar.Accept,
            label: entry.focusHasForms && !variantsOpen ? qsTr("Hold for accents") : ""
        },
        {
            button: HintBar.Back,
            label: variantsOpen ? qsTr("Back") : qsTr("Cancel")
        }
    ]

    EntryField {
        id: field

        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.round((root.metrics.contentTop + keyboard.y - height) / 2)
        width: Math.round(Math.min(root.metrics.textFieldWidth, keyboard.width - 2 * (cancel.width + root.metrics.space4)))
        metrics: root.metrics
        entry: root.entry
        title: root.title
        onCaretRequested: position => root.desk.placeCaret(position)
    }

    UiText {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: field.bottom
        anchors.topMargin: root.metrics.space3
        metrics: root.metrics
        textStyle: UiText.Label
        color: root.view.refusal ? Tokens.textPrimary : Tokens.textSecondary
        text: {
            switch (root.view.refusal) {
            case "characters":
                return qsTr("Its game can't write one of these characters.");
            case "fixed":
                return qsTr("It came with its name, and its game would not let you change it.");
            default:
                //: %1 is a species, or a box and its number.
                return root.entry.empty ? qsTr("Without a name, it is called %1.").arg(root.plainName) : "";
            }
        }
    }

    PillButton {
        id: cancel

        visible: root.entry.touch
        anchors.left: keyboard.left
        anchors.leftMargin: keyboard.inset
        anchors.verticalCenter: field.verticalCenter
        metrics: root.metrics
        text: qsTr("Cancel")

        MultiPointTouchArea {
            anchors.fill: parent
            mouseEnabled: false
            onPressed: root.desk.cancelTyping()
        }
    }

    Keyboard {
        id: keyboard

        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.round(root.floor) - height
        width: Math.round(Math.min(root.metrics.keyboardMaxWidth, parent.width - 2 * root.metrics.marginX))
        height: Math.round(Math.min(root.metrics.keyboardMaxHeight, root.floor - root.metrics.contentTop - root.metrics.textFieldZone))
        metrics: root.metrics
        entry: root.entry
        active: !root.covered
        buttonLabels: root.desk.buttonLabels
        word: Words.keyWord
        spokenName: Words.keyName
        onTouched: (finger, phase, x, y) => root.desk.touchKeyboard(finger, phase, x, y)
    }

    Connections {
        target: root.desk

        function onBoundaryReached(direction) {
            if (direction === Controller.InPlace)
                field.nudge();
            else
                keyboard.nudge(direction);
        }
    }
}
