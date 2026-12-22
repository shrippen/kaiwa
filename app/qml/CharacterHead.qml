import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// The head of a character's line in a talk (/LF118/, D-5): the face in the mood of the line,
// the name and, small beside it, the role. Shown for the character's lines only; the
// learner's line has no head.
RowLayout {
    id: head

    /** The talk's character as the backend sends it: JSON `{ name, role, face }`. */
    property string figure: ""
    /** The line the head sits on: `{ who, mood }`. */
    property var entry: ({})
    /** "pixel" or "neon", as chosen in the settings. */
    property string look: "pixel"
    property string lang: "de"

    readonly property var who: figure.length > 0 ? JSON.parse(figure) : ({})
    readonly property string mood: entry.mood ?? "neutral"

    visible: entry.who === "character"
    spacing: KanteStyle.unit(10)

    // One reading for the whole head: "name, role, mood".
    Accessible.role: Accessible.StaticText
    Accessible.name: [who.name, who.role, face.moodText].filter(s => !!s).join(", ")

    Face {
        id: face
        face: head.who.face ?? ""
        mood: head.mood
        look: head.look
        lang: head.lang
        named: false
        implicitWidth: KanteStyle.unit(48)
    }
    Column {
        Text {
            text: head.who.name ?? ""
            color: KanteStyle.strongTextColor
            font: KanteStyle.defaultFont
            Accessible.ignored: true
        }
        Text {
            visible: text.length > 0
            text: head.who.role ?? ""
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
            Accessible.ignored: true
        }
    }
}
