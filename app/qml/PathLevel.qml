import QtQuick
import QtQuick.Layouts
import Kante

// One level of the neighbourhood (/LF600/, /LF119/): header with the done count and a bar, then
// its units as houses on a way that runs as a snake. The houses are made in the way's order, so
// Tab and screen readers follow the way, not the screen.
//
//   [1] . . [2] . . [3]
//                    :
//   [6] . . [5] . . [4]
//    :
//   [7]
ColumnLayout {
    id: level

    required property var levelData
    required property string lang
    required property int columns
    required property string selected
    // The page's scrolled area: how far, how high, and whether pictures may move.
    required property real scrolled
    required property real viewHeight
    required property bool lively

    signal chosen(string id)
    signal entered(var unit)
    signal confirmed()
    // The learner reached a house.
    signal reached()

    readonly property var units: levelData.units
    readonly property int gap: KanteStyle.unit(40)

    function houseOf(state) {
        for (let i = 0; i < houses.count; i++) {
            if (units[i].state === state) {
                return houses.itemAt(i)
            }
        }
        return null
    }

    // Whether a house lies in the view, or within `margin` views of it.
    function inView(top, height, margin) {
        const at = y + way.y + top
        const extra = margin * viewHeight
        return visible && at + height > scrolled - extra && at < scrolled + viewHeight + extra
    }

    spacing: KanteStyle.unit(12)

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
    GridLayout {
        id: way
        Layout.fillWidth: true
        Layout.topMargin: KanteStyle.unit(8)
        columns: level.columns
        columnSpacing: level.gap
        rowSpacing: level.gap

        Repeater {
            id: houses
            model: level.units
            delegate: PathHouse {
                id: house
                required property var modelData
                required property int index
                readonly property int row: Math.floor(index / level.columns)
                readonly property int step: index % level.columns
                // Every other row runs from right to left.
                readonly property bool back: row % 2 === 1
                readonly property bool turns: step === level.columns - 1
                readonly property bool last: index === level.units.length - 1

                unit: modelData
                lang: level.lang
                Layout.row: row
                Layout.column: back ? level.columns - 1 - step : step
                Layout.preferredWidth: Math.floor((level.width - (level.columns - 1) * level.gap) / level.columns)
                Layout.fillHeight: true
                Layout.alignment: Qt.AlignTop
                selected: level.selected === unit.id
                near: level.inView(y, height, 1)
                moving: current && level.lively && level.inView(y, height, 0)
                onChosen: level.chosen(unit.id)
                onEntered: level.entered(unit)
                onConfirmed: level.confirmed()
                onActiveFocusChanged: if (activeFocus) { level.reached() }

                // Along the row, at the picture's middle.
                PathRoad {
                    visible: !house.last && !house.turns
                    x: house.back ? -level.gap : house.width
                    y: Math.floor((house.width / 2 - height) / 2)
                    width: level.gap
                    height: dot
                }
                // Down at the row's end, below the words.
                PathRoad {
                    visible: !house.last && house.turns
                    x: Math.floor((house.width - width) / 2)
                    y: house.implicitHeight
                    width: dot
                    height: house.height + level.gap - y
                }
            }
        }
    }
}
