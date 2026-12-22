import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// The three aids on a character's line (/LF111/): again, slower, translated; each counts as help
// (/LF212/). Moved out of ConversationPage.qml, which is at its size limit.
RowLayout {
    id: aids

    /** The app object of the talk (`Conversation`). */
    property var talk: null
    /** The log line these belong to: `{ translation, translating }`. */
    property var line: ({})
    /** Its index in the log. */
    property int index: 0
    property string lang: "de"
    function t(de, en) { return Lang.pick(lang, de, en) }

    visible: line.who === "character"
    spacing: KanteStyle.unit(6)

    KanteButton {
        size: KanteButton.Size.Small
        emphasis: KanteButton.Emphasis.Quiet
        text: aids.t("Nochmal", "Again")
        // Not while the tutor thinks: an aid then would count for the turn already sent.
        enabled: aids.talk.voice.length > 0 && aids.talk.voiceOn && !aids.talk.busy
        Accessible.description: aids.t("Die Figur sagt den Satz noch einmal.", "The character says the line again.")
        onClicked: aids.talk.listen(aids.index, 0)
    }
    KanteButton {
        size: KanteButton.Size.Small
        emphasis: KanteButton.Emphasis.Quiet
        text: aids.t("Langsamer", "Slower")
        enabled: aids.talk.voice.length > 0 && aids.talk.voiceOn && !aids.talk.busy
        Accessible.description: aids.t("Die Figur sagt den Satz langsamer, mit 0,7-facher Geschwindigkeit.", "The character says the line slower, at 0.7 times the speed.")
        onClicked: aids.talk.listen(aids.index, 1)
    }
    KanteButton {
        size: KanteButton.Size.Small
        emphasis: KanteButton.Emphasis.Quiet
        text: aids.t("Übersetzen", "Translate")
        enabled: aids.line.translation === undefined && aids.line.translating !== true && !aids.talk.busy
        Accessible.description: aids.t("Zeigt den Satz auf Deutsch.", "Shows the line in English.")
        onClicked: aids.talk.listen(aids.index, 2)
    }
}
