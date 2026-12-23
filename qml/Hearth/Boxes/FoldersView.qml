pragma ComponentBehavior: Bound

import QtQuick
import Hearth.Design
import Hearth.Boxes

// The player finds the folder of their saves.
Screen {
    id: root

    readonly property var view: desk.folders
    readonly property var inside: view.inside

    title: qsTr("Where are your saves?")
    hints: [
        {
            button: HintBar.Back,
            label: qsTr("Back")
        },
        {
            button: HintBar.Accept,
            label: view.focus === 0 ? qsTr("Choose") : qsTr("Open")
        }
    ]

    UiText {
        id: path

        x: root.metrics.marginX
        y: 120 * root.unit
        width: parent.width - 2 * x
        metrics: root.metrics
        textStyle: UiText.Label
        color: Tokens.textSecondary
        elide: Text.ElideLeft
        text: root.view.folder
    }

    ListView {
        x: root.metrics.marginX - root.metrics.rowPadding
        y: 184 * root.unit
        width: 1240 * root.unit
        height: 784 * root.unit
        clip: true
        model: root.inside.length + 1
        currentIndex: root.view.focus
        highlightMoveDuration: Motion.reduced ? 0 : Tokens.durationBase
        highlightRangeMode: ListView.ApplyRange
        preferredHighlightBegin: root.metrics.rowHeight
        preferredHighlightEnd: height - root.metrics.rowHeight
        spacing: root.metrics.space2

        delegate: RowFrame {
            id: row

            required property int index

            width: ListView.view.width
            metrics: root.metrics
            leadingWidth: metrics.iconRow
            focused: index === root.view.focus

            Icon {
                anchors.left: parent.left
                anchors.leftMargin: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter
                visible: row.index === 0
                name: "check"
                size: root.metrics.iconRow
                color: Tokens.textPrimary
            }

            BoxIcon {
                anchors.left: parent.left
                anchors.leftMargin: root.metrics.rowPadding
                anchors.verticalCenter: parent.verticalCenter
                visible: row.index > 0
                name: "folder"
                size: root.metrics.iconRow
                color: Tokens.textSecondary
            }

            UiText {
                x: row.contentX
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - x - root.metrics.rowPadding
                metrics: root.metrics
                elide: Text.ElideRight
                text: row.index === 0 ? qsTr("My saves are in this folder") : root.inside[row.index - 1] ?? ""
            }
        }
    }
}
