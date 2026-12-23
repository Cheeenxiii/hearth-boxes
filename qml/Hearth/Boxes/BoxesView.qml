pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The boxes of the player beside those of a game, and what the cursor is on.
Screen {
    id: root

    readonly property var view: desk.boxes
    readonly property bool carrying: view.carried !== undefined

    title: qsTr("Boxes")
    subtitle: Words.count(view.count)
    action: view.changes > 0 && !carrying && !view.framing ? qsTr("Save the changes") : ""
    hints: {
        const accept = () => {
            if (carrying)
                return view.banner ? "" : qsTr("Put down");
            if (view.framing)
                return qsTr("Take");
            if (view.banner || !view.about)
                return "";
            return view.about.twin ? qsTr("Decide") : qsTr("Take");
        };
        return [
            {
                button: HintBar.LeftRight,
                label: view.banner ? qsTr("Change box") : ""
            },
            {
                button: HintBar.Menu,
                label: carrying || view.framing || desk.choices.length === 0 ? "" : qsTr("Options")
            },
            {
                button: HintBar.Back,
                label: carrying ? qsTr("Put back") : view.framing ? qsTr("Cancel") : qsTr("Games")
            },
            {
                button: HintBar.Accept,
                label: accept()
            }
        ];
    }

    BoxPanel {
        x: 64 * root.unit
        y: 112 * root.unit
        z: active ? 1 : 0
        metrics: root.metrics
        buttonLabels: root.desk.buttonLabels
        box: root.desk.home
        cursor: root.view
        active: !root.view.atGame
    }

    BoxPanel {
        x: 976 * root.unit
        y: 112 * root.unit
        z: active ? 1 : 0
        metrics: root.metrics
        buttonLabels: root.desk.buttonLabels
        box: root.desk.game
        cursor: root.view
        active: root.view.atGame
    }

    Strip {
        x: 64 * root.unit
        y: 818 * root.unit
        width: 1792 * root.unit
        height: 154 * root.unit
        metrics: root.metrics
        view: root.view
        home: root.desk.home
        game: root.desk.game
    }
}
