import QtQuick
import Kante

// A small pixel drawing made of rectangles: one string per row, one letter per dot, each letter a
// colour in `colors`; "." stays empty. E.g. rows ["a.a", ".b."] with colors { a: …, b: … }.
Item {
    id: sprite

    property var rows: []
    property var colors: ({})
    property int dot: KanteStyle.unit(3)

    // Runs of one letter become one rectangle: [{ x, y, length, key }].
    readonly property var runs: {
        const all = []
        rows.forEach((row, y) => {
            // QML's JavaScript has no matchAll.
            const run = /([^.])\1*/g
            for (let hit = run.exec(row); hit; hit = run.exec(row)) {
                all.push({ x: hit.index, y: y, length: hit[0].length, key: hit[1] })
            }
        })
        return all
    }

    implicitWidth: rows.length > 0 ? rows[0].length * dot : 0
    implicitHeight: rows.length * dot
    Accessible.ignored: true

    Repeater {
        model: sprite.runs
        delegate: Rectangle {
            required property var modelData
            x: modelData.x * sprite.dot
            y: modelData.y * sprite.dot
            width: modelData.length * sprite.dot
            height: sprite.dot
            color: sprite.colors[modelData.key]
        }
    }
}
