import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// One level of the learning path as a way (Lastenheft /LF600/, /LF119/): a vertical line joins
// the units. A done unit is one line with a check mark, the current (and any open) unit a
// card with its talks as buttons, its due-review badge and the image of its place, the locked
// ones one line „+ 6 gesperrt: …“ that opens to each with its condition. Done, current and
// locked differ in sign and word, never only in colour. The view (kaiwa-backend `path`)
// delivers header, progress, states, badges, places and conditions; this only shows them.
ColumnLayout {
    id: level
    required property var levelData
    required property string lang
    signal talk(string scenario)
    signal review(string unit)

    // Where the app keeps the place images (app/assets/places.qrc).
    readonly property string placeDir: "qrc:/kaiwa/places/"
    readonly property var shown: levelData.units.filter(u => !u.folded)
    readonly property var hidden: levelData.units.filter(u => u.folded)
    property bool expanded: false
    function t(de, en) { return Lang.pick(lang, de, en) }
    function place(name) { return name ? placeDir + name + ".svg" : "" }
    // What a click on a unit line does is the view's: a review or a talk.
    function activate(unit) {
        var open = unit.open
        if (!open) { return }
        if (open.review) { level.review(open.review) } else { level.talk(open.scenario) }
    }

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        visible: level.levelData.header.length > 0
        text: level.levelData.header
        rule: true
    }
    KanteProgressBar {
        Layout.fillWidth: true
        value: level.levelData.progress
        Accessible.name: level.levelData.header
    }

    // The way: the line runs behind the markers of all rows.
    Item {
        Layout.fillWidth: true
        implicitHeight: way.implicitHeight

        Rectangle {
            x: KanteStyle.unit(11)
            width: KanteStyle.unit(2)
            height: parent.height - KanteStyle.unit(24)
            y: KanteStyle.unit(12)
            color: KanteStyle.ruleColor
        }
        ColumnLayout {
            id: way
            width: parent.width
            spacing: KanteStyle.unit(10)

            Repeater {
                model: level.shown
                delegate: PathStop {
                    required property var modelData
                    Layout.fillWidth: true
                    unit: modelData
                    host: level
                }
            }
            RowLayout {
                Layout.fillWidth: true
                visible: level.hidden.length > 0
                spacing: KanteStyle.unit(8)

                PathMarker { kind: "locked" }
                KanteListRow {
                    Layout.fillWidth: true
                    overflow: KanteListRow.Overflow.Wrap
                    text: (level.expanded ? "▾ " : "▸ ") + level.t("+ " + level.hidden.length + " gesperrt: ",
                                                                   "+ " + level.hidden.length + " locked: ")
                          + level.levelData.foldedNames
                    Accessible.name: text
                    onClicked: level.expanded = !level.expanded
                }
            }
            Repeater {
                model: level.expanded ? level.hidden : []
                delegate: RowLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    PathMarker { kind: "locked" }
                    KanteListRow {
                        Layout.fillWidth: true
                        overflow: KanteListRow.Overflow.Wrap
                        text: modelData.number + " · " + modelData.title
                        subtitle: level.t("gesperrt: ", "locked: ") + modelData.note
                    }
                }
            }
        }
    }
}
