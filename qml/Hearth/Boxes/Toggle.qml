import QtQuick
import Hearth.Design

// Whether something is allowed, at the end of a row.
Rectangle {
    id: root

    required property Metrics metrics
    required property bool on

    width: 88 * metrics.unit
    height: 48 * metrics.unit
    radius: height / 2
    color: on ? Tokens.textPrimary : Tokens.stroke

    Rectangle {
        x: root.on ? parent.width - width - y : y
        y: 6 * root.metrics.unit
        width: parent.height - 2 * y
        height: width
        radius: width / 2
        color: root.on ? Tokens.bgBase : Tokens.textSecondary

        Behavior on x {
            enabled: !Motion.reduced

            NumberAnimation {
                duration: Tokens.durationBase
                easing.type: Tokens.easingEnter
            }
        }
    }
}
