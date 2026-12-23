pragma Singleton

import QtQuick
import Hearth.Design

// The lighter greys of this application, whose pages are full of small things:
// a panel and its cells must stand out from the background on a television.
QtObject {
    // The panel that has the cursor, what it holds, and what is under the cursor.
    readonly property color panel: "#2b2e33"
    readonly property color cell: "#44484f"
    readonly property color focused: "#5a5e66"
    readonly property color empty: Qt.rgba(1, 1, 1, 0.04)
    // The other panel.
    readonly property color restingPanel: Tokens.bgRaised
    readonly property color restingCell: panel
    readonly property color restingEmpty: Qt.rgba(1, 1, 1, 0.03)
    readonly property real restingPicture: 0.75
    // What is carried, where it was taken.
    readonly property real takenPicture: 0.22
}
