.pragma library
.import "colors.js" as Colors
.import "shapes.js" as Shapes
.import "hair.js" as Hair
.import "outfit.js" as Outfit

// Look 7, "Leuchtlinie": the character as glowing tubes in its own colour on a dark ground,
// the voice running through the shoulders. Drawn in the 400 x 400 space of shapes.js.
// `pen` is what every part needs: { c: context, rig, h: character, color }.

// A glowing tube: two soft halos, the colour, a light core.
function glow(pen, path, width, tint) {
    const c = pen.c
    const color = tint || pen.color
    c.save()
    c.globalCompositeOperation = "lighter"
    Shapes.stroke(c, path, Colors.alpha(color, 0.08 + pen.rig.amp * 0.09), width * 6)
    Shapes.stroke(c, path, Colors.alpha(color, 0.2 + pen.rig.amp * 0.12), width * 2.7)
    Shapes.stroke(c, path, color, width)
    Shapes.stroke(c, path, Colors.alpha(Colors.mix(color, Colors.tokens.fg0, 0.55), 0.8), width * 0.4)
    c.restore()
}

// Hides what lies behind the shape, with a breath of colour.
function cut(pen, path, tint) {
    Shapes.fill(pen.c, path, Colors.tokens.bgVoid)
    Shapes.fill(pen.c, path, Colors.alpha(tint || pen.color, 0.055))
}

// The colour, lifted where it would be too dark for a line.
function visibleColor(pen, color, share) {
    return Colors.luminance(color) < 0.28 ? Colors.mix(pen.color, Colors.tokens.fg0, share) : color
}

// The dark ground with the character's light on it, brighter with the voice.
function ground(pen) {
    const c = pen.c
    c.fillStyle = Colors.tokens.bgVoid
    c.fillRect(0, 0, Shapes.SIZE, Shapes.SIZE)
    const light = c.createRadialGradient(200, 190, 10, 200, 190, 215)
    light.addColorStop(0, Colors.alpha(pen.color, 0.11 + pen.rig.amp * 0.15))
    light.addColorStop(1, Colors.alpha(pen.color, 0))
    c.fillStyle = light
    c.fillRect(0, 0, Shapes.SIZE, Shapes.SIZE)
}

// Height of the shoulder line at x: flat by the neck, then falling to the edge.
function shoulderY(pen, x) {
    const half = pen.h.man ? 128 : 106
    const d = Math.abs(x - 200)
    const slope = Shapes.clamp((d - 30) / (half - 30), 0, 1)
    const fall = 40 * Math.pow(slope, 1.5) + Shapes.clamp((d - half) / 14, 0, 1) * 34
    return 302 + pen.rig.breath * 1.5 + fall + Math.max(0, d - half - 14) * 0.06
}

// The voice as two waves that travel outwards along the shoulders.
function wave(pen, x) {
    const d = Math.abs(x - 200)
    const rig = pen.rig
    return Math.sin(d * 0.11 - rig.t * 15) * rig.amp * 13 * Shapes.clamp((d - 44) / 40, 0, 1)
        + Math.sin(d * 0.23 - rig.t * 22) * rig.amp * 4 * Shapes.clamp((d - 60) / 40, 0, 1)
}

function shoulders(pen) {
    const edge = Shapes.outline()
    const body = Shapes.outline()
    body.moveTo(0, 410)
    for (let x = 0; x <= Shapes.SIZE; x += 3) {
        const y = shoulderY(pen, x) + wave(pen, x)
        if (x === 0) {
            edge.moveTo(x, y)
        } else {
            edge.lineTo(x, y)
        }
        body.lineTo(x, y)
    }
    body.lineTo(Shapes.SIZE, 410)
    cut(pen, body)
    glow(pen, edge, 2.8)
}

// A bun or knot with its twist.
function tuft(pen, knot) {
    const [x, y, radius] = knot
    const round = Shapes.ellipse(x, y, radius - 2, radius - 2)
    cut(pen, round)
    glow(pen, round, 2.6)
    glow(pen, `M${x - 15},${y + 5}C${x - 14},${y - 16} ${x + 14},${y - 18} ${x + 15},${y}C${x + 14},${y + 13} ${x - 3},${y + 11} ${x - 2},${y - 1}`, 1.5)
}

function backHair(pen, hair) {
    Shapes.atDepth(pen.c, pen.rig, -22, function () {
        Shapes.mirrored(pen.c, pen.h.flip, function () {
            if (hair.tuft) {
                tuft(pen, hair.tuft)
            }
            cut(pen, hair.back)
            if (hair.outlined) {
                glow(pen, hair.back, 2.3)
            }
        })
    })
}

function neckAndClothes(pen) {
    const c = pen.c
    const w = Shapes.neckWidth(pen.h)
    c.save()
    c.translate(0, -Shapes.NECK_LIFT)
    cut(pen, Shapes.neck(pen.h))
    glow(pen, `M${-w},98L${-w - 2},136M${w},98L${w + 2},136`, 2.2)
    for (const s of Outfit.clothes(pen.h)) {
        if (!s.stroke) {
            cut(pen, s.path, s.color)
        }
        glow(pen, s.path, s.stroke ? 2.4 : 1.9, visibleColor(pen, s.color, 0.25))
    }
    c.restore()
}

function ears(pen) {
    const w = pen.h.w
    Shapes.atDepth(pen.c, pen.rig, -14, function () {
        for (const side of [-1, 1]) {
            const ear = `M${side * (w - 2)},0C${side * (w + 15)},-6 ${side * (w + 13)},28 ${side * (w - 3)},30`
            cut(pen, ear)
            glow(pen, ear, 2)
        }
    })
}

// The face's ground; its line is the jaw only, the whole outline on a bald head.
function face(pen) {
    Shapes.atDepth(pen.c, pen.rig, 0, function () {
        const drop = pen.rig.open * 8
        const whole = Shapes.faceOutline(pen.h, drop)
        cut(pen, whole, pen.h.skin)
        glow(pen, pen.h.hairStyle === "bald" ? whole : Shapes.jawLine(pen.h, drop), 3)
    })
}

// Dots along the jaw.
function stubble(pen) {
    Shapes.atDepth(pen.c, pen.rig, 20, function () {
        for (let i = 0; i < 26; i++) {
            const a = 0.12 + (i % 13) / 12 * (Math.PI - 0.24)
            const row = 1 - Math.floor(i / 13) * 0.16
            const dot = Shapes.ellipse(Math.cos(a) * (pen.h.jaw + 6) * row, 48 + Math.sin(a) * 38 * row, 1.3, 1.3)
            Shapes.fill(pen.c, dot, Colors.alpha(pen.color, 0.75))
        }
    })
}

// What lies under the eyes: ear rings and the beard.
function lowExtras(pen, list) {
    for (const s of list.filter(function (x) { return x.z <= Outfit.BEARD_DEPTH })) {
        Shapes.atDepth(pen.c, pen.rig, s.z, function () {
            if (s.z !== Outfit.BEARD_DEPTH) {
                glow(pen, s.path, 2, s.color)
                return
            }
            Shapes.fill(pen.c, s.path, Colors.alpha(pen.color, 0.1))
            glow(pen, s.path, 2, Colors.mix(pen.color, Colors.tokens.fg0, 0.2))
        })
    }
    if (pen.h.extras.stub) {
        stubble(pen)
    }
}

// One open eye: the lash line, then iris and pupil clipped to the white.
function openEye(pen, side, openness) {
    const c = pen.c
    const rig = pen.rig
    const up = (pen.h.man ? 12 : 14.5) * openness
    const down = up * 0.62 * (1 - rig.squint * 1.25)
    const white = `M-16,1C-8.8,${-up * 1.25 + 1} 8,${-up * 1.3} 16,${-side}C8,${down + 1} -8,${down + 2} -16,1Z`
    glow(pen, `M-17,1.6C-8.8,${-up * 1.25 + 1} 8,${-up * 1.3} 17,${-side}`, 3)
    const x = rig.gx * 5
    const y = rig.gy * 3 - 1
    Shapes.inside(c, white, function () {
        Shapes.fill(c, Shapes.ellipse(x, y, 6.6, 7.6), Colors.alpha(pen.color, 0.32))
        glow(pen, Shapes.ellipse(x, y, 6, 7), 2.4)
        Shapes.fill(c, Shapes.ellipse(x, y, 3.2, 3.8), Colors.mix(pen.color, Colors.tokens.fg0, 0.75))
    })
    if (!pen.h.man) {
        glow(pen, `M${side * 16},-1L${side * 21},-6`, 2.2)
    }
}

// A shut eye curves up when smiling, down when blinking.
function shutEye(pen) {
    const squint = pen.rig.squint
    const y = 1 + squint * 2
    glow(pen, `M-14,${y}Q0,${squint > 0.3 ? -7 : 5} 14,${y}`, 3.2)
}

function blushStrokes(pen, side) {
    const c = pen.c
    c.globalAlpha = (pen.rig.blush - 0.5) * 2.4
    for (let i = -1; i < 2; i++) {
        glow(pen, `M${side * 13 + i * 7 + 2},25L${side * 13 + i * 7 - 2},32`, 1.8, Colors.tokens.redBright)
    }
}

function eye(pen, side) {
    const c = pen.c
    const rig = pen.rig
    const openness = rig.lid * (1 - rig.squint * 0.5)
    c.save()
    c.translate(side * 32, 6)
    if (openness < 0.2 || rig.squint > 0.55) {
        shutEye(pen)
    } else {
        openEye(pen, side, openness)
    }
    if (rig.blush > 0.5) {
        blushStrokes(pen, side)
    }
    c.restore()
}

function brow(pen, side) {
    const c = pen.c
    const rig = pen.rig
    const lift = (side < 0 ? rig.browL : rig.browR) * 7
    c.save()
    c.translate(side * 33, -20 - lift)
    c.rotate(side * (-0.06 + rig.knit * 0.14))
    glow(pen, "M-14,2Q0,-7 14,2", pen.h.man ? 4 : 2.6)
    c.restore()
}

// The mouth from the rig: wider when smiling, rounder for o and u.
function mouthPaths(rig) {
    const scale = 1.08
    const half = scale * (17 * (0.78 + 0.42 * rig.wide - 0.5 * rig.round) + rig.smile * 5 * (1 - rig.round * 0.6))
    const height = scale * 24 * rig.open
    const corner = scale * rig.smile * (6 - rig.open * 2)
    const up = -height * 0.22 + corner * 0.55
    const low = height * 1.15 + corner * 1.2
    return {
        gap: rig.open > 0.06,
        open: `M${-half},${-corner}C${-half * 0.5},${up} ${half * 0.5},${up} ${half},${-corner}C${half * 0.82},${low} ${-half * 0.82},${low} ${-half},${-corner}Z`,
        closed: `M${-half},${-corner}Q0,${corner * 1.5 + 0.5} ${half},${-corner}`
    }
}

function mouth(pen) {
    const c = pen.c
    const rig = pen.rig
    const lips = pen.h.man ? pen.color : Colors.mix(Colors.tokens.redBright, Colors.tokens.fg0, 0.12)
    Shapes.atDepth(c, rig, 27, function () {
        c.translate(0, pen.h.chin < 84 ? 52 : 57)
        const m = mouthPaths(rig)
        if (!m.gap) {
            glow(pen, m.closed, 3.2, lips)
            return
        }
        Shapes.fill(c, m.open, Colors.alpha(lips, 0.34 * rig.amp + 0.1))
        glow(pen, m.open, 3, lips)
    })
}

// Eyes, brows, nose, mouth.
function features(pen) {
    const c = pen.c
    Shapes.atDepth(c, pen.rig, 24, function () {
        for (const side of [-1, 1]) {
            eye(pen, side)
            brow(pen, side)
        }
    })
    Shapes.atDepth(c, pen.rig, 36, function () {
        glow(pen, pen.h.man ? "M5,4Q17,29 1,33" : "M4,14Q12,30 1,32", 2.2)
    })
    mouth(pen)
}

function wrinklesAndGlasses(pen) {
    const c = pen.c
    if (pen.h.old) {
        Shapes.atDepth(c, pen.rig, 27, function () {
            glow(pen, "M-33,34Q-39,46 -32,56M33,34Q39,46 32,56M-56,8L-62,4M-56,13L-63,13M56,8L62,4M56,13L63,13", 1.3)
        })
    }
    if (!pen.h.glasses) {
        return
    }
    const rim = Colors.mix(pen.color, Colors.tokens.fg0, 0.45)
    Shapes.atDepth(c, pen.rig, 30, function () {
        for (const side of [-1, 1]) {
            const frame = Shapes.outline()
            if (pen.h.extras.gr) {
                frame.circle(side * 33, 6, 21)
            } else {
                frame.roundRect(side * 33 - 22, -11, 44, 34, 9)
            }
            glow(pen, frame, 2.1, rim)
        }
        glow(pen, "M-12,2Q0,-3 12,2", 2.1, rim)
    })
}

// Is the point inside one of the other curls?
function covered(curls, own, x, y) {
    return curls.some(function (u, i) { return i !== own && Math.hypot(x - u[0], y - u[1]) < u[2] - 0.5 })
}

// The outer edge of the curls: the parts of each circle no other circle covers.
function curlOutline(curls) {
    const edge = Shapes.outline()
    const STEPS = 40
    curls.forEach(function (curl, i) {
        let drawing = false
        for (let a = 0; a <= STEPS; a++) {
            const angle = a / STEPS * Shapes.TAU
            const x = curl[0] + Math.cos(angle) * curl[2]
            const y = curl[1] + Math.sin(angle) * curl[2]
            const hidden = covered(curls, i, x, y)
            if (!hidden && !drawing) {
                edge.moveTo(x, y)
            } else if (!hidden) {
                edge.lineTo(x, y)
            }
            drawing = !hidden
        }
    })
    return edge
}

function frontShape(pen, hair) {
    if (!hair.curls) {
        cut(pen, hair.front)
        glow(pen, hair.front, 2.8)
        return
    }
    for (const q of hair.curls) {
        Shapes.fill(pen.c, Shapes.ellipse(q[0], q[1], q[2], q[2]), Colors.tokens.bgVoid)
    }
    glow(pen, curlOutline(hair.curls), 2.8)
}

function frontHair(pen, hair) {
    Shapes.atDepth(pen.c, pen.rig, 15, function () {
        Shapes.mirrored(pen.c, pen.h.flip, function () {
            frontShape(pen, hair)
            Shapes.inside(pen.c, hair.front, function () {
                // Every second strand: all of them would be too bright.
                hair.lines.forEach(function (l, i) {
                    if (i % 2) {
                        glow(pen, l, 1.5)
                    }
                })
            })
            if (hair.side) {
                glow(pen, hair.side, 1.8)
            }
        })
    })
}

function topExtras(pen, list) {
    for (const s of list.filter(function (x) { return x.z > Outfit.BEARD_DEPTH })) {
        Shapes.atDepth(pen.c, pen.rig, s.z, function () {
            const color = visibleColor(pen, s.color, 0.3)
            if (!s.stroke) {
                cut(pen, s.path, color)
            }
            glow(pen, s.path, s.stroke ? s.width * 0.5 : 2.2, color)
        })
    }
}

// The whole picture; the caller scales the context to 400 x 400.
function draw(c, rig, h) {
    const pen = { c: c, rig: rig, h: h, color: h.neon }
    const hair = Hair.shape(h, rig.lag * 1.3)
    const extras = Outfit.extras(h)
    ground(pen)
    shoulders(pen)
    Shapes.onHead(c, rig, 184, function () {
        backHair(pen, hair)
        neckAndClothes(pen)
        ears(pen)
        face(pen)
        lowExtras(pen, extras)
        features(pen)
        wrinklesAndGlasses(pen)
        if (!h.extras.cap) {
            frontHair(pen, hair)
        }
        topExtras(pen, extras)
    })
}
