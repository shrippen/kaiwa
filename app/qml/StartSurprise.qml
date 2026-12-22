import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The surprise (/LF609/): at most once a day, while the daily goal is open, a short talk with a
// character who is not named, on what the learner knows. The backend decides when it shows
// (`today.cards.surprise`, null otherwise); "Antworten" starts the talk the offer names; the backend takes the offer then.
KanteCard {
    id: card
    required property var kaiwa
    // `today.cards.surprise`: { talk, minutes }; the talk is what the page starts, as for a scenario.
    property var info
    signal answered(string talk)
    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    visible: !!info
    barColor: KanteStyle.infoColor
    implicitHeight: box.implicitHeight + KanteStyle.unit(36)

    ColumnLayout {
        id: box
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(18)
        spacing: KanteStyle.unit(8)

        KanteSectionLabel {
            objectName: "surpriseTitle"
            text: card.t("Jemand spricht dich an", "Someone speaks to you") + " · " + (card.info ? card.info.minutes : 0) + " min"
        }
        QQC2.Label {
            Layout.fillWidth: true
            text: card.t("aus Einheiten, die du kennst", "from units you know")
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }
        KanteButton {
            objectName: "surpriseAnswer"
            text: card.t("Antworten", "Answer")
            emphasis: KanteButton.Emphasis.Primary
            onClicked: card.answered(card.info.talk)
        }
    }
}
