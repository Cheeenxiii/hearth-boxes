import QtQuick
import Hearth.Design
import Hearth.Boxes

// What the player allows in their profile.
Screen {
    id: root

    title: qsTr("Settings")
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: desk.cheating ? qsTr("Turn off") : qsTr("Turn on")
        }
    ]

    RowFrame {
        id: row

        x: 36 * root.unit
        y: root.metrics.contentTop
        width: 1290 * root.unit
        metrics: root.metrics
        focused: !root.covered

        UiText {
            x: root.metrics.rowPadding
            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
            text: qsTr("Allow cheating")
        }

        Toggle {
            anchors.right: parent.right
            anchors.rightMargin: root.metrics.rowPadding
            anchors.verticalCenter: parent.verticalCenter
            metrics: root.metrics
            on: root.desk.cheating
        }
    }

    UiText {
        x: row.x + root.metrics.rowPadding
        anchors.top: row.bottom
        anchors.topMargin: root.metrics.space4
        width: 1040 * root.unit
        wrapMode: Text.Wrap
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        text: qsTr("In your boxes, the options of a Pokémon let you change its values, its moves, its ability or its colour, and make a second one. It only counts for your profile. A Pokémon that was changed may be refused in an online trade or in a tournament.")
    }
}
