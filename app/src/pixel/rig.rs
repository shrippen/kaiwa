//! The face rig: one set of numbers for eyes, brows, mouth and head, eased towards what
//! the mood and the voice ask for, with idle sway and blinking.

use super::math::Rng;
use super::{Mood, Motion, Mouth};

// A frame that took longer counts as this long.
const LONGEST_DT: f64 = 0.05;

pub(super) struct Rig {
    rng: Rng,
    pub(super) t: f64,
    next_blink: f64,
    blink_t: Option<f64>,
    next_gaze: f64,
    pub(super) open: f64,
    pub(super) wide: f64,
    pub(super) round: f64,
    pub(super) amp: f64,
    slow: f64,
    pub(super) yaw: f64,
    pub(super) pitch: f64,
    pub(super) roll: f64,
    pub(super) smile: f64,
    pub(super) squint: f64,
    pub(super) lid: f64,
    pub(super) brow_l: f64,
    pub(super) brow_r: f64,
    pub(super) knit: f64,
    pub(super) gx: f64,
    pub(super) gy: f64,
    tgx: f64,
    tgy: f64,
    pub(super) blush: f64,
    pub(super) bob: f64,
    pub(super) breath: f64,
}

// Moves a value towards its target at `speed` per second.
struct Ease {
    dt: f64,
    motion: Motion,
}

impl Ease {
    fn to(&self, value: &mut f64, target: f64, speed: f64) {
        let share = match self.motion {
            Motion::Off => 1.0,
            Motion::On => 1.0 - (-self.dt * speed).exp(),
        };
        *value += (target - *value) * share;
    }
}

impl Rig {
    pub(super) fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed * 7919 + 13);
        let next_blink = 1.2 + rng.next() * 2.0;
        Self {
            rng,
            t: 0.0,
            next_blink,
            blink_t: None,
            next_gaze: 1.0,
            open: 0.0,
            wide: 0.5,
            round: 0.0,
            amp: 0.0,
            slow: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            smile: 0.3,
            squint: 0.0,
            lid: 1.0,
            brow_l: 0.0,
            brow_r: 0.0,
            knit: 0.0,
            gx: 0.0,
            gy: 0.0,
            tgx: 0.0,
            tgy: 0.0,
            blush: 0.35,
            bob: 0.0,
            breath: 0.0,
        }
    }

    /// Advances the face. Without motion time stands: no sway, no blink, the pose snaps.
    pub(super) fn step(&mut self, dt: f64, mouth: Mouth, mood: Mood, motion: Motion) {
        let dt = dt.min(LONGEST_DT);
        let live = match motion {
            Motion::On => 1.0,
            Motion::Off => 0.0,
        };
        self.t += dt * live;
        let ease = Ease { dt, motion };

        ease.to(&mut self.open, mouth.open, 26.0);
        ease.to(&mut self.wide, mouth.wide, 18.0);
        ease.to(&mut self.round, mouth.round, 18.0);
        ease.to(&mut self.amp, mouth.amp, 20.0);
        ease.to(&mut self.slow, mouth.amp, 5.0);

        self.express(&ease, mood, live);
        self.sway(&ease, mood, live);
        self.glance(&ease, mood, live);
        self.blink(dt, motion);
    }

    fn express(&mut self, ease: &Ease, mood: Mood, live: f64) {
        let pick = |happy: f64, thinking: f64, neutral: f64| match mood {
            Mood::Happy => happy,
            Mood::Thinking => thinking,
            Mood::Neutral => neutral,
        };
        ease.to(&mut self.smile, pick(1.0, 0.02, 0.32), 7.0);
        ease.to(&mut self.squint, pick(0.62, 0.12, 0.0), 8.0);
        ease.to(&mut self.blush, pick(0.85, 0.35, 0.35), 4.0);
        ease.to(&mut self.knit, pick(0.0, 1.0, 0.0), 6.0);

        let lift = live * self.slow * 0.5;
        ease.to(&mut self.brow_l, pick(0.55, 1.0, 0.0) + lift, 9.0);
        ease.to(&mut self.brow_r, pick(0.55, -0.35, 0.0) + lift, 9.0);
    }

    // The head: idle drift, nods with the voice, a tilt for the mood.
    fn sway(&mut self, ease: &Ease, mood: Mood, live: f64) {
        let (t, slow) = (self.t, self.slow);
        let pick = |happy: f64, thinking: f64| match mood {
            Mood::Happy => happy,
            Mood::Thinking => thinking,
            Mood::Neutral => 0.0,
        };

        let drift = 0.09 * (t * 0.55).sin() + 0.05 * (t * 1.27 + 1.0).sin();
        let yaw = live * drift + pick(0.0, 0.2) + live * slow * 0.05 * (t * 2.6).sin();
        ease.to(&mut self.yaw, yaw, 5.0);

        let nod = live * (0.035 * (t * 0.8).sin() + 0.16 * (self.amp - slow));
        let pitch = pick(0.0, -0.16) + nod + pick(-0.03, 0.0);
        ease.to(&mut self.pitch, pitch, 9.0);

        let roll = live * 0.022 * (t * 0.47 + 2.0).sin()
            + pick(-0.045, 0.075)
            + live * slow * 0.03 * (t * 1.9).sin();
        ease.to(&mut self.roll, roll, 5.0);

        self.breath = live * (t * 1.5).sin();
        self.bob = -2.4 * slow * live;
    }

    // The eyes wander now and then; up and aside while thinking.
    fn glance(&mut self, ease: &Ease, mood: Mood, live: f64) {
        if live > 0.0 && self.t > self.next_gaze {
            self.next_gaze = self.t + 1.1 + self.rng.next() * 2.6;
            let away = if self.rng.next() < 0.45 { 0.0 } else { 1.0 };
            self.tgx = away * (self.rng.next() - 0.5) * 1.1;
            self.tgy = away * (self.rng.next() - 0.5) * 0.6;
        }

        let thinking = mood == Mood::Thinking;
        let x = if thinking { 0.75 } else { self.tgx * live };
        let y = if thinking { -0.8 } else { self.tgy * live };
        ease.to(&mut self.gx, x, 28.0);
        ease.to(&mut self.gy, y, 28.0);
    }

    fn blink(&mut self, dt: f64, motion: Motion) {
        if motion == Motion::Off {
            self.blink_t = None;
            self.lid = 1.0;
            return;
        }

        if self.blink_t.is_none() && self.t > self.next_blink {
            self.blink_t = Some(0.0);
        }
        self.lid = 1.0;
        let Some(before) = self.blink_t else {
            return;
        };

        // Closing, shut, opening.
        let q = before + dt;
        self.blink_t = Some(q);
        self.lid = if q < 0.07 {
            1.0 - q / 0.07
        } else if q < 0.1 {
            0.0
        } else {
            ((q - 0.1) / 0.15).min(1.0)
        };

        if q > 0.25 {
            self.blink_t = None;
            let again = self.rng.next() < 0.18;
            let wait = if again {
                0.12
            } else {
                1.8 + self.rng.next() * 3.2
            };
            self.next_blink = self.t + wait;
        }
    }
}

/// What shapes a mouth.
#[derive(Clone, Copy)]
pub(super) struct Lips {
    pub(super) open: f64,
    pub(super) wide: f64,
    pub(super) round: f64,
    pub(super) smile: f64,
}

/// A mouth in head units around its centre.
pub(super) struct MouthShape {
    /// Half its width.
    pub(super) mw: f64,
    pub(super) mh: f64,
    /// How far the corners are pulled up.
    pub(super) s: f64,
    pub(super) gap: bool,
    pub(super) open: String,
    pub(super) closed: String,
    pub(super) lo: f64,
}

/// The mouth's outline at scale `k` with a resting size of `w` x `h`.
pub(super) fn mouth_shape(lips: Lips, k: f64, [w, h]: [f64; 2]) -> MouthShape {
    let Lips {
        open,
        wide,
        round,
        smile,
    } = lips;
    let mw = k * (w * (0.78 + 0.42 * wide - 0.5 * round) + smile * 5.0 * (1.0 - round * 0.6));
    let mh = k * h * open;
    let s = k * smile * (6.0 - open * 2.0);
    let up = -mh * 0.22 + s * 0.55;
    let lo = mh * 1.15 + s * 1.2;

    let (left, corner) = (-mw, -s);
    let (in_l, in_r) = (-mw * 0.5, mw * 0.5);
    let (low_r, low_l) = (mw * 0.82, -mw * 0.82);
    let dip = s * 1.5 + 0.5;
    MouthShape {
        mw,
        mh,
        s,
        gap: open > 0.06,
        open: format!(
            "M{left},{corner}C{in_l},{up} {in_r},{up} {mw},{corner}\
             C{low_r},{lo} {low_l},{lo} {left},{corner}Z"
        ),
        closed: format!("M{left},{corner}Q0,{dip} {mw},{corner}"),
        lo,
    }
}
