//! Lets a place's large events happen one at a time, seldom, and never while the person
//! speaks. Example: a train that pulls in once in a while.
//!
//! ```text
//!   quiet |-- 9 s --| train ....|---- 26 to 52 s ----| fireworks ..|---- 26 to 52 s ----
//! ```

use super::math::hash;

/// Something big that happens now and then, and how long it takes in seconds.
pub(super) struct Event {
    pub(super) name: &'static str,
    pub(super) lasts: f64,
}

impl Event {
    pub(super) const fn new(name: &'static str, lasts: f64) -> Self {
        Self { name, lasts }
    }
}

// Seconds before the first event, and between two, plus up to as much again.
const FIRST_S: f64 = 9.0;
const CALM_S: f64 = 26.0;
const CALM_MORE_S: f64 = 26.0;
// The least time from speaking to the next event.
const HUSH_S: f64 = 5.0;
// What [`Director::on`] says of an event that is not running.
const OFF: f64 = -1.0;

struct Running {
    name: &'static str,
    since: f64,
    lasts: f64,
}

pub(super) struct Director {
    wait: f64,
    // How many events have started; they take turns.
    turn: usize,
    now: Option<Running>,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            wait: FIRST_S,
            turn: 0,
            now: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Voice {
    Quiet,
    Speaking,
}

impl Director {
    /// Lets `dt` seconds up to scene time `t` pass and starts the next event once it is
    /// due.
    pub(super) fn step(&mut self, events: &[Event], t: f64, dt: f64, voice: Voice) {
        if events.is_empty() {
            return;
        }
        if let Some(now) = &self.now {
            if t - now.since > now.lasts {
                self.now = None;
                self.wait = CALM_S + hash(self.turn as f64) * CALM_MORE_S;
            }
            return;
        }

        self.wait -= dt;
        if voice == Voice::Speaking {
            self.wait = self.wait.max(HUSH_S);
        }
        if self.wait > 0.0 {
            return;
        }
        let event = &events[self.turn % events.len()];
        self.turn += 1;
        self.now = Some(Running {
            name: event.name,
            since: t,
            lasts: event.lasts,
        });
    }

    /// Seconds since `name` began, if it is running at scene time `t`; else -1.
    pub(super) fn on(&self, name: &str, t: f64) -> f64 {
        let running = self.now.as_ref().filter(|now| now.name == name);
        running.map_or(OFF, |now| t - now.since)
    }

    pub(super) fn turn(&self) -> usize {
        self.turn
    }
}
