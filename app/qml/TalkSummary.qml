import QtQuick
import QtQuick.Layouts
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang
import "record.js" as Record
import "stamps.js" as Stamps

// The end of a talk (/LF310/) as a look back (/LF608/): the sentences that worked without
// help, the character's goodbye, the daily goal, a new stamp (/LF613/), then the figures and
// corrections and the ways on. What counts is the backend's; a part without content is absent.
ColumnLayout {
    id: end

    /** The talk (`Conversation`), its `summary` and `recorded` views parsed. */
    required property var conv
    property var summary: null
    property var recorded: null
    property string lang: "de"

    /** Another talk, the one the path offers. */
    signal nextTalk(string scenario)
    /** Back to the start page. */
    signal toToday()

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property bool shown: conv.finished && summary !== null
    readonly property var look: shown && recorded !== null ? recorded : ({})
    readonly property var unaided: look.unaided || []
    readonly property var figure: conv.figure.length > 0 ? JSON.parse(conv.figure) : ({})
    readonly property string farewell: look.farewell || ""
    readonly property var goal: look.goal || null
    readonly property var stamp: look.stamp || null
    readonly property string next: look.next || ""
    // How far the daily goal is, and the same as drawn: it fills once.
    readonly property real fraction: goal ? goal.fraction : 0
    property real fill: 0
    // A mark on the summary records the talk anew; the goodbye is not said again.
    property bool saidGoodbye: false

    // How a stamp lands: from larger and turned; it rests straight, so its dots stay sharp.
    readonly property real stampFrom: 1.6
    readonly property real stampTurn: -14

    onShownChanged: if (!shown) saidGoodbye = false
    onFarewellChanged: {
        if (farewell.length === 0 || saidGoodbye) {
            return
        }
        saidGoodbye = true
        // Later: the last reply is queued first, and the goodbye waits for it.
        if (conv.voiceOn && conv.voice.length > 0) {
            Qt.callLater(conv.sayFarewell, farewell)
        }
    }
    onFractionChanged: {
        filling.stop()
        if (!KanteStyle.animate) {
            fill = fraction
            return
        }
        filling.from = fill
        filling.to = fraction
        filling.start()
    }
    // By its place, so a new record of the same talk does not land it again.
    readonly property string stampPlace: stamp ? stamp.place : ""
    onStampPlaceChanged: {
        if (stampPlace.length === 0) {
            return
        }
        Qt.callLater(land)
    }
    function land() {
        if (!stamp) {
            return
        }
        stampNote.Accessible.announce(stampNote.text, Accessible.Polite)
        if (KanteStyle.animate) {
            landing.restart()
        }
    }

    NumberAnimation {
        id: filling
        target: end
        property: "fill"
        duration: 2 * KanteStyle.durationSlow
        easing.type: Easing.OutCubic
    }
    ParallelAnimation {
        id: landing
        readonly property int time: KanteStyle.duration + KanteStyle.durationFast
        NumberAnimation { target: mark; property: "scale"; from: end.stampFrom; to: 1; duration: landing.time; easing.type: Easing.InCubic }
        NumberAnimation { target: mark; property: "opacity"; from: 0; to: 1; duration: landing.time }
        NumberAnimation { target: mark; property: "rotation"; from: end.stampTurn; to: 0; duration: landing.time }
    }

    spacing: KanteStyle.unit(10)

    KanteHeading { text: end.t("Bilanz", "Summary"); level: 2 }

    GridLayout {
        id: opening
        readonly property bool wide: end.width >= KanteStyle.unit(560)
        Layout.fillWidth: true
        columnSpacing: KanteStyle.unit(18)
        rowSpacing: KanteStyle.unit(10)

        ColumnLayout {
            Layout.row: opening.wide ? 0 : 1
            Layout.column: 0
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            spacing: KanteStyle.unit(10)

            ColumnLayout {
                objectName: "unaided"
                visible: end.unaided.length > 0
                Layout.fillWidth: true
                spacing: KanteStyle.unit(6)
                Text {
                    Layout.fillWidth: true
                    text: end.t("Das hast du heute ohne Hilfe gesagt:", "You said this today without help:")
                    color: KanteStyle.strongTextColor
                    font: KanteStyle.defaultFont
                    wrapMode: Text.Wrap
                }
                Repeater {
                    model: end.unaided
                    delegate: KanteRubyText {
                        required property var modelData
                        Layout.fillWidth: true
                        segments: modelData.segments
                        density: KanteRubyText.Density.All
                        font: KanteStyle.studyFont()
                    }
                }
            }

            RowLayout {
                objectName: "farewell"
                visible: end.farewell.length > 0
                Layout.fillWidth: true
                spacing: KanteStyle.unit(10)
                Face {
                    Layout.alignment: Qt.AlignTop
                    face: end.figure.face || ""
                    mood: "happy"
                    lang: end.lang
                }
                KanteSpeechBubble {
                    Layout.fillWidth: true
                    Accessible.role: Accessible.StaticText
                    Accessible.name: end.figure.name || ""
                    KanteRubyText {
                        Layout.fillWidth: true
                        Layout.preferredWidth: lineWidth()
                        markup: end.farewell
                        density: KanteRubyText.Density.All
                        font: KanteStyle.studyFont()
                    }
                }
            }

            // Today's lantern, as on the start page: it lights up once the bar is full.
            RowLayout {
                objectName: "goal"
                visible: end.goal !== null
                Layout.fillWidth: true
                spacing: KanteStyle.unit(14)
                Lantern {
                    objectName: "goalLantern"
                    lit: end.goal !== null && end.goal.met && end.fill >= end.fraction
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(4)
                    Text {
                        Layout.fillWidth: true
                        text: {
                            if (!end.goal) {
                                return ""
                            }
                            if (!end.goal.met) {
                                return end.goal.spoken + end.t(" von ", " of ") + end.goal.value + end.t(" Minuten", " minutes")
                            }
                            const days = end.goal.streak === 1 ? end.t("1 Tag in Folge", "1 day in a row")
                                : end.goal.streak + end.t(" Tage in Folge", " days in a row")
                            return end.t("Tagesziel erreicht", "Daily goal reached") + (end.goal.streak > 0 ? " · " + days : "")
                        }
                        color: KanteStyle.textColor
                        font: KanteStyle.defaultFont
                        wrapMode: Text.Wrap
                    }
                    KanteProgressBar {
                        objectName: "goalBar"
                        Layout.fillWidth: true
                        Layout.maximumWidth: KanteStyle.unit(320)
                        value: end.fill
                        Accessible.role: Accessible.ProgressBar
                        Accessible.name: end.t("Tagesziel", "Daily goal")
                    }
                }
            }
        }

        ColumnLayout {
            objectName: "newStamp"
            visible: end.stamp !== null
            // Beside what is said, or before it: it lands in view.
            Layout.row: 0
            Layout.column: opening.wide ? 1 : 0
            Layout.fillWidth: !opening.wide
            Layout.minimumWidth: opening.wide ? KanteStyle.unit(180) : 0
            Layout.alignment: Qt.AlignTop
            spacing: KanteStyle.unit(8)
            KantePixelSprite {
                id: mark
                objectName: "stampMark"
                Layout.alignment: Qt.AlignHCenter
                rows: Stamps.rows(end.stampPlace)
                colors: ({ i: KanteStyle.negativeTextColor })
                dot: KanteStyle.unit(4)
            }
            Text {
                id: stampNote
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: end.stamp ? end.t("Neuer Stempel: ", "New stamp: ") + end.stamp.name : ""
                color: KanteStyle.strongTextColor
                font: KanteStyle.defaultFont
                wrapMode: Text.Wrap
            }
        }
    }

    // V-05: the marks of the talk above stay possible and correct the saved talk.
    Text {
        Layout.fillWidth: true
        visible: Record.hint(end.recorded) !== "none"
        text: Record.hint(end.recorded) === "kept"
            ? end.t("Markiert, die Aufzeichnung bleibt.", "Marked; the record stays.")
            : end.t("„Falsch erkannt“ und „Widersprechen“ oben korrigieren das gespeicherte Gespräch.", "“Misheard” and “Dispute” above correct the saved talk.")
        color: KanteStyle.mutedTextColor
        font: KanteStyle.smallFont
        wrapMode: Text.Wrap
    }
    RowLayout {
        spacing: KanteStyle.unit(28)
        KanteKpi { label: end.t("Ziele", "Goals"); value: end.summary ? end.summary.goalsMet + " / " + end.summary.goalsTotal : "" }
        KanteKpi { label: end.t("Gesprochen", "Spoken"); value: end.summary ? String(end.summary.spoken) : "" }
        KanteKpi { label: end.t("Getippt", "Typed"); value: end.summary ? String(end.summary.typed) : "" }
        KanteKpi { label: end.t("Hilfen", "Helps"); value: end.summary ? String(end.summary.helps) : "" }
    }
    Repeater {
        model: end.summary ? end.summary.top : []
        delegate: KanteHintCard {
            required property var modelData
            Layout.fillWidth: true
            compact: true
            tier: modelData.tier === "red" ? KanteHintCard.Tier.Red
                : modelData.tier === "yellow" ? KanteHintCard.Tier.Yellow
                : modelData.tier === "blue" ? KanteHintCard.Tier.Blue : KanteHintCard.Tier.None
            tierText: modelData.tierText
            meta: modelData.meta
            titleItem: KanteDiffText { parts: modelData.parts }
        }
    }
    Text {
        Layout.fillWidth: true
        visible: end.summary && end.summary.review.length > 0
        text: end.t("In die Wiederholung: ", "Into the review: ") + (end.summary ? end.summary.review.join(" · ") : "")
        color: KanteStyle.mutedTextColor
        font: KanteStyle.defaultFont
        wrapMode: Text.Wrap
    }
    // What the session did for the learning model (/LF310/, /LF603/; XP only with
    // gamification, /LF605/).
    RowLayout {
        visible: end.recorded !== null
        spacing: KanteStyle.unit(28)
        KanteKpi { label: end.t("Minuten", "Minutes"); value: end.recorded ? String(end.recorded.minutes) : "" }
        KanteKpi { label: end.t("Neu zum Wiederholen", "New to review"); value: end.recorded ? String(end.recorded.newItems) : "" }
        KanteKpi {
            visible: Record.hasXp(end.recorded)
            label: "XP"
            value: Record.hasXp(end.recorded) ? String(end.recorded.xp) : ""
        }
    }
    Repeater {
        model: end.recorded ? end.recorded.xpWhy : []
        delegate: Text {
            required property var modelData
            Layout.fillWidth: true
            text: modelData
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
            wrapMode: Text.Wrap
        }
    }
    Text {
        Layout.fillWidth: true
        visible: end.recorded !== null && !!end.recorded.change
        text: end.recorded && end.recorded.change ? end.recorded.change : ""
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
        wrapMode: Text.Wrap
    }
    Text {
        Layout.fillWidth: true
        visible: end.recorded !== null && end.recorded.scenarioDone === true
        text: end.t("Dieses Gespräch ist auf dem Lernpfad erledigt.", "This talk is done on the learning path.")
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
        wrapMode: Text.Wrap
    }

    // Wraps under each other where the page is narrow.
    Flow {
        Layout.fillWidth: true
        Layout.topMargin: KanteStyle.unit(8)
        spacing: KanteStyle.unit(10)
        KanteButton {
            visible: end.next.length > 0
            // A talk is done after two good rounds: until then the path offers it again.
            text: end.next === end.conv.scenario ? end.t("Noch einmal", "Once more") : end.t("Nächstes Gespräch", "Next talk")
            emphasis: KanteButton.Emphasis.Primary
            onClicked: end.nextTalk(end.next)
        }
        KanteButton {
            text: end.t("Zurück zu Heute", "Back to today")
            emphasis: end.next.length > 0 ? KanteButton.Emphasis.Normal : KanteButton.Emphasis.Primary
            onClicked: end.toToday()
        }
    }
}
