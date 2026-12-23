import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// Profile and statistics: the learner model in words, no raw numbers, and the learner can
// correct it (Lastenheft /LF202/); what still trips them up; how Kaiwa sets the difficulty
// now (/LF211/); practice over twelve weeks (/LF610/).
QQC2.ScrollView {
    id: page
    required property var kaiwa
    /** Do the placement again (/LF200/: repeatable). */
    signal place()
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }

    readonly property var learner: kaiwa.learner.length > 0 ? JSON.parse(kaiwa.learner) : ({ skills: [], weak: [], knobs: [] })
    readonly property var today: kaiwa.today.length > 0 ? JSON.parse(kaiwa.today) : ({})
    readonly property bool gamification: kaiwa.profile.length > 0 && JSON.parse(kaiwa.profile).gamification === true
    // "How Kaiwa sees you" is folded until asked for (D-8).
    property bool einschaetzung: false
    readonly property var stats: kaiwa.stats.length > 0 ? JSON.parse(kaiwa.stats) : ({ heat: [] })
    // Narrow (/LL303/): figures in two columns, the settings Kaiwa chose in one.
    readonly property bool compact: applicationWindow().compact
    readonly property int figureColumns: compact ? 2 : 4
    // The weeks the statistics cover (views::stats: eleven back and this one).
    readonly property int heatWeeks: 12

    // "2026-10-20" as a local date; Date("2026-10-20") would be UTC midnight, a day early west of it.
    function dayOf(iso) {
        if (!iso) {
            return new Date()
        }
        const [y, m, d] = iso.split("-").map(Number)
        return new Date(y, m - 1, d)
    }
    contentWidth: availableWidth

    ColumnLayout {
        width: page.availableWidth
        spacing: KanteStyle.unit(12)

        Item { implicitHeight: KanteStyle.unit(4) }
        KanteHeading {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Dein Stand", "Where you are")
            pageTitle: true
        }
        KanteButton {
            Layout.leftMargin: KanteStyle.unit(18)
            size: KanteButton.Size.Small
            emphasis: KanteButton.Emphasis.Quiet
            text: page.t("Neu einstufen", "Place me again")
            Accessible.description: page.t("Ein kurzes Gespräch, höchstens acht Minuten; das Ergebnis ersetzt den Stand oben.", "A short talk, eight minutes at most; the result replaces the levels above.")
            onClicked: page.place()
        }

        // The three figures first (D-8, /LF610/); the streak only with gamification (/LF605/).
        GridLayout {
            objectName: "figures"
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            columns: 3
            columnSpacing: KanteStyle.unit(24)
            KanteKpi {
                objectName: "streakFigure"
                visible: page.gamification
                value: String(page.today.streakDays || 0)
                label: page.t("Tage Serie", "days streak")
            }
            KanteKpi {
                value: String((page.stats.week || {}).minutes || 0)
                label: page.t("Minuten, letzte 7 Tage", "minutes, last 7 days")
            }
            KanteKpi {
                value: String(page.stats.items || 0)
                label: page.t("Wörter und Wendungen", "words and phrases")
            }
        }

        KanteSectionLabel {
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.topMargin: KanteStyle.unit(8)
            text: page.t("Fertigkeiten", "Skills")
            rule: true
        }
        SkillRows {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(6)
            Layout.rightMargin: KanteStyle.unit(6)
            kaiwa: page.kaiwa
            skills: page.learner.skills
            compact: page.compact
        }

        QQC2.Label {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.kaiwa.notice.length > 0
            text: page.kaiwa.notice
            wrapMode: Text.Wrap
            font: KanteStyle.defaultFont
            color: KanteStyle.textColor
        }

        // /LF613/: a stamp per place.
        StampBook {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            kaiwa: page.kaiwa
        }

        // "How Kaiwa sees you" (D-8): the settings Kaiwa chose and the mistakes' course, folded
        // away until asked for.
        KanteListRow {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(6)
            Layout.rightMargin: KanteStyle.unit(6)
            Layout.topMargin: KanteStyle.unit(8)
            text: page.t("Wie Kaiwa dich einschätzt", "How Kaiwa sees you")
            meta: page.einschaetzung ? page.t("zuklappen", "fold") : page.t("aufklappen", "unfold")
            selected: page.einschaetzung
            Accessible.role: Accessible.Button
            Accessible.description: page.t("Regler und Fehlerverläufe", "Settings and the course of mistakes")
            onClicked: page.einschaetzung = !page.einschaetzung
        }
        ColumnLayout {
            objectName: "einschaetzung"
            Layout.fillWidth: true
            visible: page.einschaetzung
            spacing: KanteStyle.unit(12)
            // Grammar points (/LF201/): how many sit, which are still practised, with explanations.
            KanteSectionLabel {
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.topMargin: KanteStyle.unit(8)
                visible: !!page.learner.grammar && page.learner.grammar.seen > 0
                text: page.t("Grammatik", "Grammar")
                rule: true
            }
            QQC2.Label {
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.rightMargin: KanteStyle.unit(18)
                Layout.fillWidth: true
                visible: !!page.learner.grammar && page.learner.grammar.seen > 0
                wrapMode: Text.Wrap
                text: page.learner.grammar ? page.t(page.learner.grammar.firm + " von " + page.learner.grammar.seen + " benutzten Punkten sitzen.",
                                                    page.learner.grammar.firm + " of " + page.learner.grammar.seen + " points used are firm.") : ""
                font: KanteStyle.defaultFont
                color: KanteStyle.textColor
            }
            Repeater {
                model: page.learner.grammar ? page.learner.grammar.practising : []
                delegate: KanteListRow {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.leftMargin: KanteStyle.unit(18)
                    Layout.rightMargin: KanteStyle.unit(18)
                    text: modelData.label
                    subtitle: modelData.explain
                    minTextWidth: Math.max(KanteStyle.unit(160), explainWidth.advanceWidth)
                    TextMetrics { id: explainWidth; font: KanteStyle.smallFont; text: modelData.explain }
                    meta: page.t(modelData.wrong + "× verbessert", modelData.wrong + "× corrected")
                }
            }

            KanteSectionLabel {
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.topMargin: KanteStyle.unit(8)
                visible: page.learner.weak.length > 0
                text: page.t("Daran arbeitest du gerade", "What you are working on")
                rule: true
            }
            QQC2.Label {
                Layout.leftMargin: KanteStyle.unit(18)
                visible: page.learner.weak.length > 0
                text: page.learner.weak.map(function (w) { return w.word }).join(" · ")
                font: KanteStyle.defaultFont
                color: KanteStyle.textColor
            }

            KanteSectionLabel {
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.topMargin: KanteStyle.unit(8)
                text: page.t("So stellt Kaiwa die Gespräche gerade ein", "How Kaiwa sets up the talks now")
                rule: true
            }
            GridLayout {
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.rightMargin: KanteStyle.unit(18)
                columns: page.compact ? 1 : 2
                columnSpacing: KanteStyle.unit(16)
                rowSpacing: KanteStyle.unit(4)
                Repeater {
                    model: page.learner.knobs
                    delegate: RowLayout {
                        required property var modelData
                        spacing: KanteStyle.unit(8)
                        QQC2.Label {
                            Layout.preferredWidth: KanteStyle.unit(150)
                            text: modelData.word
                            font: KanteStyle.smallFont
                            color: KanteStyle.textColor
                        }
                        KanteProgressBar {
                            Layout.preferredWidth: KanteStyle.unit(120)
                            value: modelData.step / Math.max(1, modelData.steps - 1)
                            Accessible.name: modelData.word
                        }
                        QQC2.Label {
                            text: page.t("Stufe ", "step ") + (modelData.step + 1) + page.t(" von ", " of ") + modelData.steps
                            font: KanteStyle.smallFont
                            color: KanteStyle.mutedTextColor
                        }
                    }
                }
            }

            MistakeCharts {
                Layout.fillWidth: true
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.rightMargin: KanteStyle.unit(18)
                visible: (page.stats.mistakes || []).length > 0
                kaiwa: page.kaiwa
                talks: page.stats.talks || []
                mistakes: page.stats.mistakes || []
                compact: page.compact
            }
        }
        // The weekly review (/LF604/): the last seven days against the seven before.
        KanteSectionLabel {
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.topMargin: KanteStyle.unit(8)
            text: page.t("Diese Woche", "This week")
            rule: true
        }
        GridLayout {
            readonly property var w: page.stats.week || ({})
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            columns: page.figureColumns
            columnSpacing: KanteStyle.unit(24)
            rowSpacing: KanteStyle.unit(12)
            KanteKpi {
                value: String(parent.w.minutes || 0)
                label: page.t("Minuten gesprochen (Vorwoche ", "minutes spoken (week before ") + (parent.w.minutesBefore || 0) + ")"
            }
            KanteKpi { value: String(parent.w.days || 0); label: page.t("Übungstage", "days practised") }
            KanteKpi { value: String(parent.w.newItems || 0); label: page.t("neue Wörter und Wendungen", "new words and phrases") }
            KanteKpi {
                visible: parent.w.unaided !== undefined && parent.w.unaided !== null
                value: (parent.w.unaided || 0) + " %"
                label: page.t("ohne Hilfe verstanden", "understood without help")
                    + (parent.w.unaidedBefore !== undefined && parent.w.unaidedBefore !== null ? page.t(" (Vorwoche ", " (week before ") + parent.w.unaidedBefore + " %)" : "")
            }
        }
        Text {
            readonly property var examples: (page.stats.week || {}).newExamples || []
            visible: examples.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            text: page.t("Neu: ", "New: ") + examples.join("、")
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        // Progress per skill over the week (/LF604/), in words: what moved first.
        Text {
            readonly property var skills: (page.stats.week || {}).skills || []
            readonly property var moved: skills.filter(function (s) { return s.change !== "same" })
            visible: skills.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            text: moved.length > 0
                ? moved.map(function (s) { return s.text }).join(" · ")
                : page.t("Deine Fähigkeiten stehen etwa wie zu Beginn der Woche.", "Your skills are about where they were at the start of the week.")
            wrapMode: Text.Wrap
            color: KanteStyle.textColor
            font: KanteStyle.defaultFont
        }
        KanteSectionLabel {
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.topMargin: KanteStyle.unit(8)
            text: page.t("Zwölf Wochen", "Twelve weeks")
            rule: true
        }
        GridLayout {
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            columns: page.figureColumns
            columnSpacing: KanteStyle.unit(24)
            rowSpacing: KanteStyle.unit(12)
            KanteKpi { value: String(page.stats.minutes || 0); label: page.t("Minuten gesprochen", "minutes spoken") }
            KanteKpi { value: String(page.stats.days || 0); label: page.t("Übungstage", "days practised") }
            KanteKpi { value: String(page.stats.items || 0); label: page.t("Wörter und Wendungen", "words and phrases") }
            KanteKpi { value: String(page.stats.learnt || 0); label: page.t("sicher (3 Wochen +)", "solid (3 weeks +)") }
        }
        // Vocabulary per level and the kinds of mistakes over the same weeks (/LF610/).
        GridLayout {
            Layout.leftMargin: KanteStyle.unit(18)
            columns: page.figureColumns
            columnSpacing: KanteStyle.unit(24)
            rowSpacing: KanteStyle.unit(12)
            visible: (page.stats.vocab || []).length > 1
            Repeater {
                model: page.stats.vocab || []
                delegate: KanteKpi {
                    required property var modelData
                    value: String(modelData.count)
                    label: page.t("Wörter und Wendungen ", "words and phrases ") + modelData.level
                }
            }
        }
        // Minutes spoken per day over the twelve weeks: weekdays and months on the axes, the
        // minutes of a day on hover, the levels in the legend (charts carry their labels).
        Text {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Minuten gesprochen je Tag", "Minutes spoken per day")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
        }
        KanteCalendarHeatmap {
            Layout.leftMargin: KanteStyle.unit(18)
            weeks: page.heatWeeks
            // The backend's day, not the computer's: a held clock or an app left open overnight.
            endDate: page.dayOf(page.stats.heatEnd)
            levels: page.stats.heatDays || ({})
            tips: page.stats.heatTips || ({})
            locale: Qt.locale(Lang.pick(page.kaiwa.lang, "de_DE", "en_GB"))
            firstDayOfWeek: Locale.Monday
            Accessible.role: Accessible.Graphic
            Accessible.name: page.t("Minuten gesprochen je Tag in den letzten zwölf Wochen", "Minutes spoken per day over the last twelve weeks")
        }
        KanteLegend {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            model: (page.stats.heatScale || []).map(function (text, level) { return { color: KanteStyle.levelColor(level, 4), text: text } })
        }
        Item { implicitHeight: KanteStyle.unit(12) }
    }
}
