import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// This week's minutes per day against the goal (/LF601/, /LF610/): minutes on the left axis,
// Mon to Sun, today's bar yellow while the day runs, the goal as a grey dashed line named above
// its right end, a legend of the two colours that are left. Hover on a bar reads out its minutes.
ColumnLayout {
    id: box
    required property var kaiwa
    // `today` of the backend: the week (labels, minutes, met, today) and the goal.
    required property var today
    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    readonly property var week: today.week || ({ labels: [], minutes: [], met: [], today: -1 })
    readonly property int goal: today.goalValue || 0
    // One stacked bar per day, its minutes in the part that gives the colour: not met, met, today.
    readonly property var bars: week.labels.map((_, i) => {
        const m = week.minutes[i]
        return i === week.today ? [0, 0, m] : week.met[i] ? [0, m, 0] : [m, 0, 0]
    })
    spacing: KanteStyle.unit(8)

    KanteBarChart {
        objectName: "weekChart"
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(150)
        values: box.bars
        labels: box.week.labels
        stackColors: [KanteStyle.frameColor, KanteStyle.positiveTextColor, KanteStyle.accentColor]
        partNames: [box.t("nicht erreicht", "not reached"), box.t("erreicht", "reached"), box.t("heute", "today")]
        goal: box.goal > 0 ? box.goal : -1
        goalColor: KanteStyle.mutedTextColor
        goalLabel: box.t("Ziel " + box.goal + " min", "Goal " + box.goal + " min")
        axis: true
        axisTitle: box.t("Minuten", "Minutes")
        wholeSteps: true
        formatter: v => Math.round(v) + " min"
        Accessible.name: box.t("Minuten je Tag in dieser Woche", "Minutes per day this week")
    }
    KanteLegend {
        objectName: "weekLegend"
        Layout.fillWidth: true
        model: [
            { color: KanteStyle.positiveTextColor, text: box.t("erreicht", "reached") },
            { color: KanteStyle.frameColor, text: box.t("nicht erreicht", "not reached") }
        ]
    }
}
