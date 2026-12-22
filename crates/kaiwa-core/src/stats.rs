//! What the learning model takes from a session (/LF210/, /LF212/).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What the learning model takes from a session (/LF210/, /LF212/).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub turns: u32,
    pub understood: u32,
    /// Understood without a listening aid or help on that line.
    pub understood_unaided: u32,
    pub goals_met: u32,
    /// Reached without asking for help on that goal.
    pub goals_unaided: u32,
    pub helps: u32,
    pub aids: u32,
    pub typed_turns: u32,
    /// Corrections of severity unnatural or above, per kind (not misrecognised, not disputed).
    pub mistakes: BTreeMap<String, u32>,
    pub register_mistakes: u32,
    pub eased: u32,
    /// Turns without a counted mistake.
    pub clean_turns: u32,
}

impl Stats {
    /// Share of the session that went well: understood lines and goals reached without help.
    pub fn success(&self) -> f64 {
        let n = self.turns + self.goals_met;
        if n == 0 {
            return 0.0;
        }
        f64::from(self.understood_unaided + self.goals_unaided) / f64::from(n)
    }
}
