import Kante
import "lang.js" as Lang

// The goals of a talk as Kante steps (/LF124/, F-3): done ones checked, the first open one
// framed, the rest muted, in any order they are met. The backend says which goals the turn
// just met (`goal.new`); they pulse once and the character answers with its word
// (`goal.cheer`) in a small card. Pulse, card and the tone's rule live in the backend and
// Kante; this file only maps the goals onto the steps, one below the other, so each has its
// text.
KanteSteps {
    id: chips

    /** The goals as the backend reports them: [{ id, text, done, new, cheer }]. */
    property var goals: []
    /** The talk's character as the backend sends it: JSON `{ name, role, face }`. */
    property string figure: ""
    /** The character's name, over its word. */
    readonly property string character: who.name ?? ""
    readonly property var who: figure.length > 0 ? JSON.parse(figure) : ({})
    property string lang: "de"

    function t(de, en) { return Lang.pick(lang, de, en) }

    orientation: Qt.Vertical
    model: goals.map(g => g.text)
    current: {
        const open = goals.findIndex(g => !g.done)
        return open < 0 ? goals.length : open
    }
    reached: goals.map((g, i) => i).filter(i => goals[i].done)
    stepText: t("Ziel %1 von %2", "Goal %1 of %2")
    stateNames: ({
        done: t("erreicht", "reached"), current: t("aktuell", "current"), upcoming: t("offen", "open"),
        skipped: t("übersprungen", "skipped"), error: t("Fehler", "error")
    })

    onGoalsChanged: goals.forEach((g, i) => {
        if (g.new) {
            celebrate(i, g.cheer || "", character)
        }
    })
}
