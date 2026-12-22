//! What moves in a place: time, wind, what swings, what drifts, what has been poked and
//! which event runs.

use super::Clock;
use super::canvas::Sheet;
use super::director::Director;
use super::math::{Spring, hash};

const DRIFTERS: usize = 12;
// Long ago, so that nothing of a poke shows.
const NEVER: f64 = -99.0;
const CAT_LINKS: usize = 5;
// Springs and counters a place drives itself.
const OWN: usize = 4;

/// Everything that swings.
#[derive(Default)]
pub(super) struct Springs {
    pub(super) cloth: Spring,
    pub(super) wire: Spring,
    pub(super) cat_tail: [Spring; CAT_LINKS],
    /// A board hanging from two rods.
    pub(super) sign: Spring,
    pub(super) bell: Spring,
    /// Two hanging lamps.
    pub(super) lamp: [Spring; 2],
    /// For the place's `tick`.
    pub(super) own: [Spring; OWN],
}

#[derive(Default)]
pub(super) struct Scene {
    /// Seconds the place has been moving.
    pub(super) t: f64,
    pub(super) wind: f64,
    /// How far the person in front is up in a hop, negative upwards.
    pub(super) hop: f64,
    pub(super) clock: Clock,
    pub(super) springs: Springs,
    /// For the place's `tick`: angles of what turns, and the like.
    pub(super) own: [f64; OWN],
    /// What the place's `still` painted to keep.
    pub(super) sheets: Vec<Sheet>,
    pub(super) director: Director,
    /// Positions of what the wind carries; none before the first step.
    pub(super) drift: [Option<[f64; 2]>; DRIFTERS],
    pokes: Vec<(&'static str, f64)>,
}

impl Scene {
    pub(super) fn poke(&mut self, id: &'static str) {
        self.pokes.retain(|p| p.0 != id);
        self.pokes.push((id, self.t));
    }

    /// Ends every surprise at once.
    pub(super) fn calm(&mut self) {
        self.pokes.clear();
    }

    /// Seconds since a secret was poked; long if never.
    pub(super) fn since(&self, id: &str) -> f64 {
        let poked = self.pokes.iter().find(|p| p.0 == id);
        self.t - poked.map_or(NEVER, |p| p.1)
    }

    /// Seconds since the place's event `name` started, or -1 while it is not running.
    pub(super) fn event(&self, name: &str) -> f64 {
        self.director.on(name, self.t)
    }

    /// How many events have started, to vary one from the next.
    pub(super) fn turn(&self) -> usize {
        self.director.turn()
    }

    /// Lets everything swing and drift for `dt` seconds after `t` has advanced.
    pub(super) fn swing(&mut self, dt: f64) {
        let (t, w) = (self.t, self.wind);
        let s = &mut self.springs;
        s.cloth.to(w, dt, 24.0, 2.4);
        s.wire.to(w * 1.3, dt, 14.0, 1.2);
        s.sign.to(w * 2.4, dt, 30.0, 1.5);
        s.bell.to((t * 2.6).sin() * 0.6, dt, 90.0, 3.0);
        for (i, lamp) in s.lamp.iter_mut().enumerate() {
            let out_of_step = if i == 0 { -0.2 } else { 0.2 };
            lamp.to(w * 5.0 + out_of_step, dt, 9.0 - i as f64, 0.7);
        }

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
