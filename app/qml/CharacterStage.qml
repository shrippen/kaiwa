import QtQuick
import QtQuick.Templates as T
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// The character the learner talks with, in the head of the talk (/LF118/, TalkHead). Where the
// place of the talk is drawn (/LF119/), a pixel picture shows the character standing in it,
// whole; else the living face stands in its spot. It looks as the newest line was said,
// thoughtful while the tutor answers, and its mouth follows the voice. The picture is a button,
// for fun only: a click touches what is there, the keyboard one thing after the other (/LL200/).
// Enter always does; the space bar talks wherever the focus is (/LF100/, ConversationBar), so it
// touches only while the page does not take it.
Item {
    id: stage
    objectName: "characterStage"

    /** The app object of the talk (`Conversation`). */
    property var talk: null
    /** The talk's log: [{ who, mood }]. */
    property var turns: []
    /** False where the talk is over for the page (the placement's result). */
    property bool shown: true
    property string lang: "de"
    property bool windowActive: Window.active

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property var who: talk && talk.figure.length > 0 ? JSON.parse(talk.figure) : ({})
    readonly property string mood: {
        if (talk && talk.busy) {
            return "thinking"
        }
        const lines = turns.filter(entry => entry.who === "character")
        return lines.length > 0 ? lines[lines.length - 1].mood ?? "neutral" : "neutral"
    }
    readonly property bool speaking: (talk?.mouth ?? "") !== ""
    readonly property var sounding: speaking ? JSON.parse(talk.mouth) : living.silent
    /** The place is drawn: the picture is twice as wide as high. */
    readonly property bool wide: picture.known
    readonly property bool animating: visible && living.moves && windowActive

    visible: shown && (who.face ?? "") !== ""

    // One reading for the whole stage: "name, role, mood".
    Accessible.role: Accessible.StaticText
    Accessible.name: [who.name, who.role, living.moodText].filter(s => !!s).join(", ")

    PixelStage {
        id: picture
        objectName: "stagePicture"
        visible: known
        place: stage.who.place ?? ""
        who: stage.who.face ?? ""
        mood: stage.mood
        mouth: stage.animating
            ? Qt.vector4d(stage.sounding.amp, stage.sounding.open, stage.sounding.wide, stage.sounding.round)
            : Qt.vector4d(0, 0, living.silent.wide, 0)
        moving: stage.animating
        // The item around it is twice as wide as high (TalkHead).
        anchors.fill: parent
        Accessible.ignored: true

        T.AbstractButton {
            id: touch
            objectName: "stageTouch"
            anchors.fill: parent
            // Without motion a surprise could not run its course.
            enabled: living.moves
            Accessible.name: stage.t("Bild berühren", "Touch the picture")

            // Only a pointer presses: keys are taken below, a screen reader just clicks.
            property bool byPointer: false
            onPressed: byPointer = true
            onCanceled: byPointer = false
            onClicked: {
                if (byPointer) {
                    picture.poke(pressX, pressY)
                } else {
                    picture.pokeNext()
                }
                byPointer = false
            }

            // Taken here, before the button would press itself at its middle.
            function isKey(key) {
                return key === Qt.Key_Space || key === Qt.Key_Return || key === Qt.Key_Enter
            }
            Keys.onPressed: event => {
                event.accepted = isKey(event.key)
                if (event.accepted && !event.isAutoRepeat) {
                    picture.pokeNext()
                }
            }
            Keys.onReleased: event => event.accepted = isKey(event.key)

            // Kante's focus ring, inside the picture: the page would clip it outside.
            KantePolygon {
                objectName: "stageFocus"
                anchors.fill: parent
                visible: touch.visualFocus
                fillColor: "transparent"
                strokeColor: KanteStyle.focusColor
                strokeWidth: 2
                // The picture has square corners.
                cutTopRight: 0
            }
        }
    }

    Face {
        id: living
        objectName: "stageFace"
        visible: !stage.wide
        anchors.fill: parent
        live: true
        windowActive: stage.windowActive
        face: stage.who.face ?? ""
        mood: stage.mood
        speaking: stage.speaking
        mouth: stage.sounding
        lang: stage.lang
    }

    // About 25 frames a second, only while the picture may move.
    Timer {
        objectName: "stageFrames"
        interval: 40
        repeat: true
        running: stage.animating && stage.wide
        onTriggered: picture.advance(interval)
    }
    // Only while the character speaks and may move.
    Timer {
        objectName: "mouthPoll"
        // About 25 times a second.
        interval: 40
        repeat: true
        running: stage.speaking && stage.animating
        onTriggered: stage.talk.pollMouth()
    }
}
