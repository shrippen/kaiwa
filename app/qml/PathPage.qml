import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import "lang.js" as Lang

// The learning path as „Dein Viertel“ (Lastenheft /LF600/, /LF220/, /LF119/): one section per
// level, named „N5 · A1“ and oriented on JLPT and the JF Standard, never a JLPT course (Q-03);
// each unit is a house (PathLevel.qml), the selected one shows in a bar below (PathBar.qml). The
// view (kaiwa-backend `path`) does the grouping; this page only shows it.
Item {
    id: page
    required property var kaiwa
    property bool windowActive: Window.active
    signal talk(string scenario)
    signal showTab(string view)
    // This unit's due items, not all of them.
    function review(unit) {
        kaiwa.openReview(unit)
        showTab("review")
    }
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }

    // What a double click on a house does is the view's: a review or a talk.
    function enter(unit) {
        if (!unit.open) {
            return
        }
        if (unit.open.review) {
            review(unit.open.review)
            return
        }
        talk(unit.open.scenario)
    }

    readonly property var levels: kaiwa.path.length > 0 ? JSON.parse(kaiwa.path) : []
    readonly property var learner: kaiwa.learner.length > 0 ? JSON.parse(kaiwa.learner) : ({})
    readonly property var units: levels.reduce((all, l) => all.concat(l.units), [])
    // Until the learner picks a house, the current one.
    property string picked: ""
    readonly property var selected: units.find(u => u.id === picked)
        || units.find(u => u.state === "current") || units[0] || null

    // Three columns from this page width, two from the next, else one.
    readonly property int columns: width >= KanteStyle.unit(860) ? 3 : width >= KanteStyle.unit(560) ? 2 : 1
    readonly property int margin: KanteStyle.unit(18)
    readonly property bool low: height < KanteStyle.unit(500)
    // A picture may move in an active window with motion on (as in Face.qml).
    readonly property bool lively: visible && windowActive && KanteStyle.motion
        && Kirigami.Units.longDuration > 0

    // The current house stays in view until the learner moves or picks.
    property bool following: true
    // A finished unit moves the learner on, and the page with them.
    readonly property string here: units.find(u => u.state === "current")?.id ?? ""
    onHereChanged: {
        picked = ""
        following = true
        Qt.callLater(showCurrent)
    }
    function showCurrent() {
        if (!following) {
            return
        }
        const flick = scroll.contentItem
        for (let i = 0; i < sections.count; i++) {
            const house = sections.itemAt(i)?.houseOf("current")
            if (!house || house.height <= 0) {
                continue
            }
            const top = house.mapToItem(flick.contentItem, 0, 0).y
            const end = Math.max(0, flick.contentHeight - flick.height)
            flick.contentY = top + house.height + margin <= flick.height ? 0 : Math.min(end, top - margin)
            return
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        QQC2.ScrollView {
            id: scroll
            objectName: "pathScroll"
            Layout.fillWidth: true
            Layout.fillHeight: true
            contentWidth: availableWidth

            ColumnLayout {
                id: column
                width: scroll.availableWidth
                spacing: KanteStyle.unit(14)

                Item { implicitHeight: KanteStyle.unit(4) }
                KanteHeading {
                    Layout.leftMargin: page.margin
                    text: page.t("Dein Viertel", "Your neighbourhood")
                    pageTitle: true
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.leftMargin: page.margin
                    Layout.rightMargin: page.margin
                    wrapMode: Text.Wrap
                    color: KanteStyle.textColor
                    text: page.t("Jede Einheit ist ein Haus. Wo Licht brennt, kannst du hinein.",
                                 "Each unit is a house. Where a light is on, you can go in.")
                }

                // Far ahead of the material: offer to skip (/LF215/).
                KanteCallout {
                    Layout.fillWidth: true
                    Layout.leftMargin: page.margin
                    Layout.rightMargin: page.margin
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
                    id: sections
                    model: page.levels
                    delegate: PathLevel {
                        required property var modelData
                        levelData: modelData
                        lang: page.kaiwa.lang
                        columns: page.columns
                        selected: page.selected ? page.selected.id : ""
                        scrolled: scroll.contentItem.contentY
                        viewHeight: scroll.height
                        lively: page.lively
                        Layout.fillWidth: true
                        Layout.leftMargin: page.margin
                        Layout.rightMargin: page.margin
                        onChosen: id => {
                            page.following = false
                            page.picked = id
                        }
                        onEntered: unit => page.enter(unit)
                        onConfirmed: bar.item.focusFirst()
                        onReached: page.following = false
                    }
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.leftMargin: page.margin
                    Layout.rightMargin: page.margin
                    wrapMode: Text.Wrap
                    font: KanteStyle.smallFont
                    color: KanteStyle.mutedTextColor
                    text: page.t("Die Stufen orientieren sich an JLPT und JF-Standard.",
                                 "The levels are oriented on the JLPT and the JF Standard.")
                }
                Item { implicitHeight: KanteStyle.unit(12) }
            }
        }

        Loader {
            id: bar
            Layout.fillWidth: true
            Layout.margins: KanteStyle.unit(8)
            active: !!page.selected
            visible: active
            sourceComponent: PathBar {
                unit: page.selected
                lang: page.kaiwa.lang
                low: page.low
                onTalk: scenario => page.talk(scenario)
                onReview: unit => page.review(unit)
            }
        }
    }

    Connections {
        target: scroll.contentItem
        function onContentHeightChanged() { Qt.callLater(page.showCurrent) }
        function onHeightChanged() { Qt.callLater(page.showCurrent) }
        function onMovementStarted() { page.following = false }
    }
    Connections {
        target: scroll.QQC2.ScrollBar.vertical
        function onPressedChanged() { page.following = false }
    }
    KanteFocusFollow { flickable: scroll.contentItem }
}
