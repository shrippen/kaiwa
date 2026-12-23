import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang
import "stamps.js" as Stamps

// The stamp book (/LF613/): a stamp per place, like those of Japanese railway stations. An
// earned one is in red ink with the place's word, the others are faint with their talks
// counted. Absent without stamps in the view (gamification off, /LF605/).
ColumnLayout {
    id: book
    objectName: "stampBook"

    // The app object (`kaiwa`), for the profile view's `stamps`.
    required property var kaiwa

    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }
    readonly property var stamps: (kaiwa.profile.length > 0 ? JSON.parse(kaiwa.profile).stamps : null) || []
    // A cell is a stamp with room for the name under it.
    readonly property real cellWidth: KanteStyle.unit(112)
    readonly property real faint: 0.4

    // Drawn at the first look: the app builds its pages ahead, and the stamps are many dots.
    property bool seen: false
    onVisibleChanged: seen = seen || visible
    Component.onCompleted: seen = visible

    visible: stamps.length > 0
    spacing: KanteStyle.unit(10)

    KanteSectionLabel {
        Layout.fillWidth: true
        Layout.topMargin: KanteStyle.unit(8)
        text: book.t("Stempel", "Stamps")
        rule: true
    }
    QQC2.Label {
        Layout.fillWidth: true
        text: book.t("Einen Stempel gibt es, wenn alle Gespräche an einem Ort erledigt sind.", "A stamp comes when all talks at a place are done.")
        wrapMode: Text.Wrap
        font: KanteStyle.smallFont
        color: KanteStyle.mutedTextColor
    }
    QQC2.Label {
        readonly property int earned: book.stamps.filter(s => s.earned).length
        Layout.fillWidth: true
        text: earned + book.t(" von ", " of ") + book.stamps.length + book.t(" Stempeln", " stamps")
        wrapMode: Text.Wrap
        font: KanteStyle.defaultFont
        color: KanteStyle.textColor
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)
        Repeater {
            model: book.seen ? book.stamps : []
            delegate: ColumnLayout {
                id: cell
                required property var modelData
                width: book.cellWidth
                spacing: KanteStyle.unit(4)

                // One reading per stamp.
                Accessible.role: Accessible.StaticText
                Accessible.name: modelData.name + ", " + (modelData.earned
                    ? book.t("Stempel erhalten", "stamp earned")
                    : modelData.done + book.t(" von ", " of ") + modelData.total + book.t(" Gesprächen erledigt", " talks done"))

                KantePixelSprite {
                    Layout.alignment: Qt.AlignHCenter
                    rows: Stamps.rows(cell.modelData.place)
                    colors: ({ i: cell.modelData.earned ? KanteStyle.negativeTextColor : KanteStyle.mutedTextColor })
                    opacity: cell.modelData.earned ? 1 : book.faint
                }
                KanteRubyText {
                    visible: cell.modelData.earned
                    Layout.alignment: Qt.AlignHCenter
                    Layout.preferredWidth: Math.min(lineWidth(), book.cellWidth)
                    markup: cell.modelData.markup
                    density: KanteRubyText.Density.All
                    Accessible.ignored: true
                }
                Text {
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: cell.modelData.name
                    color: cell.modelData.earned ? KanteStyle.textColor : KanteStyle.mutedTextColor
                    font: KanteStyle.defaultFont
                    wrapMode: Text.Wrap
                    Accessible.ignored: true
                }
                Text {
                    visible: !cell.modelData.earned
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: cell.modelData.done + book.t(" von ", " of ") + cell.modelData.total
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.smallFont
                    Accessible.ignored: true
                }
            }
        }
    }
}
