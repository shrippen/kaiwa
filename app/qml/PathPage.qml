import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The learning path (Lastenheft /LF600/, /LF220/, /LF119/): one section per level, named
// „N5 · A1“ and oriented on JLPT and the JF Standard, never a JLPT course (Q-03); each is a way
// (PathLevel.qml). The view (kaiwa-backend `path`) does the grouping; this page only shows it.
QQC2.ScrollView {
    id: page
    required property var kaiwa
    signal talk(string scenario)
    signal showTab(string view)
    // This unit's due items, not all of them.
    function review(unit) {
        kaiwa.openReview(unit)
        showTab("review")
    }
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }

    readonly property var levels: kaiwa.path.length > 0 ? JSON.parse(kaiwa.path) : []
    readonly property var learner: kaiwa.learner.length > 0 ? JSON.parse(kaiwa.learner) : ({})
    contentWidth: availableWidth

    ColumnLayout {
        width: page.availableWidth
        spacing: KanteStyle.unit(14)

        Item { implicitHeight: KanteStyle.unit(4) }
        KanteHeading {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Lernpfad", "Learning path")
            pageTitle: true
        }
        QQC2.Label {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: page.t("Die Stufen orientieren sich an JLPT und JF-Standard.",
                         "The levels are oriented on the JLPT and the JF Standard.")
        }

        // Far ahead of the material: offer to skip (/LF215/).
        KanteCallout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.learner.offerSkip === true
            kind: KanteCallout.Kind.Ok
            title: page.t("Das fällt dir leicht", "This comes easy to you")
            text: page.t("Die letzten drei Gespräche liefen fast fehlerfrei. Du kannst die aktuelle Einheit überspringen.",
                         "Your last three talks went almost without a slip. You can skip the current unit.")
            // The offer can be taken (T-08): the unit counts as done, the path goes on.
            KanteButton {
                visible: !!page.learner.skipUnit
                text: page.learner.skipUnit
                    ? page.t("„" + page.learner.skipUnit.title + "“ überspringen", "Skip “" + page.learner.skipUnit.title + "”")
                    : ""
                onClicked: page.kaiwa.skipUnit(page.learner.skipUnit.id)
            }
        }

        Repeater {
            model: page.levels
            delegate: PathLevel {
                required property var modelData
                levelData: modelData
                lang: page.kaiwa.lang
                Layout.fillWidth: true
                Layout.leftMargin: KanteStyle.unit(18)
                Layout.rightMargin: KanteStyle.unit(18)
                onTalk: scenario => page.talk(scenario)
                onReview: unit => page.review(unit)
            }
        }
        Item { implicitHeight: KanteStyle.unit(12) }
    }
}
