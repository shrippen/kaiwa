import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The sentence of the day (/LF607/): one line of the content in data/scenarios, picked by the
// backend (`today.cards`). The meaning shows on a click; the line is said with the character's
// voice. No points in here, so they stay with gamification
// off (/LF605/).
ColumnLayout {
    id: cards
    required property var kaiwa
    // `today.cards` of the backend: { sentence, … }, or undefined without a next scenario.
    property var info
    // The app's one `Hearing` (Main.qml).
    required property var hearing
    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    readonly property var sentence: info ? info.sentence : undefined
    // "Listen" was pressed here last, so its note belongs here.
    property bool asked: false
    // Another sentence comes with a hidden meaning.
    onSentenceChanged: meaning.visible = false

    spacing: KanteStyle.unit(14)

    KanteCard {
        Layout.fillWidth: true
        visible: !!cards.sentence
        implicitHeight: sentenceBox.implicitHeight + KanteStyle.unit(36)
        ColumnLayout {
            id: sentenceBox
            anchors.fill: parent
            anchors.margins: KanteStyle.unit(18)
            spacing: KanteStyle.unit(8)
            KanteSectionLabel { text: cards.t("Satz des Tages", "Sentence of the day") }
            KanteRubyText {
                objectName: "sentenceText"
                Layout.fillWidth: true
                markup: cards.sentence ? cards.sentence.markup : ""
                density: KanteRubyText.Density.All
                font: KanteStyle.studyFont()
            }
            RowLayout {
                spacing: KanteStyle.unit(8)
                KanteButton {
                    objectName: "sentenceListen"
                    size: KanteButton.Size.Small
                    text: cards.t("Anhören", "Listen")
                    onClicked: {
                        cards.asked = true
                        hearing.say(cards.sentence.markup, cards.sentence.voice)
                    }
                }
                KanteButton {
                    objectName: "sentenceMeaningButton"
                    size: KanteButton.Size.Small
                    emphasis: KanteButton.Emphasis.Quiet
                    visible: !meaning.visible
                    text: cards.t("Bedeutung zeigen", "Show meaning")
                    onClicked: meaning.visible = true
                }
            }
            QQC2.Label {
                id: meaning
                objectName: "sentenceMeaning"
                visible: false
                Layout.fillWidth: true
                text: cards.sentence ? cards.sentence.meaning : ""
                wrapMode: Text.Wrap
                font: KanteStyle.defaultFont
                color: KanteStyle.textColor
            }
            QQC2.Label {
                objectName: "sentenceFrom"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
                text: !cards.sentence ? "" : cards.sentence.from === "next"
                    ? cards.t("aus der nächsten Einheit: ", "from the next unit: ") + cards.sentence.unit
                    : cards.t("aus einem früheren Gespräch: ", "from an earlier talk: ") + cards.sentence.title
            }
            QQC2.Label {
                objectName: "sentenceNote"
                visible: cards.asked && hearing.note.length > 0
                Layout.fillWidth: true
                text: hearing.note
                wrapMode: Text.Wrap
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
            }
        }
    }
}
