import QtQuick
import Hearth.Design
import Hearth.Boxes

// The page that is open, and what stands over it.
Item {
    id: root

    required property Desk desk

    readonly property Metrics metrics: Metrics {
        viewHeight: root.height
        // On a screen taller than 16:9, it is the width that counts.
        uiScale: Math.min(1, root.width / root.height * 9 / 16)
    }
    readonly property bool covered: desk.over !== Boxes.NothingOver || desk.waiting === Boxes.Saving

    // The keys stand for the buttons of a controller.
    function button(key: int): int {
        switch (key) {
        case Qt.Key_Up:
            return Boxes.Up;
        case Qt.Key_Down:
            return Boxes.Down;
        case Qt.Key_Left:
            return Boxes.Left;
        case Qt.Key_Right:
            return Boxes.Right;
        case Qt.Key_Return:
            return Boxes.Confirm;
        case Qt.Key_Escape:
            return Boxes.Back;
        case Qt.Key_Tab:
            return Boxes.Menu;
        case Qt.Key_Space:
            return Boxes.Action;
        case Qt.Key_PageUp:
            return Boxes.Previous;
        case Qt.Key_PageDown:
            return Boxes.Next;
        default:
            return -1;
        }
    }

    focus: true
    Keys.onPressed: event => {
        if (desk.typing) {
            if (!event.isAutoRepeat)
                desk.typeKey(event.key, event.text, true);
            return;
        }
        const pressed = button(event.key);
        if (pressed >= 0 && !event.isAutoRepeat)
            desk.press(pressed);
    }
    Keys.onReleased: event => {
        if (!event.isAutoRepeat)
            desk.typeKey(event.key, event.text, false);
        const released = button(event.key);
        if (released >= 0 && !event.isAutoRepeat)
            desk.release(released);
    }

    Window.onActiveChanged: {
        if (!Window.active)
            desk.letKeysGo();
    }

    Connections {
        target: root.desk

        function onConfirmed() {
            Motion.pressed();
        }
    }

    FrameAnimation {
        running: root.desk.ticking
        onTriggered: root.desk.tick()
    }

    Rectangle {
        anchors.fill: parent
        color: Tokens.bgBase
    }

    component Page: DeskPage {
        required property int page

        anchors.fill: parent
        shown: root.desk.page === page
    }

    Page {
        page: Boxes.Folders
        sourceComponent: FoldersView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Games
        sourceComponent: GamesView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.BoxesPage
        sourceComponent: BoxesView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Review
        sourceComponent: ReviewView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Done
        sourceComponent: DoneView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Asking
        sourceComponent: AskingView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Absent
        sourceComponent: AbsentView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.All
        sourceComponent: AllView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Search
        sourceComponent: SearchView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Sheet
        sourceComponent: SheetView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Check
        sourceComponent: CheckView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Sort
        sourceComponent: SortView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Settings
        sourceComponent: SettingsView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Edit
        sourceComponent: EditView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Moves
        sourceComponent: MovesView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    Page {
        page: Boxes.Naming
        sourceComponent: NamingView {
            desk: root.desk
            metrics: root.metrics
            covered: root.covered
        }
    }

    OptionsPanel {
        anchors.fill: parent
        desk: root.desk
        metrics: root.metrics
    }

    EvolvingDialog {
        desk: root.desk
        metrics: root.metrics
    }

    ReleasingDialog {
        desk: root.desk
        metrics: root.metrics
    }

    LeavingDialog {
        desk: root.desk
        metrics: root.metrics
    }

    FailureDialog {
        desk: root.desk
        metrics: root.metrics
    }

    SavingDialog {
        desk: root.desk
        metrics: root.metrics
    }
}
