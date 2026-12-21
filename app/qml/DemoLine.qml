import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The demo build's one slim line over a talk (D-4): recorded answers, and the way to the
// tutor settings. No warning stripes: the demo is not a fault.
Rectangle {
    id: line

    property string lang: "de"
    /** The learner wants another tutor: the page leaves for the settings. */
    signal tutorRequested()
    function t(de, en) { return Lang.pick(lang, de, en) }

    // Dark on the bright dark-theme colour, light on the darkened light one (as KanteBanner).
    readonly property color ink: KanteStyle.light ? KanteStyle.onStateColor : KanteStyle.accentForegroundColor

    color: KanteStyle.warningColor
    implicitHeight: Math.max(KanteStyle.heightLarge, row.implicitHeight + KanteStyle.unit(16))

    TextMetrics {
        id: said
        font: KanteStyle.defaultFont
        text: line.t("aufgezeichnete Antworten ·", "recorded answers ·")
    }

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(14)
        anchors.rightMargin: KanteStyle.unit(14)
        anchors.topMargin: KanteStyle.unit(8)
        anchors.bottomMargin: KanteStyle.unit(8)
        spacing: KanteStyle.unit(8)

        Text {
            text: "DEMO"
            color: line.ink
            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
        }
        Text {
            Layout.fillWidth: true
            // As wide as its words need, so the link follows it; narrower, it wraps.
            Layout.maximumWidth: said.width + KanteStyle.unit(2)
            text: said.text
            wrapMode: Text.Wrap
            color: line.ink
            font: KanteStyle.defaultFont
        }
        // A text button, so keys, focus and a screen reader's press come with it.
        QQC2.AbstractButton {
            id: link
            text: line.t("Tutor wählen →", "Choose a tutor →")
            padding: 0
            Accessible.role: Accessible.Link
            onClicked: line.tutorRequested()
            contentItem: Text {
                text: link.text
                color: line.ink
                font.family: KanteStyle.defaultFont.family
                font.pointSize: KanteStyle.defaultFont.pointSize
                font.bold: true
                font.underline: true
            }
            background: Rectangle {
                color: "transparent"
                border.width: link.visualFocus ? 2 : 0
                border.color: KanteStyle.focusColor
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
        }
        Item { Layout.fillWidth: true }
    }
}
