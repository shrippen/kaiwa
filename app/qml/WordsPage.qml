import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// "Deine Wörter" (/LF611/, F-7): every word and phrase of the review with its reading, meaning
// and the day it was last firm, searched and filtered. "Diese wiederholen" starts a review
// round of exactly what the list shows. The backend decides what is firm, what a search
// matches and what the round holds (`Wordbook`); the page shows the rows.
// "Anhören" says a word with the app's one `Hearing` (Main.qml); the text and the voice are the row's.
QQC2.ScrollView {
    id: page
    required property var kaiwa
    /** A round of the shown words is started: the window switches to the review tab. */
    signal reviewStarted()
    readonly property alias book: book
    Wordbook { id: book }
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }
    // The app's one `Hearing` (Main.qml): what is said, and the note when it cannot be.
    required property var hearing

    // {"filters": ["all", "unsure", "sure"], "rows": [...]}: the backend's view; the filters are
    // listed there (kaiwa-core `WordFilter`), the page only words them.
    readonly property var view: book.list.length > 0 ? JSON.parse(book.list) : ({ filters: [], rows: [] })
    readonly property var filters: view.filters
    property string filter: "all"
    readonly property string query: search.text
    // [{"text", "markup", "meaning", "sure", "lastSure", "voice"}]
    readonly property var rows: view.rows
    contentWidth: availableWidth

    function label(f) {
        return f === "unsure" ? t("unsicher", "unsure") : f === "sure" ? t("sicher", "firm") : t("alle", "all")
    }
    // "2026-12-18" as "18.12." (de) or "12/18" (en).
    function day(iso) {
        const p = iso.split("-")
        return p.length === 3 ? Lang.pick(kaiwa.lang, p[2] + "." + p[1] + ".", p[1] + "/" + p[2]) : ""
    }
    function find() { book.find(filter, query) }
    function repeat() {
        if (book.reviewThese(filter, query) > 0) {
            reviewStarted()
        }
    }
    onFilterChanged: find()
    onQueryChanged: find()
    // The words change with every talk: the list is read again when the tab is shown, and the
    // tutor translates the phrases without a meaning, one by one, while it is (/LF611/). Leaving
    // the tab stops the requests.
    function shown() {
        find()
        book.explainPhrases()
    }
    onVisibleChanged: if (visible) shown(); else book.stop()
    Component.onCompleted: if (visible) shown(); else find()

    ColumnLayout {
        width: page.availableWidth
        spacing: KanteStyle.unit(14)

        Item { implicitHeight: KanteStyle.unit(4) }
        KanteHeading {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Wörter", "Words")
            pageTitle: true
        }

        Flow {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            spacing: KanteStyle.unit(12)
            KanteTextField {
                id: search
                objectName: "search"
                width: Math.min(KanteStyle.unit(320), parent.width)
                placeholderText: page.t("Wort suchen", "Search a word")
                Accessible.name: page.t("Wort suchen", "Search a word")
            }
            Row {
                spacing: KanteStyle.unit(8)
                Repeater {
                    model: page.filters
                    KanteChip {
                        required property string modelData
                        objectName: "filter-" + modelData
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.label(modelData)
                        checkable: true
                        choice: true
                        checked: page.filter === modelData
                        onClicked: page.filter = modelData
                    }
                }
            }
        }

        QQC2.Label {
            objectName: "hearNote"
            visible: hearing.note.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            text: hearing.note
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }

        QQC2.Label {
            objectName: "phraseNote"
            visible: book.note.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            text: book.note
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }

        KanteCallout {
            objectName: "error"
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: book.error.length > 0
            kind: KanteCallout.Kind.Warn
            title: page.t("Wörter nicht geladen", "Words not loaded")
            text: book.error
        }

        KanteEmptyState {
            objectName: "empty"
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.rows.length === 0
            title: page.t("Keine Wörter", "No words")
            text: page.query.length > 0 || page.filter !== "all"
                ? page.t("Dazu gibt es nichts. Such anders oder nimm einen anderen Filter.", "Nothing matches. Search differently or pick another filter.")
                : page.t("Neue Wörter und deine Korrekturen sammeln sich hier nach jedem Gespräch.", "New words and your corrections collect here after each talk.")
        }

        KanteCard {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.rows.length > 0
            implicitHeight: list.implicitHeight + KanteStyle.unit(24)
            ColumnLayout {
                id: list
                anchors.fill: parent
                anchors.margins: KanteStyle.unit(12)
                spacing: KanteStyle.unit(10)
                Repeater {
                    objectName: "rows"
                    model: page.rows
                    RowLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: KanteStyle.unit(16)
                        KanteRubyText {
                            Layout.preferredWidth: KanteStyle.unit(180)
                            Layout.alignment: Qt.AlignVCenter
                            markup: modelData.markup
                            density: KanteRubyText.Density.All
                            font: KanteStyle.studyFont(KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.2))
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: KanteStyle.unit(2)
                            QQC2.Label {
                                Layout.fillWidth: true
                                visible: modelData.meaning.length > 0
                                text: modelData.meaning
                                wrapMode: Text.Wrap
                                font: KanteStyle.defaultFont
                                color: KanteStyle.textColor
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                text: modelData.lastSure.length > 0
                                    ? page.t("zuletzt sicher: ", "last firm: ") + page.day(modelData.lastSure)
                                    : page.t("noch nicht sicher", "not firm yet")
                                wrapMode: Text.Wrap
                                font: KanteStyle.smallFont
                                color: KanteStyle.mutedTextColor
                            }
                        }
                        KanteButton {
                            objectName: "listen"
                            Layout.alignment: Qt.AlignVCenter
                            size: KanteButton.Size.Small
                            text: page.t("Anhören", "Listen")
                            onClicked: hearing.say(modelData.markup, modelData.voice)
                        }
                    }
                }
            }
        }

        KanteButton {
            objectName: "repeat"
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Diese wiederholen", "Review these")
            emphasis: KanteButton.Emphasis.Primary
            enabled: page.rows.length > 0
            onClicked: page.repeat()
        }
        Item { implicitHeight: KanteStyle.unit(12) }
    }
}
