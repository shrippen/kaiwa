//! What the long run takes from a persona file: its true level, planted errors, breaks and
//! practice plans.

use std::collections::BTreeMap;

use kaiwa_core::clock::Day;
use kaiwa_core::learner::{LearnerModel, Skill, level_index};
use serde_json::Value;

use super::{DaysScript, Rng};

/// A practice session of one day: start in seconds after midnight, length, surface.
pub(super) struct Slot {
    pub(super) secs: i64,
    pub(super) minutes: f64,
    pub(super) surface: String,
}

impl Slot {
    fn in_app(secs: i64, minutes: f64) -> Self {
        Slot {
            secs,
            minutes,
            surface: "app_plasma".into(),
        }
    }
}

/// A mistake the persona keeps making until corrections wear it off.
pub(super) struct PlannedError {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) severity: String,
    pub(super) right: String,
    rate: f64,
    fades_after: Option<f64>,
    pub(super) shown: bool,
}

impl PlannedError {
    fn read(e: &Value, amount_little: bool) -> Self {
        PlannedError {
            id: e["id"].as_str().unwrap_or_default().into(),
            kind: e["type"].as_str().unwrap_or_default().into(),
            severity: e["expected_severity"].as_str().unwrap_or("wrong").into(),
            right: e["right"]
                .as_str()
                .unwrap_or_default()
                .split('／')
                .next()
                .unwrap_or_default()
                .into(),
            rate: e["rate"].as_f64().unwrap_or(0.0),
            fades_after: e["fades_after"].as_f64(),
            // "unnatural" is only corrected for a learner who wants more than a little.
            shown: match e["expected_severity"].as_str() {
                Some("blocks_understanding" | "wrong") => true,
                Some("unnatural") => !amount_little,
                _ => false,
            },
        }
    }

    /// The rate after the corrections so far: halves with every `fades_after` of them.
    pub(super) fn fade(&self, corrected: &BTreeMap<String, u32>) -> f64 {
        match self.fades_after {
            Some(n) if n > 0.0 => {
                self.rate * 0.5f64.powf(f64::from(*corrected.get(&self.id).unwrap_or(&0)) / n)
            }
            _ => self.rate,
        }
    }
}

pub(super) struct Persona {
    pub(super) gamification: bool,
    pub(super) hint_usage: f64,
    /// How much the true level drops a day.
    pub(super) forgetting: f64,
    pub(super) errors: Vec<PlannedError>,
    /// First and last day (0-based) of each break.
    breaks: Vec<(u32, u32)>,
    plans: Vec<Value>,
}

impl Persona {
    pub(super) fn read(persona: &Value) -> Self {
        let learning = &persona["learning"];
        let amount_little = learning["feedback_preference"].as_str() == Some("little");

        let errors = persona["language_errors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| PlannedError::read(e, amount_little))
            .collect();

        let breaks = learning["breaks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|b| {
                let after = b["after_day"].as_u64()? as u32;
                Some((after + 1, after + b["days"].as_u64()? as u32))
            })
            .collect();

        Persona {
            gamification: learning["gamification"].as_str() != Some("off"),
            hint_usage: learning["hint_usage"].as_f64().unwrap_or(0.3),
            forgetting: match learning["forgetting"].as_str() {
                Some("high") => 0.012,
                Some("low") => 0.003,
                _ => 0.006,
            },
            errors,
            breaks,
            plans: learning["sessions"].as_array().cloned().unwrap_or_default(),
        }
    }

    pub(super) fn on_break(&self, sim_day: u32) -> bool {
        self.breaks
            .iter()
            .any(|(a, b)| (*a..=*b).contains(&sim_day))
    }

    /// The sessions of one practice day, from the persona's plans and the script's events.
    pub(super) fn todays(
        &self,
        script: &DaysScript,
        sim_day: u32,
        date: Day,
        rng: &mut Rng,
    ) -> Vec<Slot> {
        let mut todays = Vec::new();
        for plan in &self.plans {
            let when = plan["when"].as_str().unwrap_or("");
            let dpw = plan["days_per_week"].as_f64().unwrap_or(3.0);
            let weekday = date.weekday();
            // "werktags" plays Monday to Friday, "Sonntag…" Sundays, anything else any day.
            let (fits, p) = if when.contains("werktags") {
                (weekday < 5, dpw / 5.0)
            } else if when.contains("Sonntag") {
                (weekday == 6, dpw)
            } else {
                (true, dpw / 7.0)
            };
            let times = times_of(when);
            let m = plan["minutes"].as_array();
            let lo = m.and_then(|m| m[0].as_f64()).unwrap_or(5.0);
            let hi = m.and_then(|m| m[1].as_f64()).unwrap_or(lo);
            let surface: String = plan["surface"].as_str().unwrap_or("app_plasma").into();

            // One session of the first plan, whatever its weekdays.
            if script.every_day {
                todays.push(Slot {
                    secs: times[0],
                    minutes: rng.between(lo, hi).max(6.0),
                    surface,
                });
                break;
            }
            if !fits || !rng.chance(p.min(1.0)) {
                continue;
            }
            for secs in times {
                todays.push(Slot {
                    secs,
                    minutes: rng.between(lo, hi),
                    surface: surface.clone(),
                });
            }
        }

        if script.midnight_days.contains(&sim_day) {
            todays = vec![Slot::in_app(23 * 3600 + 58 * 60, 5.0)];
        }
        if todays.is_empty() && script.every_day {
            todays.push(Slot::in_app(19 * 3600, 6.0));
        }
        todays
    }
}

fn level_of(persona: &Value, key: &str) -> f64 {
    persona["start_level"][key]
        .as_str()
        .and_then(level_index)
        .unwrap_or(1.0)
}

/// The truth the simulation plays, per skill it rolls dice on.
pub(super) fn true_ability(persona: &Value) -> BTreeMap<Skill, f64> {
    BTreeMap::from([
        (Skill::Listening, level_of(persona, "listening")),
        (Skill::Speaking, level_of(persona, "speaking")),
    ])
}

/// The model Kaiwa starts with (placement: the truth).
pub(super) fn placed(persona: &Value) -> LearnerModel {
    let start = |key: &str, otherwise: &'static str| {
        persona["start_level"][key]
            .as_str()
            .unwrap_or(otherwise)
            .to_owned()
    };
    let listening = start("listening", "a0");
    let speaking = start("speaking", "a0");
    let kana = start("reading_kana", "none");
    let kanji = start("reading_kanji", "none");
    let register = start("register", "none");

    LearnerModel::placed(&[
        (Skill::Listening, &listening),
        (Skill::Speaking, &speaking),
        (Skill::Fluency, &speaking),
        (Skill::ReadingKana, &kana),
        (Skill::ReadingKanji, &kanji),
        (Skill::Register, &register),
    ])
}

/// Every "HH:MM" in a session plan's `when`, as seconds; 19:00 if there is none.
fn times_of(when: &str) -> Vec<i64> {
    let re = regex::Regex::new(r"(\d{1,2}):(\d{2})").expect("valid regex");
    let t: Vec<i64> = re
        .captures_iter(when)
        .filter_map(|c| Some(c[1].parse::<i64>().ok()? * 3600 + c[2].parse::<i64>().ok()? * 60))
        .collect();
    if t.is_empty() { vec![19 * 3600] } else { t }
}
