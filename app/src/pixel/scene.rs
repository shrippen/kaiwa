//! What moves in a place: time, wind, what swings, what drifts, and what has been poked.

use super::Clock;
use super::math::{Spring, hash};

const DRIFTERS: usize = 12;
// Long ago, so that nothing of a poke shows.
const NEVER: f64 = -9.0;
const CAT_LINKS: usize = 5;

/// Everything that swings.
#[derive(Default)]
pub(super) struct Springs {
    pub(super) cloth: Spring,
    pub(super) wire: Spring,
    pub(super) cat_tail: [Spring; CAT_LINKS],
}

#[derive(Default)]
pub(super) struct Scene {
    /// Seconds the place has been moving.
    pub(super) t: f64,
    pub(super) wind: f64,
    /// Where an animal looks, -1 left to 1 right.
    pub(super) gaze_x: f64,
    pub(super) clock: Clock,
    pub(super) springs: Springs,
    /// Positions of what the wind carries; none before the first step.
    pub(super) drift: [Option<[f64; 2]>; DRIFTERS],
    pokes: Vec<(&'static str, f64)>,
}

impl Scene {
    pub(super) fn poke(&mut self, id: &'static str) {
        self.pokes.retain(|p| p.0 != id);
        self.pokes.push((id, self.t));
    }

    /// Seconds since a secret was poked; long if never.
    pub(super) fn since(&self, id: &str) -> f64 {
        let poked = self.pokes.iter().find(|p| p.0 == id);
        self.t - poked.map_or(NEVER, |p| p.1)
    }

    /// Lets everything swing and drift for `dt` seconds after `t` has advanced.
    pub(super) fn swing(&mut self, dt: f64) {
        let (t, w) = (self.t, self.wind);
        let s = &mut self.springs;
        s.cloth.to(w, dt, 24.0, 2.4);
        s.wire.to(w * 1.3, dt, 14.0, 1.2);

        let mut u = (t * 1.4).sin() * 0.13;
        for link in &mut s.cat_tail {
            link.to(u, dt, 40.0, 4.0);
            u = link.x * 1.5;
        }
        self.carry(dt);
    }

    fn carry(&mut self, dt: f64) {
        let (t, w) = (self.t, self.wind);
        for (i, slot) in self.drift.iter_mut().enumerate() {
            let n = i as f64;
            let q = slot.get_or_insert([hash(n) * 240.0, hash(n + 5.0) * 90.0]);
            q[0] += (4.0 + w * 60.0 * (0.6 + hash(n) * 0.8)) * dt;
            let fall = 5.0 + hash(n + 2.0) * 5.0 - w * 9.0 + (t * 3.0 + n).sin() * 5.0;
            q[1] += fall * dt;
            // Back to the top left.
            if q[0] > 242.0 || q[1] > 116.0 {
                q[0] = hash(n + t) * 160.0 - 20.0;
                q[1] = 6.0 + hash(n + t * 2.0) * 30.0;
            }
        }
    }
}
