import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// One level of the learning path as a way (Lastenheft /LF600/, /LF119/): header with the done
// count and a bar, then KantePath (Kante 1.86): a done unit is one line with a check, the
// current (and any open) unit a card with its place image, due badge and talks as buttons,
// the locked ones one folded row that opens to each with its condition. Done, current and
// locked differ in sign and word, never only in colour (KantePath). The view (kaiwa-backend
// `path`) delivers header, progress, states, badges, places and conditions; this only shows
// them.
ColumnLayout {
    id: level
    required property var levelData
    required property string lang
    signal talk(string scenario)
    signal review(string unit)

    // Where the app keeps the place images (app/assets/places.qrc).
    readonly property string placeDir: "qrc:/kaiwa/places/"
    // The action id of a unit's review button; scenario ids never are this.
    readonly property string reviewAction: "review"
    readonly property var units: levelData.units
    function t(de, en) { return Lang.pick(lang, de, en) }
    function place(name) { return name ? placeDir + name + ".svg" : "" }

    function entry(unit) {
        const done = unit.state === "done"
        const actions = done || !unit.showScenarios ? [] : unit.scenarios.map(s => ({
            id: s.id, text: s.label, emphasis: s.emphasis, image: place(s.place)
        }))
        if (!done && unit.review) {
            actions.push({ id: reviewAction, text: unit.review.label, emphasis: "quiet" })
        }
        return {
            title: unit.number + " · " + unit.title,
            meta: done ? "" : unit.note,
            text: unit.showCanDo ? unit.canDo : "",
            state: unit.state,
            badge: unit.badge,
            image: done || unit.state === "locked" ? "" : place(unit.place),
            actions: actions,
            folded: unit.folded
        }
    }

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        visible: level.levelData.header.length > 0
        text: level.levelData.header
        rule: true
    }
    KanteProgressBar {
        Layout.fillWidth: true
        value: level.levelData.progress
        Accessible.name: level.levelData.header
    }
    KantePath {
        id: way
        Layout.fillWidth: true
        connected: true
        model: level.units.map(u => level.entry(u))
        foldedText: level.t("+ " + level.levelData.foldedCount + " gesperrt: ",
                            "+ " + level.levelData.foldedCount + " locked: ") + level.levelData.foldedNames
        foldedOpenText: level.t("Weniger anzeigen", "Show fewer")
        doneText: level.t("erledigt", "done")
        currentText: level.t("aktuell", "current")
        lockedText: level.t("gesperrt", "locked")
        openText: level.t("offen", "open")
        reviewText: level.t("Wiederholung", "Review")

        // What a click on a unit does is the view's: a review or a talk.
        onActivated: index => {
            const open = level.units[index].open
            if (!open) { return }
            if (open.review) { level.review(open.review) } else { level.talk(open.scenario) }
        }
        onActionTriggered: (index, id) => {
            if (id === level.reviewAction) { level.review(level.units[index].id) } else { level.talk(id) }
        }
    }
}
