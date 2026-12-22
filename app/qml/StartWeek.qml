import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// Last week on Mondays (/LF612/): the minutes spoken, the new words, the kind of mistake that
// fell most and a line of the character spoken with most. The backend decides whether the card
// shows and what is in it (`today.cards.weekReview`, null otherwise); "Ausblenden" hides it until
// the next Monday, as the setting `weekHidden` with the card's day. A figure the week did not bring is left out; the line is gone with
// gamification off (/LF605/).
KanteCard {
    id: card
    required property var kaiwa
    // `today.cards.weekReview`: { day, minutes, newWords, fell, line }.
    property var info
    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    visible: !!info
    barColor: KanteStyle.warningColor
    implicitHeight: box.implicitHeight + KanteStyle.unit(36)

    ColumnLayout {
        id: box
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(18)
        spacing: KanteStyle.unit(10)

        RowLayout {
            Layout.fillWidth: true
            KanteSectionLabel {
                Layout.fillWidth: true
                text: card.t("Letzte Woche", "Last week")
            }
            KanteButton {
                objectName: "weekHide"
                size: KanteButton.Size.Small
                emphasis: KanteButton.Emphasis.Quiet
                text: card.t("Ausblenden", "Hide")
                onClicked: card.kaiwa.setSetting("weekHidden", String(card.info.day))
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(24)
            KanteKpi {
                objectName: "weekMinutes"
                visible: !!card.info && card.info.minutes !== null
                value: card.info && card.info.minutes !== null ? String(card.info.minutes) : ""
                label: card.t("min", "min")
            }
            KanteKpi {
                objectName: "weekWords"
                visible: !!card.info && card.info.newWords !== null
                value: card.info && card.info.newWords !== null ? String(card.info.newWords) : ""
                label: card.t("neue Wörter", "new words")
            }
            QQC2.Label {
                objectName: "weekFell"
                visible: !!card.info && !!card.info.fell
                text: card.info && card.info.fell ? card.info.fell.text : ""
                wrapMode: Text.Wrap
                font: KanteStyle.defaultFont
                color: KanteStyle.textColor
            }
        }

        ColumnLayout {
            objectName: "weekLine"
            visible: !!card.info && !!card.info.line
            Layout.fillWidth: true
            spacing: KanteStyle.unit(2)
            QQC2.Label {
                objectName: "weekLineText"
                Layout.fillWidth: true
                text: card.info && card.info.line ? card.info.line.text : ""
                wrapMode: Text.Wrap
                font: KanteStyle.studyFont()
                color: KanteStyle.textColor
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: card.info && card.info.line ? card.info.line.name : ""
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
            }
        }
    }
}
