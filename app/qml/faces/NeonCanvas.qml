import QtQuick
import "neon.js" as Neon
import "shapes.js" as Shapes

// The "Leuchtlinie" look of one face, drawn at the item's own size (/LF118/). It paints when
// `refresh` says so; Face.qml holds the rig and the clock.
Canvas {
    id: canvas

    property var rig: null
    /** The character from faces/cast.js. */
    property var character: null

    function refresh() { requestPaint() }

    renderStrategy: Canvas.Immediate
    renderTarget: Canvas.Image
    onCharacterChanged: requestPaint()
    onWidthChanged: requestPaint()
    onPaint: {
        const c = getContext("2d")
        c.clearRect(0, 0, width, height)
        if (!rig || !character) {
            return
        }
        c.save()
        c.scale(width / Shapes.SIZE, height / Shapes.SIZE)
        Neon.draw(c, rig, character)
        c.restore()
    }
}
