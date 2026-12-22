.pragma library
.import "shapes.js" as Shapes

// The moving parts both looks read: one set of numbers for eyes, brows, mouth and head.
// `step` eases them towards what mood and voice ask for; `pose` sets them there at once (a
// still picture, or motion off). The rig schedules nothing itself: Face.qml calls `blink`.

// Seconds one step may at most advance, so a late timer does not throw the head around.
var MAX_STEP = 0.05
// A blink closes, stays shut and opens again (s).
var BLINK_CLOSE = 0.07
var BLINK_SHUT = 0.1
var BLINK_OPEN = 0.15
var BLINK_END = 0.25

var SILENT = { amp: 0, open: 0, wide: 0.5, round: 0 }

// What a mood does to the face and the head: [value, how fast it gets there (1/s)].
var MOODS = {
    neutral: { smile: 0.32, squint: 0, blush: 0.35, knit: 0, browL: 0, browR: 0, yaw: 0, pitch: 0, roll: 0, gaze: null },
    happy: { smile: 1, squint: 0.62, blush: 0.85, knit: 0, browL: 0.55, browR: 0.55, yaw: 0, pitch: -0.03, roll: -0.045, gaze: null },
    thinking: { smile: 0.02, squint: 0.12, blush: 0.35, knit: 1, browL: 1, browR: -0.35, yaw: 0.2, pitch: -0.16, roll: 0.075, gaze: [0.75, -0.8] }
}

// A small seeded generator: a face glances the same way in every run.
function random(seed) {
    let state = seed * 7919 + 13
    return function () {
        state = (state * 16807) % 2147483647
        return state / 2147483647
    }
}

class Rig {
    constructor(seed) {
        this.random = random(seed)
        this.t = 0
        this.gazeNext = 1
        this.glanceX = 0
        this.glanceY = 0
        this.lagSpeed = 0
        this.pose(SILENT, "neutral")
    }

    // Everything at its target, the head unswayed, eyes open.
    pose(voice, mood) {
        const m = MOODS[mood] || MOODS.neutral
        for (const key of ["smile", "squint", "blush", "knit", "browL", "browR", "yaw", "pitch", "roll"]) {
            this[key] = m[key]
        }
        this.open = voice.open
        this.wide = voice.wide
        this.round = voice.round
        this.amp = 0
        this.slow = 0
        this.gx = m.gaze ? m.gaze[0] : 0
        this.gy = m.gaze ? m.gaze[1] : 0
        this.lag = 0
        this.lagSpeed = 0
        this.bob = 0
        this.breath = 0
        this.lid = 1
        this.blinkAge = -1
    }

    step(seconds, voice, mood) {
        const dt = Math.min(seconds, MAX_STEP)
        const m = MOODS[mood] || MOODS.neutral
        this.t += dt
        this.moveMouth(dt, voice)
        this.moveFace(dt, m)
        this.moveHead(dt, m)
        this.moveEyes(dt, m)
    }

    ease(key, target, speed, dt) {
        this[key] += (target - this[key]) * (1 - Math.exp(-dt * speed))
    }

    moveMouth(dt, voice) {
        this.ease("open", voice.open, 26, dt)
        this.ease("wide", voice.wide, 18, dt)
        this.ease("round", voice.round, 18, dt)
        this.ease("amp", voice.amp, 20, dt)
        // The slow loudness: what is stressed lifts brows and head.
        this.ease("slow", voice.amp, 5, dt)
    }

    moveFace(dt, m) {
        this.ease("smile", m.smile, 7, dt)
        this.ease("squint", m.squint, 8, dt)
        this.ease("blush", m.blush, 4, dt)
        this.ease("knit", m.knit, 6, dt)
        this.ease("browL", m.browL + this.slow * 0.5, 9, dt)
        this.ease("browR", m.browR + this.slow * 0.5, 9, dt)
    }

    moveHead(dt, m) {
        const t = this.t
        const before = this.yaw
        this.ease("yaw", 0.09 * Math.sin(t * 0.55) + 0.05 * Math.sin(t * 1.27 + 1) + m.yaw + this.slow * 0.05 * Math.sin(t * 2.6), 5, dt)
        this.ease("pitch", m.pitch + 0.035 * Math.sin(t * 0.8) + 0.16 * (this.amp - this.slow), 9, dt)
        this.ease("roll", 0.022 * Math.sin(t * 0.47 + 2) + m.roll + this.slow * 0.03 * Math.sin(t * 1.9), 5, dt)
        this.breath = Math.sin(t * 1.5)
        this.bob = -2.4 * this.slow
        // Loose hair swings behind the turning head like a damped spring.
        this.lagSpeed += ((before - this.yaw) * 340 - this.lag * 70 - this.lagSpeed * 7) * dt
        this.lag = Shapes.clamp(this.lag + this.lagSpeed * dt * 6, -7, 7)
    }

    moveEyes(dt, m) {
        if (this.t > this.gazeNext) {
            this.glance()
        }
        this.ease("gx", m.gaze ? m.gaze[0] : this.glanceX, 28, dt)
        this.ease("gy", m.gaze ? m.gaze[1] : this.glanceY, 28, dt)
        this.moveLid(dt)
    }

    // Looks at the learner, or a little past them.
    glance() {
        this.gazeNext = this.t + 1.1 + this.random() * 2.6
        const away = this.random() < 0.45 ? 0 : 1
        this.glanceX = away * (this.random() - 0.5) * 1.1
        this.glanceY = away * (this.random() - 0.5) * 0.6
    }

    moveLid(dt) {
        if (!this.blinking) {
            this.lid = 1
            return
        }
        this.blinkAge += dt
        const age = this.blinkAge
        this.lid = age < BLINK_CLOSE ? 1 - age / BLINK_CLOSE : age < BLINK_SHUT ? 0 : Math.min(1, (age - BLINK_SHUT) / BLINK_OPEN)
        if (age > BLINK_END) {
            this.blinkAge = -1
        }
    }

    // A new glance goes with the blink.
    blink() {
        this.blinkAge = 0
        this.glance()
    }

    get blinking() { return this.blinkAge >= 0 }
}

function create(seed) {
    return new Rig(seed)
}
