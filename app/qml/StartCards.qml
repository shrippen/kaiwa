import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// The sentence of the day and the character who waits (/LF607/): one line of the content in
// data/scenarios, picked by the backend (`today.cards`). The meaning shows on a click; the
// line is said with the character's voice. No points in here, so they stay with gamification
// off (/LF605/).
ColumnLayout {
    id: cards
    required property var kaiwa
    // `today.cards` of the backend: { sentence, waiting }, or undefined without a next scenario.
    property var info
    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    readonly property var sentence: info ? info.sentence : undefined
    readonly property var waiting: info ? info.waiting : undefined
    // Another sentence comes with a hidden meaning.
    onSentenceChanged: meaning.visible = false

    spacing: KanteStyle.unit(14)

    Hearing {
        id: hearing
    }
    // A talk loads its own voice; this one goes.
    function release() { hearing.release() }
    // The voice stays loaded for the next click; it goes after the idle time of the profile
    // (/LL012/), as the conversation's does.
    Timer {
        interval: 60000
        running: true
        repeat: true
        onTriggered: hearing.idle()
    }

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
                    onClicked: hearing.say(cards.sentence.markup, cards.sentence.voice)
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
                visible: hearing.note.length > 0
                Layout.fillWidth: true
                text: hearing.note
                wrapMode: Text.Wrap
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
            }
        }
    }

    KanteCard {
        Layout.fillWidth: true
        visible: !!cards.waiting
        implicitHeight: waitingBox.implicitHeight + KanteStyle.unit(36)
        ColumnLayout {
            id: waitingBox
            anchors.fill: parent
            anchors.margins: KanteStyle.unit(18)
            spacing: KanteStyle.unit(8)
            KanteSectionLabel { text: cards.t("Wartet auf dich", "Waiting for you") }
            RowLayout {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(14)
                // The place of the character's face (D-5): until then the first sign of the name.
                Rectangle {
                    objectName: "waitingFace"
                    Layout.alignment: Qt.AlignTop
                    implicitWidth: KanteStyle.unit(64)
                    implicitHeight: KanteStyle.unit(64)
                    color: KanteStyle.tint1Color
                    Text {
                        anchors.centerIn: parent
                        text: cards.waiting ? cards.waiting.name.charAt(0) : ""
                        font: KanteStyle.studyFont()
                        color: KanteStyle.mutedTextColor
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(6)
                    KanteHeading { level: 3; text: cards.waiting ? cards.waiting.name : "" }
                    KanteRubyText {
                        objectName: "waitingText"
                        Layout.fillWidth: true
                        markup: cards.waiting ? cards.waiting.markup : ""
                        density: KanteRubyText.Density.All
                        font: KanteStyle.studyFont()
                    }
                    KanteButton {
                        objectName: "waitingListen"
                        size: KanteButton.Size.Small
                        text: cards.t("Anhören", "Listen")
                        onClicked: hearing.say(cards.waiting.markup, cards.waiting.voice)
                    }
                }
            }
        }
    }
}
