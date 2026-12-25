import QtQuick
import Hearth.Design
import Hearth.Boxes

// Something could not be done, and nothing was lost. `src/bridge/view.rs` names what.
DialogLayer {
    id: root

    required property Desk desk

    // Kept while the dialog fades out.
    property string failure
    property string saves

    function follow() {
        if (shown) {
            failure = desk.failure;
            saves = desk.givenUp.join(", ");
        }
    }

    shown: desk.over === Boxes.Failed
    active: shown
    buttonLabels: desk.buttonLabels
    hints: []
    onShownChanged: follow()

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Title
        text: {
            switch (root.failure) {
            case "folder":
                return qsTr("This folder can't be opened");
            case "game":
                return qsTr("This save can't be opened");
            case "open":
                return qsTr("This game is already open");
            case "absent":
                return qsTr("A save is not there any more");
            case "busy":
                return qsTr("Hearth Boxes is already open");
            case "boxes":
                return qsTr("Your boxes can't be read");
            case "changed":
            case "played":
                return qsTr("The game was played in the meantime");
            case "unfinished":
            case "unknown":
                return qsTr("A former change could not be finished");
            case "taken-back":
                return qsTr("Your last changes were not saved");
            case "not-given":
                return qsTr("Hearth Boxes no longer has this game");
            case "no-space":
                return qsTr("There is no room left on your console");
            case "refused":
                return qsTr("Your console did not take the changes");
            case "unanswered":
                return qsTr("Your console did not answer");
            default:
                return qsTr("Something went wrong");
            }
        }
    }

    UiText {
        width: parent.width
        wrapMode: Text.Wrap
        metrics: root.metrics
        color: Tokens.textSecondary
        text: {
            switch (root.failure) {
            case "folder":
                return qsTr("It may be on a drive that is not there any more. Choose another one.");
            case "game":
                return qsTr("Its file is not one that this application knows. It was not touched.");
            case "open":
                return qsTr("Another file holds the same game. Save your changes there first.");
            case "absent":
                return qsTr("It may be on a card or a drive that was taken out. Put it back and save again: your changes are still here.");
            case "busy":
                return qsTr("It can only be open once. Go back to the other window.");
            case "boxes":
                return qsTr("The file that keeps them could not be opened. Nothing was changed.");
            case "changed":
                return qsTr("Its save is not the one that was opened, so nothing was written. Open it again to move your Pokémon.");
            case "played":
                return qsTr("Its save is not the one that was opened, so nothing was written. Close Hearth Boxes and open it again to move your Pokémon.");
            case "taken-back":
                return qsTr("Hearth Boxes was closed too early. Your boxes and your games are as they were before: you can make these changes again.");
            case "unknown":
                //: %1 is the names of games.
                return qsTr("Hearth Boxes was closed too early to know whether your last changes reached %1. No Pokémon is lost: when you open the game, those that did not arrive are in its options, and those that you also have elsewhere are marked.").arg(root.saves);
            case "not-given":
                return qsTr("Undo what you moved in it and save again. Or give it back in the options of Hearth Boxes on your console, then open Hearth Boxes again.");
            case "no-space":
                return qsTr("Nothing was written. Free some space and save again: your changes are still here.");
            case "refused":
                return qsTr("Nothing was written. Save again: your changes are still here.");
            case "unanswered":
                return qsTr("Open Hearth Boxes again to see whether your changes were saved. No Pokémon is lost.");
            case "unfinished":
                //: %1 is the names of files.
                return qsTr("Your last changes did not reach %1. No Pokémon is lost: when you open the game, those that did not arrive are in its options, and those that you also have elsewhere are marked.").arg(root.saves);
            default:
                return qsTr("Nothing was written. No Pokémon is lost.");
            }
        }
    }

    DialogButtons {
        width: parent.width
        metrics: root.metrics
        labels: [qsTr("OK")]
        focusIndex: 0
    }
}
