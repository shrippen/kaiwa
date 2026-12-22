//! A person on the stage: the face rig plus everything that swings after it.

use super::cast::Person;
use super::math::Spring;
use super::rig::Rig;
use super::{Mood, Motion, Mouth};

const TAIL_LINKS: usize = 6;
// Long ago, so that nothing of a poke shows.
const NEVER: f64 = -99.0;
// Upward speed of the hop when poked.
const HOP_KICK: f64 = -150.0;

pub(super) struct Actor {
    pub(super) person: Person,
    pub(super) rig: Rig,
    /// The links of a ponytail.
    pub(super) tail: [Spring; TAIL_LINKS],
    pub(super) lag: Spring,
    pub(super) hop: Spring,
    pub(super) ear: Spring,
    pub(super) tag: Spring,
    pub(super) cloth: Spring,
    pub(super) stache: Spring,
    px: f64,
    /// When the person was last poked, in the rig's time.
    pub(super) poked: f64,
}

impl Actor {
    pub(super) fn new(person: Person, seed: u64) -> Self {
        Self {
            person,
            rig: Rig::new(seed),
            tail: [Spring::default(); TAIL_LINKS],
            lag: Spring::default(),
            hop: Spring::default(),
            ear: Spring::default(),
            tag: Spring::default(),
            cloth: Spring::default(),
            stache: Spring::default(),
            px: 0.0,
            poked: NEVER,
        }
    }

    /// Advances face and swinging parts. `gaze` is -1..1 to each side of the head.
    pub(super) fn step(
        &mut self,
        dt: f64,
        wind: f64,
        cue: (Mood, Mouth, Motion),
        gaze: Option<(f64, f64)>,
    ) {
        let (mood, mouth, motion) = cue;
        self.rig.step(dt, mouth, mood, motion);
        if let Some((x, y)) = gaze {
            let rig = &mut self.rig;
            rig.gx = x.clamp(-1.0, 1.0);
            rig.gy = y.clamp(-1.0, 1.0);
            let share = match motion {
                Motion::On => (dt * 5.0).min(1.0),
                Motion::Off => 1.0,
            };
            rig.yaw += (x * 0.22 - rig.yaw) * share;
        }
        if motion == Motion::Off {
            return;
        }

        self.swing(dt, wind);
    }

    fn swing(&mut self, dt: f64, wind: f64) {
        let rig = &self.rig;
        let x = rig.yaw.sin() * 60.0 + rig.roll * 80.0;
        let speed = (x - self.px) / dt.max(0.001);
        self.px = x;
        let acc = speed.clamp(-120.0, 120.0) * -0.012 + wind * 0.55;

        self.lag.to(acc * 9.0, dt, 70.0, 7.0);
        self.ear.to(acc * 1.2, dt, 160.0, 5.0);
        self.tag.to(acc * 0.8 + self.hop.v * 0.004, dt, 120.0, 4.0);
        self.cloth.to(acc + rig.breath * 0.1, dt, 40.0, 5.0);
        self.stache
            .to(rig.amp * 0.7 + rig.smile * 0.3, dt, 220.0, 9.0);

        let mut up = acc - self.hop.v * 0.006;
        for (i, link) in self.tail.iter_mut().enumerate() {
            let n = i as f64;
            link.to(up * (0.35 + n * 0.09), dt, 62.0 - n * 6.0, 5.2 - n * 0.3);
            up = link.x * 1.55 + acc * 0.3;
        }
        self.hop.to(0.0, dt, 190.0, 11.0);
    }

    /// Makes the face delighted as if poked at `since`, without the hop; `None` calms it.
    pub(super) fn delight(&mut self, since: Option<f64>) {
        self.poked = since.unwrap_or(NEVER);
    }

    pub(super) fn poke(&mut self) {
        self.poked = self.rig.t;
        self.hop.v = HOP_KICK;
    }

    /// Ends a poke at once, back on the ground.
    pub(super) fn calm(&mut self) {
        self.poked = NEVER;
        self.hop = Spring::default();
    }
}
