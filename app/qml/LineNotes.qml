import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// What goes under a line of the talk, in small muted text: the translation the learner asked
// for, and, under the character's opening, the note of what it remembers (/LF123/): the
// keyword it was told to take up and the day of the talk it comes from.
ColumnLayout {
    id: notes

    // The line's entry of the log ({who, translation, memory}).
    property var line: ({})
    // The opening is the only line with a memory note.
    property bool opening: false
    property string lang: "de"
    function t(de, en) { return Lang.pick(lang, de, en) }

    spacing: KanteStyle.unit(2)

    Text {
        visible: line.who === "character" && line.translation !== undefined
        Layout.fillWidth: true
        text: line.translation || ""
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        font: KanteStyle.defaultFont
    }
    Text {
        visible: notes.opening && line.memory !== undefined
        Layout.fillWidth: true
        text: line.memory === undefined ? "" : notes.t("erinnert sich: " + line.memory.keyword + " (Gespräch vom " + line.memory.date + ")",
                                                        "remembers: " + line.memory.keyword + " (talk of " + line.memory.date + ")")
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        font: KanteStyle.smallFont
    }
}
