.pragma library
.import "colors.js" as Colors
.import "shapes.js" as Shapes
.import "hair.js" as Hair
.import "outfit.js" as Outfit

// Look 10, "Pixelporträt": a 50 x 50 picture in three layers, scaled up by the page.
//   backdrop   the character's ground and the voice's level meter
//   portrait   head, hair and clothes: the 400 x 400 shapes rasterised onto the grid without
//              antialiasing, so only their own colours appear; the slow part, redrawn only when
//              `portraitKey` changes
//   features   eyes, brows, nose and mouth, set dot by dot on top

var GRID = 50
// Bands of the ground from top to bottom.
var BANDS = 6
// Meter columns on each side of the middle.
var BARS = 25

function dot(c, x, y, w, h, color) {
    c.fillStyle = color
    c.fillRect(x, y, w, h)
}

// ── Backdrop ─────────────────────────────────────────────────────────────

// Changes when the backdrop's picture would: the meter moves about 11 times a second.
function backdropKey(rig, h) {
    return h.id + (rig.amp > 0.01 ? ":" + Math.floor(rig.t * 11) + ":" + Math.round(rig.amp * 20) : "")
}

// Darker at the top, with a dithered edge between the bands.
function bands(c, h) {
    const dark = Colors.mix(h.ground, Colors.tokens.bgVoid, 0.62)
    for (let y = 0; y < GRID; y++) {
        const t = Math.floor(y / GRID * BANDS) / BANDS
        dot(c, 0, y, GRID, GRID - y, Colors.mix(dark, h.ground, t))
        if (y % 8 !== 7) {
            continue
        }
        const next = Colors.mix(dark, h.ground, Math.min(1, t + 1 / BANDS))
        for (let x = y % 16 === 7 ? 0 : 1; x < GRID; x += 2) {
            dot(c, x, y, 1, 1, next)
        }
    }
}

function meter(c, rig, h) {
    const color = Colors.alpha(h.neon, 0.55)
    for (let i = 0; i < BARS; i++) {
        const swing = Math.abs(Math.sin(i * 1.3 + Math.floor(rig.t * 11) * 0.9))
        const v = Math.round(rig.amp * (2 + 9 * swing) * Shapes.clamp((i - 6) / 8, 0, 1))
        if (v > 0) {
            dot(c, BARS - 1 - i, GRID - v, 1, v, color)
            dot(c, BARS + i, GRID - v, 1, v, color)
        }
    }
}

function backdrop(c, rig, h) {
    c.clearRect(0, 0, GRID, GRID)
    bands(c, h)
    meter(c, rig, h)
}

// ── Portrait ─────────────────────────────────────────────────────────────

// The rig in the steps a 50 pixel head can show: a still neck, the head turned in thirteenths.
function steps(rig) {
    return {
        yaw: Math.round(rig.yaw * 13) / 13, lag: Math.round(rig.lag / 6) * 6,
        pitch: 0, roll: 0, bob: 0, breath: 0,
        nod: nods(rig), up: rig.breath > 0.3 ? 1 : 0,
        blush: rig.blush > 0.6 ? 2 : rig.blush > 0.3 ? 1 : 0
    }
}

// A stressed syllable moves the head down one dot.
function nods(rig) {
    return rig.amp - rig.slow > 0.3 ? 1 : 0
}

function portraitKey(rig, h) {
    const s = steps(rig)
    return [h.id, s.yaw, s.lag, s.nod, s.up, s.blush].join(":")
}

// The tones of one portrait.
function tones(h) {
    const c = Colors.tokens
    return {
        shade: Colors.mix(h.skin, c.redFaded, 0.2),
        hairShade: Colors.mix(h.hair, c.bgVoid, h.blackHair ? 0.5 : 0.38),
        cheek: Colors.mix(h.skin, h.blush, 0.42),
        shirtShade: Colors.mix(h.shirt, c.bgVoid, 0.3),
        nose: Colors.mix(h.skin, c.redFaded, 0.42)
    }
}

function chest(c, h, s, t) {
    const bust = Shapes.bust(h, 108 - s.up * 8)
    Shapes.fill(c, bust, h.shirt)
    Shapes.inside(c, bust, function () {
        dot(c, 248, 0, 200, 400, t.shirtShade)
    })
}

// Bun or knot, and the hair behind the face.
function backHair(c, h, s, t, hair) {
    Shapes.atDepth(c, s, -24, function () {
        Shapes.mirrored(c, h.flip, function () {
            if (hair.tuft) {
                const [x, y, radius] = hair.tuft
                Shapes.fill(c, Shapes.ellipse(x, y, radius, radius), h.hair)
                Shapes.fill(c, Shapes.ellipse(x - 9, y - 10, 12, 7), h.shine)
            }
            Shapes.fill(c, hair.back, t.hairShade)
        })
    })
}

function neckAndClothes(c, h, s, t, clothes) {
    c.save()
    c.translate(0, -Shapes.NECK_LIFT - s.nod * 7)
    Shapes.fill(c, Shapes.neck(h), t.shade)
    for (const x of clothes) {
        if (x.stroke) {
            Shapes.stroke(c, x.path, x.color, 8)
        } else {
            Shapes.fill(c, x.path, x.color)
        }
    }
    c.restore()
}

// Ears, the face with its shaded side, blush and the lines of age.
function headAndCheeks(c, h, s, t) {
    Shapes.atDepth(c, s, -18, function () {
        for (const side of [-1, 1]) {
            Shapes.fill(c, Shapes.ellipse(side * (h.w + 3), 14, 11, 16), t.shade)
        }
    })
    Shapes.atDepth(c, s, 0, function () {
        const face = Shapes.faceOutline(h, 0)
        Shapes.fill(c, face, h.skin)
        Shapes.inside(c, face, function () {
            Shapes.fill(c, "M44,-120C64,-30 38,40 50,120L160,120L160,-120Z", t.shade)
        })
        if (s.blush > 0) {
            for (const side of [-1, 1]) {
                Shapes.fill(c, Shapes.ellipse(side * 46, 36, s.blush > 1 ? 15 : 10, s.blush > 1 ? 8 : 5), t.cheek)
            }
        }
        if (h.old) {
            dot(c, -37, 38, 7, 14, t.shade)
            dot(c, 28, 38, 7, 14, t.shade)
        }
    })
}

function frontHair(c, h, s, t, hair) {
    Shapes.atDepth(c, s, 15, function () {
        Shapes.mirrored(c, h.flip, function () {
            Shapes.fill(c, hair.front, h.hair)
            if (hair.side) {
                Shapes.fill(c, hair.side, h.hair)
            }
            Shapes.fill(c, hair.shine, h.shine)
            // Few strands: more would turn to noise at this size.
            hair.lines.forEach(function (l, i) {
                if (i % 3 === 1) {
                    Shapes.stroke(c, l, t.hairShade, 4)
                }
            })
        })
    })
}

function topExtras(c, s, list) {
    for (const x of list) {
        if (x.z <= Outfit.BEARD_DEPTH || x.z === Outfit.MUSTACHE_DEPTH) {
            continue
        }
        Shapes.atDepth(c, s, x.z, function () {
            if (x.stroke) {
                Shapes.stroke(c, x.path, x.color, Math.max(6, x.width))
            } else {
                Shapes.fill(c, x.path, x.color)
            }
        })
    }
}

// The smooth drawing in 400 x 400 space.
function sketch(c, h, s, t, clothes, extras) {
    const hair = Hair.shape(h, s.lag)
    chest(c, h, s, t)
    Shapes.onHead(c, s, 188 + s.nod * 8, function () {
        backHair(c, h, s, t, hair)
        neckAndClothes(c, h, s, t, clothes)
        headAndCheeks(c, h, s, t)
        for (const x of extras.filter(function (e) { return e.z <= Outfit.BEARD_DEPTH })) {
            Shapes.atDepth(c, s, x.z, function () { Shapes.fill(c, x.path, x.color) })
        }
        if (!h.extras.cap) {
            frontHair(c, h, s, t, hair)
        }
        topExtras(c, s, extras)
    })
}

function portrait(c, rig, h) {
    c.clearRect(0, 0, GRID, GRID)
    c.save()
    c.scale(GRID / Shapes.SIZE, GRID / Shapes.SIZE)
    sketch(c, h, steps(rig), tones(h), Outfit.clothes(h), Outfit.extras(h))
    c.restore()
}

// ── Features ─────────────────────────────────────────────────────────────

// Where the features sit: the middle column follows the head's turn, the rows its nod.
function layout(rig) {
    return { x: 25 + Math.round(steps(rig).yaw * 5), y: nods(rig) }
}

function glassesColor(h) {
    return h.extras.gs ? Colors.tokens.bgVoid : Colors.tokens.redNeutral
}

function frame(c, h, x, y) {
    const color = glassesColor(h)
    dot(c, x - 1, y - 1, 4, 1, color)
    dot(c, x - 1, y + 4, 4, 1, color)
    dot(c, x - 2, y, 1, 4, color)
    dot(c, x + 3, y, 1, 4, color)
    if (h.extras.gs) {
        dot(c, x - 2, y - 1, 6, 1, color)
    }
}

function eye(c, rig, h, side, x, y) {
    const ink = Colors.tokens.bgVoid
    if (rig.squint > 0.5) {
        dot(c, x - 1, y + 2, 1, 1, ink)
        dot(c, x, y + 1, 2, 1, ink)
        dot(c, x + 2, y + 2, 1, 1, ink)
        return
    }
    if (rig.lid < 0.5) {
        dot(c, x - 1, y + 2, 4, 1, ink)
        return
    }
    const gx = Shapes.clamp(Math.round(rig.gx), -1, 1)
    const gy = Shapes.clamp(Math.round(rig.gy * 0.8), -1, 0)
    dot(c, x + gx, y + gy, 2, h.man && !h.glasses ? 2 : 3, ink)
    dot(c, x + gx, y + gy, 1, 1, Colors.tokens.fg0)
    // A lash at the outer corner.
    if (!h.man && !h.glasses) {
        dot(c, side < 0 ? x - 1 + gx : x + 2 + gx, y + gy, 1, 1, ink)
    }
}

function brow(c, rig, h, side, x, y, t) {
    const color = h.hairStyle === "bald" || h.old ? Colors.mix(h.hair, Colors.tokens.bg1, 0.3) : t.hairShade
    const lift = Math.round((side < 0 ? rig.browL : rig.browR) * 1.3)
    dot(c, x - 1, y - 3 - lift, 4, 1, color)
    // Knit: the inner end comes down.
    if (rig.knit > 0.5) {
        dot(c, side < 0 ? x + 2 : x - 1, y - 2 - lift, 1, 1, color)
    }
    if (h.man && h.brow > 6) {
        dot(c, x - 1, y - 2 - lift, 4, 1, color)
    }
}

function eyesAndNose(c, rig, h, at, t) {
    for (const side of [-1, 1]) {
        const x = at.x + (side < 0 ? -5 : 3)
        const y = 22 + at.y
        if (h.glasses) {
            frame(c, h, x, y)
        }
        eye(c, rig, h, side, x, y)
        if (!h.extras.cap) {
            brow(c, rig, h, side, x, y, t)
        }
    }
    if (h.glasses) {
        dot(c, at.x, 23 + at.y, 1, 1, glassesColor(h))
    }
    dot(c, at.x + 1, 26 + at.y, 1, h.man ? 2 : 1, t.nose)
    dot(c, at.x, 27 + at.y, 1, 1, t.nose)
}

function facialHair(c, h, at) {
    const x = at.x
    const y = 31 + at.y
    if (h.extras.mus) {
        dot(c, x - 3, y - 2, 6, 1, h.hair)
        dot(c, x - 4, y - 1, 2, 1, h.hair)
        dot(c, x + 2, y - 1, 2, 1, h.hair)
    }
    if (h.extras.stub) {
        const color = Colors.mix(h.skin, Colors.tokens.bg1, 0.35)
        for (let i = 0; i < 9; i++) {
            dot(c, x - 5 + i * 5 % 11, y + 2 + i % 3, 1, 1, color)
        }
    }
}

function closedMouth(c, rig, h, x, y, half) {
    dot(c, x - half, y, half * 2, 1, h.lip)
    if (rig.smile > 0.15) {
        dot(c, x - half - 1, y - 1, 1, 1, h.lip)
        dot(c, x + half, y - 1, 1, 1, h.lip)
    }
    // A broad smile shows the teeth.
    if (rig.smile > 0.7) {
        dot(c, x - half + 1, y + 1, half * 2 - 2, 1, h.lip)
        dot(c, x - half + 1, y, half * 2 - 2, 1, Colors.tokens.fg0)
    }
}

function openMouth(c, h, x, y, half, gape) {
    dot(c, x - half, y - 1, half * 2, gape + 1, Colors.tokens.redFaded)
    if (half <= 1) {
        return
    }
    // Teeth above, the tongue below, the corners rounded off.
    dot(c, x - half, y - 1, half * 2, 1, Colors.tokens.fg0)
    if (gape > 1) {
        dot(c, x - half + 1, y + gape - 1, half * 2 - 2, 1, Colors.tokens.redBright)
    }
    dot(c, x - half, y + gape - 1, 1, 1, h.skin)
    dot(c, x + half - 1, y + gape - 1, 1, 1, h.skin)
}

function features(c, rig, h) {
    const t = tones(h)
    const at = layout(rig)
    c.clearRect(0, 0, GRID, GRID)
    eyesAndNose(c, rig, h, at, t)
    facialHair(c, h, at)
    const gape = Math.round(rig.open * 3.2)
    const half = Shapes.clamp(Math.round(1.4 + rig.wide * 2 - rig.round * 1.4), 1, 3)
    if (gape < 1) {
        closedMouth(c, rig, h, at.x, 31 + at.y, half)
    } else {
        openMouth(c, h, at.x, 31 + at.y, half, gape)
    }
}
