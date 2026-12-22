import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// The character the learner talks with, large and always in view above the talk (/LF118/):
// the living face with name and role. It looks as the newest line was said, thoughtful while
// the tutor answers, and its mouth follows the voice.
RowLayout {
    id: stage

    /** The app object of the talk (`Conversation`). */
    property var talk: null
    /** The talk's log: [{ who, mood }]. */
    property var turns: []
    /** False where the talk is over for the page (the placement's result). */
    property bool shown: true
    /** A low page gets a small stage. */
    property real pageHeight: 0
    property string lang: "de"

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property var who: talk && talk.figure.length > 0 ? JSON.parse(talk.figure) : ({})
    readonly property string mood: {
        if (talk && talk.busy) {
            return "thinking"
        }
        const lines = turns.filter(entry => entry.who === "character")
        return lines.length > 0 ? lines[lines.length - 1].mood ?? "neutral" : "neutral"
    }
    readonly property bool low: pageHeight < KanteStyle.unit(640)

    visible: shown && (who.face ?? "") !== ""
    spacing: KanteStyle.unit(14)

    // One reading for the whole stage: "name, role, mood".
    Accessible.role: Accessible.StaticText
    Accessible.name: [who.name, who.role, living.moodText].filter(s => !!s).join(", ")

    Face {
        id: living
        objectName: "stageFace"
        live: true
        face: stage.who.face ?? ""
        mood: stage.mood
        // `faceLook` and `mouth` are missing on a `Conversation` without them: pixel, silent.
        look: stage.talk?.faceLook || "pixel"
        speaking: stage.talk?.talkState === KanteTalkButton.State.Speaking
        mouth: stage.talk?.mouth ? JSON.parse(stage.talk.mouth) : living.silent
        lang: stage.lang
        named: false
        Layout.preferredWidth: KanteStyle.unit(stage.low ? 64 : 120)
        Layout.preferredHeight: Layout.preferredWidth
    }
    Column {
        Layout.fillWidth: true
        Text {
            text: stage.who.name ?? ""
            color: KanteStyle.strongTextColor
            font: KanteStyle.defaultFont
            Accessible.ignored: true
        }
        Text {
            visible: text.length > 0
            text: stage.who.role ?? ""
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
            Accessible.ignored: true
        }
    }
}
