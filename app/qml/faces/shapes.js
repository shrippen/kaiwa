.pragma library

// Canvas helpers both looks share. Heads are drawn in a 400 x 400 space: x = 0 is the middle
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
// The head rolls around the chin, not around the eyes.
var ROLL_PIVOT = 80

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
    moveTo(x, y) { this.d += `M${x},${y}` }
    lineTo(x, y) { this.d += `L${x},${y}` }
    circle(x, y, radius) { this.d += ellipse(x, y, radius, radius) }
    roundRect(x, y, w, h, q) {
        this.d += `M${x + q},${y}H${x + w - q}Q${x + w},${y} ${x + w},${y + q}V${y + h - q}`
            + `Q${x + w},${y + h} ${x + w - q},${y + h}H${x + q}Q${x},${y + h} ${x},${y + h - q}`
            + `V${y + q}Q${x},${y} ${x + q},${y}Z`
    }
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
// head turns (yaw) or nods (pitch).
function atDepth(c, pose, depth, draw) {
    c.save()
    c.translate(Math.sin(pose.yaw) * depth, pose.pitch * depth)
    c.scale(Math.cos(pose.yaw * 1.3), 1)
    draw()
    c.restore()
}

// The head's own space: placed at height `y`, breathing, bobbing and rolled around the chin.
function onHead(c, pose, y, draw) {
    c.save()
    c.translate(SIZE / 2, y + pose.bob + pose.breath * 0.9)
    c.scale(HEAD_SCALE, HEAD_SCALE)
    c.translate(0, ROLL_PIVOT)
    c.rotate(pose.roll)
    c.translate(0, -ROLL_PIVOT)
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

// The whole face; `drop` lowers the chin while the mouth is open.
function faceOutline(h, drop) {
    const w = h.w
    const j = h.jaw
    const chin = h.chin + drop
    const top = h.top
    return `M${-w},-8C${-w},${top * 0.88} ${-w * 0.6},${top} 0,${top}C${w * 0.6},${top} ${w},${top * 0.88} ${w},-8`
        + `C${w},34 ${j + 16},${chin - 20} ${j * 0.55},${chin - 3}Q0,${chin + 6} ${-j * 0.55},${chin - 3}`
        + `C${-j - 16},${chin - 20} ${-w},34 ${-w},-8Z`
}

// The lower edge of the face only: cheeks and chin as one open line.
function jawLine(h, drop) {
    const w = h.w
    const j = h.jaw
    const chin = h.chin + drop
    return `M${-w},0C${-w},34 ${-j - 16},${chin - 20} ${-j * 0.55},${chin - 3}Q0,${chin + 6} ${j * 0.55},${chin - 3}`
        + `C${j + 16},${chin - 20} ${w},34 ${w},0`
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
