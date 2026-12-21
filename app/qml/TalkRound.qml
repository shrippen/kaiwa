import QtQuick
import QtQuick.Shapes
import Kante

// The round talk button of the conversation's bottom bar (/LF100/, /LF120/). The states, the
// press/release logic, the keys, the focus and the pointer are those of KanteTalkButton (`logic`,
// laid over the whole button, invisible); this only draws the states as a disc with the label
// under it. Each state has a shape of its own
// next to its colour: microphone (ready), stop square with a ring that follows the level
// (listening), diamond (thinking), three bars (speaking), triangle (error).
FocusScope {
    id: talk

    property alias talkState: logic.talkState
    property alias mode: logic.mode
    property alias level: logic.level
    property alias titles: logic.titles
    property alias hints: logic.hints
    readonly property alias title: logic.title
    readonly property alias hintText: logic.hintText
    readonly property alias listening: logic.listening
    /** The words under the button while it is ready (Kante's own would say only "Leertaste"). */
    property string readyText: ""

    signal talkStarted()
    signal talkEnded()
    signal interruptRequested()
    signal errorActionRequested()

    function press() { logic.press() }
    function release() { logic.release() }
    function click() { logic.click() }

    readonly property real diameter: KanteStyle.unit(84)
    // The mark's room inside the disc.
    readonly property real mark: diameter * 0.4
    readonly property color ring: {
        switch (talkState) {
        case KanteTalkButton.State.Thinking: return KanteStyle.infoColor
        case KanteTalkButton.State.Speaking: return KanteStyle.positiveTextColor
        case KanteTalkButton.State.Error: return KanteStyle.negativeTextColor
        default: return KanteStyle.accentColor
        }
    }
    readonly property color fill: talkState === KanteTalkButton.State.Ready || talkState === KanteTalkButton.State.Listening
        ? KanteStyle.primaryColor : KanteStyle.cardColor
    readonly property color ink: talkState === KanteTalkButton.State.Ready || talkState === KanteTalkButton.State.Listening
        ? KanteStyle.primaryTextColor : ring
    // Ready says how to talk; the other states say what is going on, then what to do.
    readonly property string line: talkState === KanteTalkButton.State.Ready ? readyText
        : hintText.length === 0 ? title : title + " · " + hintText

    implicitWidth: Math.max(diameter, label.implicitWidth)
    implicitHeight: diameter + label.implicitHeight + KanteStyle.unit(4)
    opacity: enabled ? 1 : 0.45

    KanteTalkButton {
        id: logic
        anchors.fill: parent
        z: 1
        opacity: 0
        focus: true
        onTalkStarted: talk.talkStarted()
        onTalkEnded: talk.talkEnded()
        onInterruptRequested: talk.interruptRequested()
        onErrorActionRequested: talk.errorActionRequested()
    }

    // Listening: a ring that grows with the level of the voice.
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        width: talk.diameter
        height: talk.diameter
        radius: width / 2
        visible: talk.listening
        color: "transparent"
        border.width: KanteStyle.unit(3)
        border.color: KanteStyle.accentColor
        scale: 1 + Math.min(1, talk.level) * 0.25
        opacity: 0.6
    }
    Rectangle {
        id: plate
        anchors.horizontalCenter: parent.horizontalCenter
        width: talk.diameter
        height: talk.diameter
        radius: width / 2
        color: talk.fill
        border.width: talk.talkState === KanteTalkButton.State.Ready || talk.listening ? 0 : KanteStyle.unit(3)
        border.color: talk.ring

        // Ready: microphone.
        Item {
            anchors.centerIn: parent
            width: talk.mark
            height: talk.mark
            visible: talk.talkState === KanteTalkButton.State.Ready
            Rectangle {
                x: parent.width * 0.375
                y: 0
                width: parent.width * 0.25
                height: parent.height * 0.5
                radius: width / 2
                color: talk.ink
            }
            Shape {
                anchors.fill: parent
                antialiasing: true
                ShapePath {
                    strokeWidth: KanteStyle.unit(2)
                    strokeColor: talk.ink
                    fillColor: "transparent"
                    capStyle: ShapePath.RoundCap
                    PathSvg {
                        path: {
                            const s = talk.mark
                            return "M " + s * 0.2 + " " + s * 0.45 + " A " + s * 0.3 + " " + s * 0.3 + " 0 0 0 " + s * 0.8 + " " + s * 0.45
                                + " M " + s * 0.5 + " " + s * 0.75 + " L " + s * 0.5 + " " + s
                        }
                    }
                }
            }
        }
        // Listening: stop square.
        Rectangle {
            anchors.centerIn: parent
            width: talk.mark * 0.7
            height: width
            visible: talk.listening
            color: talk.ink
        }
        // Thinking: diamond, error: triangle.
        Shape {
            anchors.centerIn: parent
            width: talk.mark
            height: talk.mark
            visible: talk.talkState === KanteTalkButton.State.Thinking || talk.talkState === KanteTalkButton.State.Error
            antialiasing: true
            ShapePath {
                strokeWidth: -1
                fillColor: talk.ink
                PathSvg {
                    path: {
                        const s = talk.mark
                        return talk.talkState === KanteTalkButton.State.Thinking
                            ? "M " + s / 2 + " 0 L " + s + " " + s / 2 + " L " + s / 2 + " " + s + " L 0 " + s / 2 + " Z"
                            : "M " + s / 2 + " 0 L " + s + " " + s + " L 0 " + s + " Z"
                    }
                }
            }
        }
        // Speaking: three bars of different heights.
        Row {
            anchors.centerIn: parent
            spacing: talk.mark * 0.12
            visible: talk.talkState === KanteTalkButton.State.Speaking
            Repeater {
                model: [0.5, 1, 0.7]
                delegate: Rectangle {
                    required property real modelData
                    anchors.verticalCenter: parent.verticalCenter
                    width: talk.mark * 0.18
                    height: talk.mark * modelData
                    color: talk.ink
                }
            }
        }
        // The focus: a cyan ring outside the disc.
        Rectangle {
            visible: talk.activeFocus
            anchors.fill: parent
            anchors.margins: -KanteStyle.unit(4)
            radius: width / 2
            color: "transparent"
            border.width: 2
            border.color: KanteStyle.focusColor
        }
    }

    Text {
        id: label
        anchors.top: plate.bottom
        anchors.topMargin: KanteStyle.unit(4)
        anchors.horizontalCenter: parent.horizontalCenter
        text: talk.line
        Accessible.ignored: true
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
    }
}
