import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Shapes
import Kante
import "lang.js" as Lang

// This week's minutes per day against the goal (/LF601/, /LF610/): minutes on the left axis,
// Mon to Sun, today's bar yellow while the day runs, the goal as a grey dashed line named at
// its end, a legend of the two colours that are left. Hover on a bar reads out its minutes.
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
    // The scale holds the tallest bar and the goal line, up to a whole axis step.
    readonly property real scaleTop: {
        const tall = Math.max(goal, ...week.minutes, 1)
        const step = chart.niceStep(tall / 4)
        return Math.ceil(tall / step) * step
    }

    spacing: KanteStyle.unit(8)

    Item {
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(150)

        KanteBarChart {
            id: chart
            objectName: "weekChart"
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            anchors.right: goalLabel.left
            anchors.rightMargin: KanteStyle.unit(6)
            values: box.bars
            labels: box.week.labels
            stackColors: [KanteStyle.frameColor, KanteStyle.positiveTextColor, KanteStyle.accentColor]
            partNames: [box.t("nicht erreicht", "not reached"), box.t("erreicht", "reached"), box.t("heute", "today")]
            maxValue: box.scaleTop
            axis: true
            axisTitle: box.t("Minuten", "Minutes")
            wholeSteps: true
            formatter: v => Math.round(v) + " min"
            Accessible.name: box.t("Minuten je Tag in dieser Woche", "Minutes per day this week")
        }

        // The goal: grey and dashed (the chart's own line is yellow, as today's bar), named at its end.
        Shape {
            objectName: "weekGoalLine"
            visible: box.goal > 0
            anchors.fill: chart
            ShapePath {
                strokeColor: KanteStyle.mutedTextColor
                strokeWidth: 1.5
                strokeStyle: ShapePath.DashLine
                dashPattern: [4, 3]
                fillColor: "transparent"
                startX: chart.padLeft
                startY: chart.yOf(box.goal)
                PathLine { x: chart.width; y: chart.yOf(box.goal) }
            }
        }
        Text {
            id: goalLabel
            objectName: "weekGoalLabel"
            visible: box.goal > 0
            anchors.right: parent.right
            y: chart.yOf(box.goal) - height / 2
            text: box.t("Ziel " + box.goal + " min", "Goal " + box.goal + " min")
            color: KanteStyle.textColor
            font: KanteStyle.monoFont(KanteStyle.labelFont().pointSize * 0.85, false)
        }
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
