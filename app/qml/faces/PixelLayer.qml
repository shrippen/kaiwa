import QtQuick
import QtQuick.Window

// One 50 x 50 layer of the pixel portrait, scaled to the face's size. The canvas is made 50 device
// pixels wide whatever the screen's scale, so a dot is a dot.
Canvas {
    id: layer

    /** The side of the face in the page. */
    property real side: 0
    /** Draws into the context; set by PixelCanvas. */
    property var draw: null
    /** What the picture depends on; "" repaints on every refresh. */
    property string key: ""

    function refresh(next) {
        if (next !== undefined && next === key) {
            return
        }
        key = next ?? ""
        requestPaint()
    }

    readonly property int grid: 50
    readonly property real ratio: Screen.devicePixelRatio

    width: grid / ratio
    height: width
    scale: side / width
    transformOrigin: Item.TopLeft
    // Hard dots from 100 px up; below that a dot is too small to drop.
    smooth: side < 100
    antialiasing: false
    renderStrategy: Canvas.Immediate
    renderTarget: Canvas.Image
    onRatioChanged: requestPaint()
    onPaint: {
        if (draw) {
            const c = getContext("2d")
            c.save()
            // The drawing counts in dots.
            c.scale(1 / ratio, 1 / ratio)
            draw(c)
            c.restore()
        }
    }
}
