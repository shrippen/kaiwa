import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// One paper lantern a day of this week (/LF601/): lit where the day's goal was met, today's day
// in bold and named. Gamification only (/LF605/), the page hides it.
KanteCard {
    id: box
    objectName: "startLanterns"

    required property var kaiwa
    // `today` of the backend: the week (labels, minutes, met, today) and the goal.
    required property var today

    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    function minutes(n) { return n + (n === 1 ? t(" Minute", " minute") : t(" Minuten", " minutes")) }

    readonly property var week: today.week || ({ labels: [], minutes: [], met: [], today: -1 })
    // Cap, edge, body and stripes of the paper.
    readonly property var shape: [
        "...ccc...",
        "..ooooo..",
        ".obbbbbo.",
        "oosssssoo",
        "obbbbbbbo",
        "oosssssoo",
        "obbbbbbbo",
        "oosssssoo",
        ".obbbbbo.",
        "..ooooo..",
        "...ccc..."
    ]
    readonly property var litColors: ({ c: KanteStyle.mutedTextColor, o: KanteStyle.warningColor,
                                        b: KanteStyle.warningColor, s: KanteStyle.accentColor })
    readonly property var darkColors: ({ c: KanteStyle.disabledTextColor, o: KanteStyle.frameColor,
                                         b: KanteStyle.frameColor, s: KanteStyle.sunkenColor })

    implicitHeight: content.implicitHeight + KanteStyle.unit(32)

    ColumnLayout {
        id: content
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(16)
        spacing: KanteStyle.unit(8)

        KanteSectionLabel { text: box.t("Deine Laternen", "Your lanterns") }

        RowLayout {
            Layout.fillWidth: true
            spacing: 0

            Repeater {
                model: box.week.labels
                delegate: ColumnLayout {
                    id: lantern
                    objectName: "lantern"

                    required property int index
                    required property string modelData
                    readonly property bool lit: box.week.met[index] === true
                    readonly property bool current: index === box.week.today
                    readonly property string reading: modelData
                        + (current ? box.t(", heute", ", today") : "") + ": "
                        + box.minutes(box.week.minutes[index])
                        + (lit ? box.t(", Ziel erreicht", ", goal met") : "")

                    // Spread over the card, not too far apart in a wide one.
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.maximumWidth: KanteStyle.unit(64)
                    spacing: KanteStyle.unit(4)

                    Accessible.role: Accessible.StaticText
                    Accessible.name: reading
                    QQC2.ToolTip.visible: hover.hovered
                    QQC2.ToolTip.text: reading
                    HoverHandler { id: hover }

                    KantePixelSprite {
                        Layout.alignment: Qt.AlignHCenter
                        rows: box.shape
                        dot: KanteStyle.unit(4)
                        colors: lantern.lit ? box.litColors : box.darkColors
                    }
                    QQC2.Label {
                        objectName: "lanternDay"
                        Layout.alignment: Qt.AlignHCenter
                        text: lantern.modelData
                        font.family: KanteStyle.smallFont.family
                        font.pointSize: KanteStyle.smallFont.pointSize
                        font.bold: lantern.current
                        font.underline: lantern.current
                        color: lantern.current ? KanteStyle.strongTextColor : KanteStyle.mutedTextColor
                        Accessible.ignored: true
                    }
                }
            }
        }

        // What lights one, and where today stands. Past days count by the goal they had then.
        QQC2.Label {
            readonly property int spoken: box.today.goalSpoken || 0
            readonly property string goal: box.minutes(box.today.goalValue || 0)

            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
            text: box.t("Leuchtet, wenn das Tagesziel geschafft ist. Heute: " + spoken + " von " + goal + ".",
                        "Lights up when the daily goal is met. Today: " + spoken + " of " + goal + ".")
        }
    }
}
