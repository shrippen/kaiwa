import QtQuick
import Kante

// The road between two houses, scenery of the neighbourhood like the houses' pictures: small
// squares along its longer side.
Item {
    id: road

    readonly property int dot: KanteStyle.unit(8)
    readonly property int step: 2 * dot
    readonly property bool upright: height > width
    readonly property int count: Math.max(0, Math.floor(((upright ? height : width) + dot) / step))
    // What the squares leave over, shared by both ends.
    readonly property int lead: Math.floor(((upright ? height : width) - count * step + dot) / 2)

    Accessible.ignored: true

    Repeater {
        model: road.count
        delegate: Rectangle {
            required property int index
            x: road.upright ? Math.floor((road.width - road.dot) / 2) : road.lead + index * road.step
            y: road.upright ? road.lead + index * road.step : Math.floor((road.height - road.dot) / 2)
            width: road.dot
            height: road.dot
            color: KanteStyle.frameColor
        }
    }
}
