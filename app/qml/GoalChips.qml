import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "lang.js" as Lang

// The goals of a talk as chips (/LF124/): done green with a check, the current one framed in the
// accent, the rest muted. A goal that turns done in the running talk pulses once and the
// character answers with its word (`goal.cheer`, from the backend) in a small bubble; the pulse
// and the tone (`chimeRequested`) are left out when motion is off (`moving`). Goals present when the page
// opens (a talk continued) are not celebrated again.
ColumnLayout {
    id: chips

    /** The goals as the backend reports them: [{ id, text, done, cheer }]. */
    property var goals: []
    /** The talk's character as the backend sends it: JSON `{ name, role, face }`. */
    property string figure: ""
    /** The character's name, over its word. */
    readonly property string character: who.name ?? ""
    readonly property var who: figure.length > 0 ? JSON.parse(figure) : ({})
    property string lang: "de"
    /** How many pulses ran (the tests count them). */
    property int pulses: 0
    /** The word in the bubble; empty while there is none. */
    property string cheer: ""
    readonly property int current: {
        for (var i = 0; i < goals.length; i++) {
            if (!goals[i].done) {
                return i
            }
        }
        return goals.length
    }

    /** A goal turned done: the page plays the tone. Not emitted when motion is off. */
    signal chimeRequested()

    function t(de, en) { return Lang.pick(lang, de, en) }

    // How long the bubble stays.
    readonly property int bubbleMs: 4000
    property int seenDone: -1
    onGoalsChanged: {
        // Not there yet: the next goals are the first to see.
        if (goals.length === 0) {
            seenDone = -1
            return
        }
        const done = goals.filter(g => g.done).length
        const before = seenDone
        seenDone = done
        if (before < 0 || done <= before) {
            return
        }
        const reached = goals.filter(g => g.done)[done - 1]
        cheer = reached.cheer || ""
        bubbleTimer.restart()
        if (!moving) {
            return
        }
        pulses++
        pulseIndex = goals.findIndex(g => g.id === reached.id)
        chimeRequested()
    }
    property int pulseIndex: -1
    // Motion on: the app's own switch and the platform's animations (no Kante style needed).
    readonly property bool moving: KanteStyle.motion && Kirigami.Units.longDuration > 0

    spacing: KanteStyle.unit(8)

    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)
        Repeater {
            model: chips.goals
            delegate: Item {
                id: chip
                required property int index
                required property var modelData
                readonly property bool done: modelData.done === true
                readonly property bool now: index === chips.current
                readonly property real pad: KanteStyle.unit(12)
                readonly property real sign: KanteStyle.unit(18)
                readonly property var labelFont: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, true)
                width: Math.min(pad * 2 + sign + KanteStyle.unit(8) + metrics.width + KanteStyle.unit(2), chips.width)
                height: Math.max(KanteStyle.heightMedium, label.implicitHeight + KanteStyle.unit(16))

                Accessible.role: Accessible.ListItem
                Accessible.name: chips.t("Ziel ", "Goal ") + (index + 1) + ": " + modelData.text + ", "
                    + (done ? chips.t("erreicht", "reached") : now ? chips.t("aktuell", "current") : chips.t("offen", "open"))

                TextMetrics { id: metrics; font: chip.labelFont; text: KanteStyle.caps(chip.modelData.text, chip.labelFont) }

                // The pulse: a green halo that comes and goes once.
                Rectangle {
                    id: halo
                    anchors.fill: parent
                    anchors.margins: -KanteStyle.unit(6)
                    color: "transparent"
                    border.width: KanteStyle.unit(6)
                    border.color: Qt.alpha(KanteStyle.positiveTextColor, 0.35)
                    opacity: 0
                    SequentialAnimation on opacity {
                        id: pulse
                        running: false
                        NumberAnimation { to: 1; duration: KanteStyle.duration }
                        NumberAnimation { to: 0; duration: KanteStyle.duration * 2 }
                    }
                }
                Connections {
                    target: chips
                    function onPulseIndexChanged() {
                        if (chips.pulseIndex === chip.index) {
                            pulse.restart()
                        }
                    }
                }

                Rectangle {
                    anchors.fill: parent
                    color: chip.done ? KanteStyle.positiveTextColor : "transparent"
                    border.width: 1
                    border.color: chip.done ? KanteStyle.positiveTextColor : chip.now ? KanteStyle.accentColor : KanteStyle.frameColor
                }
                Item {
                    id: mark
                    x: chip.pad
                    anchors.verticalCenter: parent.verticalCenter
                    width: chip.sign
                    height: chip.sign
                    KanteTick {
                        visible: chip.done
                        anchors.fill: parent
                        checked: true
                        color: KanteStyle.inkOn(KanteStyle.positiveTextColor)
                    }
                    Text {
                        visible: !chip.done
                        anchors.centerIn: parent
                        text: (chip.index + 1 < 10 ? "0" : "") + (chip.index + 1)
                        color: chip.now ? KanteStyle.accentTextColor : KanteStyle.mutedTextColor
                        font: chip.labelFont
                    }
                }
                Text {
                    id: label
                    anchors.left: mark.right
                    anchors.leftMargin: KanteStyle.unit(8)
                    anchors.right: parent.right
                    anchors.rightMargin: chip.pad
                    anchors.verticalCenter: parent.verticalCenter
                    text: KanteStyle.caps(chip.modelData.text, font)
                    wrapMode: Text.Wrap
                    color: chip.done ? KanteStyle.inkOn(KanteStyle.positiveTextColor) : chip.now ? KanteStyle.accentTextColor : KanteStyle.mutedTextColor
                    font: chip.labelFont
                }
            }
        }
    }

    // The character's word.
    Rectangle {
        id: bubble
        visible: chips.cheer.length > 0
        implicitWidth: said.implicitWidth + KanteStyle.unit(32) + (cheerFace.visible ? cheerFace.width + KanteStyle.unit(12) : 0)
        implicitHeight: Math.max(said.implicitHeight, cheerFace.visible ? cheerFace.height : 0) + KanteStyle.unit(20)
        color: KanteStyle.cardColor
        Accessible.role: Accessible.StaticText
        Accessible.name: chips.character + ": " + chips.cheer
        Rectangle { width: KanteStyle.unit(4); height: parent.height; color: KanteStyle.accentColor }
        // /LF118/: the character's face, happy: it just cheered. The bubble reads its name.
        Face {
            id: cheerFace
            x: KanteStyle.unit(16)
            y: KanteStyle.unit(10)
            face: chips.who.face ?? ""
            mood: "happy"
            lang: chips.lang
            named: false
        }
        Column {
            id: said
            x: KanteStyle.unit(16) + (cheerFace.visible ? cheerFace.width + KanteStyle.unit(12) : 0)
            y: KanteStyle.unit(10)
            Text {
                visible: chips.character.length > 0
                text: chips.character
                color: KanteStyle.mutedTextColor
                font: KanteStyle.smallFont
            }
            Text {
                text: chips.cheer
                color: KanteStyle.strongTextColor
                font: KanteStyle.studyFont()
            }
        }
    }
    Timer {
        id: bubbleTimer
        interval: chips.bubbleMs
        onTriggered: chips.cheer = ""
    }
}
