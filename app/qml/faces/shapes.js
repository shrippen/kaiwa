.pragma library

// Canvas helpers of the faces. Heads are drawn in a 400 x 400 space: x = 0 is the middle
// of the face, y = 0 the height of the eyes' bridge; see `onHead` for where that lands.
//
//     +------------- 400 -+
//     |       top         |
//     |     ( eyes )      |   onHead: (200, y) is the head's origin, scaled by HEAD_SCALE
//     |       chin        |
//     |  ____neck____     |   outfit: neck and clothes hang NECK_LIFT higher than the head
//     | /   bust     \    |
//     +-------------------+

var SIZE = 400
var HEAD_SCALE = 1.14
var NECK_LIFT = 22
var TAU = Math.PI * 2

function clamp(value, low, high) {
    return Math.max(low, Math.min(high, value))
}

// SVG path of an ellipse; radii never collapse to nothing.
function ellipse(x, y, rx, ry) {
    const a = Math.max(0.1, rx)
    const b = Math.max(0.1, ry)
    return `M${x - a},${y}A${a},${b} 0 1 1 ${x + a},${y}A${a},${b} 0 1 1 ${x - a},${y}Z`
}

// A path built step by step, as an SVG string (Qt's Canvas has no Path2D).
class Outline {
    constructor() { this.d = "" }
    circle(x, y, radius) { this.d += ellipse(x, y, radius, radius) }
    toString() { return this.d }
}

function outline() {
    return new Outline()
}

function fill(c, path, color) {
    c.path = String(path)
    c.fillStyle = color
    c.fill()
}

function stroke(c, path, color, width) {
    c.strokeStyle = color
    c.lineWidth = width
    c.lineCap = "round"
    c.lineJoin = "round"
    c.path = String(path)
    c.stroke()
}

// Runs `draw` clipped to the path.
function inside(c, path, draw) {
    c.save()
    c.path = String(path)
    c.clip()
    draw()
    c.restore()
}

// A layer of the head at `depth`: the further from the neck's axis, the more it moves when the
// head turns (yaw).
function atDepth(c, pose, depth, draw) {
    c.save()
    c.translate(Math.sin(pose.yaw) * depth, 0)
    c.scale(Math.cos(pose.yaw * 1.3), 1)
    draw()
    c.restore()
}

// The head's own space, placed at height `y`.
function onHead(c, y, draw) {
    c.save()
    c.translate(SIZE / 2, y)
    c.scale(HEAD_SCALE, HEAD_SCALE)
    draw()
    c.restore()
}

// Every second character wears hair mirrored.
function mirrored(c, flip, draw) {
    c.save()
    if (flip) {
        c.scale(-1, 1)
    }
    draw()
    c.restore()
}

// The whole face.
function faceOutline(h) {
    const w = h.w
    const j = h.jaw
    const chin = h.chin
    const top = h.top
    return `M${-w},-8C${-w},${top * 0.88} ${-w * 0.6},${top} 0,${top}C${w * 0.6},${top} ${w},${top * 0.88} ${w},-8`
        + `C${w},34 ${j + 16},${chin - 20} ${j * 0.55},${chin - 3}Q0,${chin + 6} ${-j * 0.55},${chin - 3}`
        + `C${-j - 16},${chin - 20} ${-w},34 ${-w},-8Z`
}

function neckWidth(h) {
    return h.man ? 33 : 25
}

function neck(h) {
    const w = neckWidth(h)
    return `M${-w},50L${-w - 3},138Q0,168 ${w + 3},138L${w},50Z`
}

// Shoulders and chest, in canvas space; `drop` moves them down.
function bust(h, drop) {
    const y = 256 + drop
    const w = h.man ? 146 : 122
    const x = function (offset) { return SIZE / 2 + offset }
    return `M${x(-w)},420C${x(-w)},${y - 14} ${x(-w * 0.74)},${y - 34} ${x(-36)},${y - 56}L${x(36)},${y - 56}`
        + `C${x(w * 0.74)},${y - 34} ${x(w)},${y - 14} ${x(w)},420Z`
}
