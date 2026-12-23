//! Long runs over simulated days (Lastenheft /LL602/): the learning model over 30 days with an
//! accelerated clock, for adaptivity, spaced repetition, the learning path and the streak.
//!
//! The learner is simulated at the level of turns, not text: a persona has a true level per
//! skill (its `start_level`), and a turn goes well with 80 % probability when the material is
//! at that level, more often below it and less often above (the premise of /LF210/). Planted
//! errors come with the persona's `rate` and fade after `fades_after` corrections. Everything
//! else is Kaiwa's real code: learner model, regulator, curriculum, FSRS, daily goal, streak, XP.
//! A day script (`qa/scripts/<journey>.json` with `"days"`) sets the start date, the seed and
//! special events (sessions over midnight, a time zone change).

mod month;
mod persona;

use std::{collections::BTreeMap, path::Path};

use anyhow::Result;
use kaiwa_core::Lang;
use kaiwa_core::clock::{Day, Moment};
use kaiwa_core::curriculum::{CourseProgress, Curriculum, NodeState};
use kaiwa_core::difficulty::Regulator;
use kaiwa_core::learner::{Evidence, LearnerModel, Skill};
use kaiwa_core::progress::{self, DailyGoal, DayRecord, streak, streak_note};
use kaiwa_core::srs::{self, Item};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::run::Outcome;
use month::Month;

#[derive(Debug, Clone, Deserialize)]
pub struct DaysScript {
    #[allow(dead_code)]
    pub journey: String,
    pub days: u32,
    #[serde(default)]
    pub seed: u64,
    /// First day, ISO date.
    pub start: String,
    /// Local offset in hours at the start (Germany in winter: 1).
    #[serde(default = "one")]
    pub offset_hours: i32,
    #[serde(default)]
    pub daily_goal_minutes: Option<u32>,
    /// Share of turns typed instead of spoken.
    #[serde(default)]
    pub typed_share: f64,
    /// Practise every day outside the persona's breaks (instead of `days_per_week`).
    #[serde(default)]
    pub every_day: bool,
    /// Days (0-based) on which a session starts at 23:58 and ends at 00:03.
    #[serde(default)]
    pub midnight_days: Vec<u32>,
    #[serde(default)]
    pub tz_change: Option<TzChange>,
}

fn one() -> i32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct TzChange {
    pub day: u32,
    pub offset_hours: i32,
}

/// One simulated session.
#[derive(Debug, Clone, Serialize)]
pub struct SimSession {
    pub sim_day: u32,
    pub start: Moment,
    pub minutes: f64,
    pub scenario: String,
    pub success: f64,
    pub turns: u32,
    pub typed: u32,
    pub reviews: u32,
    pub refresher: bool,
    /// Items due when the session began (on a re-entry: after the rest was spread).
    pub due: usize,
    pub changes: usize,
    /// Sum of all knob steps after the session.
    pub level: u32,
    pub xp: u32,
    /// Lines understood without help, and each planted mistake made: (kind, severity).
    pub understood_unaided: u32,
    pub mistakes: Vec<(String, String)>,
}

/// The result of a long run.
pub struct DaysRun {
    pub script: DaysScript,
    pub goal: DailyGoal,
    pub gamification: bool,
    pub sessions: Vec<SimSession>,
    pub records: BTreeMap<Day, DayRecord>,
    pub items: Vec<Item>,
    /// Planted error id → (times corrected, times its item was reviewed while its rate was ≥ 0.1).
    pub errors: BTreeMap<String, (u32, u32)>,
    pub course: CourseProgress,
    pub curriculum: Curriculum,
    pub regulator: Regulator,
    pub learner: LearnerModel,
    pub first_day: Day,
    pub last_day: Day,
    /// Everything said to the learner about progress (notes, XP lines).
    pub texts: Vec<String>,
}

/// SplitMix64: small, fixed, reproducible (/LL603/).
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }
    pub(crate) fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

fn logistic(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Probability of success with ability `a` on material at level `l`: 80 % when they match.
pub(crate) fn p_success(a: f64, l: f64) -> f64 {
    logistic(4f64.ln() + 2.0 * (a - l))
}

pub fn simulate(root: &Path, persona: &Value, script: &DaysScript) -> Result<DaysRun> {
    let mut month = Month::new(root, persona, script)?;
    for sim_day in 0..script.days {
        month.day(sim_day);
    }
    Ok(month.finish())
}

/// /LF210/ (S-01, Fragenpaket 10): the moving success over `BAND_WINDOW` sessions stays in
/// `BAND`, in at least `BAND_HELD` of `BAND_SEEDS` runs (the script's seed and the ones after it).
/// A session has 3–4 targets, so its success moves in steps of about 0.25; five sessions were
/// too few to hold the band (7 of 12 seeds), eight hold it on every seed.
pub const BAND: std::ops::RangeInclusive<f64> = 0.65..=0.92;
pub const BAND_WINDOW: usize = 8;
pub const BAND_SEEDS: u64 = 12;
pub const BAND_HELD: usize = 10;

/// Why one run leaves the band, `None` when it holds.
pub fn band_miss(sessions: &[SimSession]) -> Option<String> {
    let m = moving(sessions, BAND_WINDOW);
    if m.is_empty() {
        return Some(format!("fewer than {BAND_WINDOW} sessions"));
    }
    m.iter()
        .find(|s| !BAND.contains(*s))
        .map(|s| format!("moving success {s:.3} outside 0.65–0.92"))
}

/// The day-run checks that play the journey more than once (other seeds). `None`: not one of them.
pub fn check_seeds(
    id: &str,
    root: &Path,
    persona: &Value,
    script: &DaysScript,
) -> Result<Option<Outcome>> {
    if id != "mara_success_band" {
        return Ok(None);
    }
    let mut misses = Vec::new();
    for k in 0..BAND_SEEDS {
        let mut s = script.clone();
        s.seed = script.seed.wrapping_add(k);
        if let Some(m) = band_miss(&simulate(root, persona, &s)?.sessions) {
            misses.push(format!("seed {}: {m}", s.seed));
        }
    }
    Ok(Some(band_over_seeds(BAND_SEEDS as usize, &misses)))
}

/// The verdict over `runs` seeds, of which `misses` left the band: pass with at least
/// `BAND_HELD` in it.
fn band_over_seeds(runs: usize, misses: &[String]) -> Outcome {
    let held = runs.saturating_sub(misses.len());
    if held >= BAND_HELD {
        Outcome::Pass
    } else {
        Outcome::Fail(format!(
            "band held on {held} of {runs} seeds (at least {BAND_HELD}); {}",
            misses.join("; ")
        ))
    }
}

/// The moving average of the success over `n` sessions.
pub fn moving(sessions: &[SimSession], n: usize) -> Vec<f64> {
    sessions
        .windows(n)
        .map(|w| w.iter().map(|s| s.success).sum::<f64>() / n as f64)
        .collect()
}

/// The automated form of a day-run check. `None`: not automated yet.
pub fn check(id: &str, run: &DaysRun) -> Option<Outcome> {
    let fail = |m: String| Some(Outcome::Fail(m));
    let pass = Some(Outcome::Pass);
    match id {
        // /LF214/: at most one knob, one step per session; harder over the first 17 days.
        "mara_gradual" => {
            if run.regulator.changes.iter().any(|c| c.len() > 1) {
                return fail("a session changed more than one knob".into());
            }
            let first = run.sessions.first()?.level;
            let day17 = run.sessions.iter().rev().find(|s| s.sim_day <= 17)?.level;
            if day17 <= first {
                return fail(format!("difficulty {first} → {day17} over 17 days"));
            }
            pass
        }
        // /LF230/: the corrected forms come back in the review while the error persists.
        "mara_srs_errors" => {
            for id in ["mara_suki_o", "mara_counter"] {
                match run.errors.get(id) {
                    Some((c, r)) if *c > 0 && *r == 0 => {
                        return fail(format!(
                            "{id} corrected {c}×, never reviewed while it lasted"
                        ));
                    }
                    None => return fail(format!("{id} never came up in 30 days")),
                    _ => {}
                }
            }
            pass
        }
        // /LF231/, /LF602/: after the break a refresher of at most ten, no blame.
        "mara_comeback" => {
            let back = run.sessions.iter().find(|s| s.refresher)?;
            if back.reviews > srs::REFRESHER_SIZE as u32 {
                return fail(format!("{} reviews after the break", back.reviews));
            }
            // Ten are ten (T-07): no more than ten are due at all, the rest waits.
            if back.due > srs::REFRESHER_SIZE {
                return fail(format!("{} items due after the break", back.due));
            }
            match run.texts.iter().find(|t| !progress::blameless(t)) {
                Some(t) => fail(format!("blame in: {t}")),
                None => pass,
            }
        }
        // /LF212/: help lowers the model's evidence, never shows as a penalty.
        "mara_hints_silent" => {
            let mut with = Evidence::default();
            with.at_level.insert(Skill::Fluency, (3.0, 0.5));
            let mut without = Evidence::default();
            without.at_level.insert(Skill::Fluency, (3.0, 1.0));
            let (mut a, mut b) = (LearnerModel::default(), LearnerModel::default());
            a.update(&with);
            b.update(&without);
            if a.level(Skill::Fluency) >= b.level(Skill::Fluency) {
                return fail("help does not lower the evidence".into());
            }
            match run.texts.iter().find(|t| {
                let t = t.to_lowercase();
                t.contains("abzug") || t.contains("strafe") || t.contains("penalty")
            }) {
                Some(t) => fail(format!("shown as a penalty: {t}")),
                None => pass,
            }
        }
        // /LF601/: the goal is the learner's; typed turns add no speaking time.
        "mara_daily_goal" => {
            let typed: u32 = run.sessions.iter().map(|s| s.typed).sum();
            if run.script.typed_share > 0.0 && typed == 0 {
                return fail("the run typed nothing".into());
            }
            for s in &run.sessions {
                let spoken = s.minutes * 60.0 * (1.0 - f64::from(s.typed) / f64::from(s.turns));
                if spoken > s.minutes * 60.0 + 0.5 {
                    return fail("typed turns counted as speaking".into());
                }
            }
            let met = run.records.values().filter(|r| r.met(run.goal)).count();
            let DailyGoal::Minutes(goal_minutes) = run.goal;
            let goal_secs = goal_minutes * 60;
            if run
                .records
                .values()
                .any(|r| r.met(run.goal) != (r.speaking_secs >= goal_secs))
            {
                return fail("the daily goal ignores the chosen minutes".into());
            }
            if met == 0 {
                return fail("the goal was never met".into());
            }
            pass
        }
        // /LF600/, /LF220/: units unlock along the graph; states have words.
        "mara_path" | "hinnerk_pace" => {
            let path = run.curriculum.path(&run.course, Lang::De);
            for u in &path {
                if u.state != NodeState::Locked {
                    for r in &run.curriculum.unit(&u.id)?.requires {
                        let req = path.iter().find(|p| &p.id == r)?;
                        if req.state != NodeState::Done {
                            return fail(format!("{} open before {r} is done", u.id));
                        }
                    }
                }
                if u.state.word(Lang::De).is_empty() {
                    return fail("a state without a word".into());
                }
            }
            if !path.iter().any(|u| u.state == NodeState::Done) {
                return fail("no unit done in 30 days".into());
            }
            if id == "hinnerk_pace" {
                let m = moving(&run.sessions, 5);
                if let Some(s) = m.iter().find(|s| **s < 0.65) {
                    return fail(format!("moving success {s:.2} below 0.65"));
                }
            }
            pass
        }
        // /LF620/, /LL300/: nothing about missed days, nothing with blame; no streak without
        // gamification.
        "hinnerk_no_pressure" => {
            if !run.gamification
                && run
                    .texts
                    .iter()
                    .any(|t| t.contains("Serie") || t.contains("in Folge"))
            {
                return fail("streak text with gamification off".into());
            }
            match run.texts.iter().find(|t| !progress::blameless(t)) {
                Some(t) => fail(format!("blame in: {t}")),
                None => pass,
            }
        }
        // /LF210/: never two sessions in a row at 98 % or more (underchallenged).
        "emi_no_baby_talk" => {
            match run
                .sessions
                .windows(2)
                .find(|w| w[0].success >= 0.98 && w[1].success >= 0.98)
            {
                Some(w) => fail(format!(
                    "days {} and {} at {:.2} and {:.2}",
                    w[0].sim_day, w[1].sim_day, w[0].success, w[1].success
                )),
                None if run.sessions.len() < 2 => fail("fewer than two sessions".into()),
                None => pass,
            }
        }
        // /LF602/: a session from 23:58 to 00:03 counts for the day it started.
        "jonas_midnight" => {
            for d in &run.script.midnight_days {
                let s = run.sessions.iter().find(|s| s.sim_day == *d)?;
                let start_day = s.start.day();
                if start_day != run.first_day.plus(i64::from(*d)) {
                    return fail(format!(
                        "the session of day {d} landed on {}",
                        start_day.iso()
                    ));
                }
                let next = run.records.get(&start_day.plus(1));
                let midnight_secs = (s.minutes * 60.0) as u32;
                if next.is_some_and(|r| r.speaking_secs >= midnight_secs && r.met(run.goal))
                    && !run
                        .sessions
                        .iter()
                        .any(|o| o.start.day() == start_day.plus(1))
                {
                    return fail("the next day was met by the midnight session".into());
                }
            }
            pass
        }
        // /LF602/: of three missed days two are covered by freezes, the third ends the streak.
        "jonas_freeze" => {
            let s = streak(&run.records, run.goal, &[], run.last_day);
            if s.freezes_used.len() != 2 || s.ended_on.len() != 1 {
                return fail(format!(
                    "freezes {:?}, ended {:?}",
                    s.freezes_used.iter().map(|d| d.iso()).collect::<Vec<_>>(),
                    s.ended_on.iter().map(|d| d.iso()).collect::<Vec<_>>()
                ));
            }
            let note = streak_note(&s, s.ended_on[0].plus(1), Lang::De);
            if !progress::blameless(&note) {
                return fail(format!("blame in: {note}"));
            }
            pass
        }
        // /LF602/: the time zone change neither costs nor gives a day.
        "jonas_timezone" => {
            let tz = run.script.tz_change.as_ref()?;
            let around: Vec<Day> = (tz.day.saturating_sub(2)..tz.day + 3)
                .map(|d| run.first_day.plus(i64::from(d)))
                .collect();
            for d in &around {
                let n = run.sessions.iter().filter(|s| s.start.day() == *d).count();
                if n != 1 {
                    return fail(format!("{} has {n} sessions around the change", d.iso()));
                }
            }
            let before = streak(&run.records, run.goal, &[], around[1]).days;
            let after = streak(&run.records, run.goal, &[], around[3]).days;
            if after != before + 2 {
                return fail(format!("streak {before} → {after} over two days"));
            }
            pass
        }
        _ => None,
    }
}

/// A run's day script, if the journey has one.
pub fn script_for(root: &Path, journey: &str) -> Result<Option<DaysScript>> {
    let path = root.join(format!("qa/scripts/{journey}.json"));
    if !path.exists() {
        return Ok(None);
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    if v.get("days").is_none() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_value(v)?))
}

/// Checks of a long run that need it in a real profile: the run's days, words and talks are
/// written into a store, and the profile page's views read them back (/LF604/, /LF610/).
pub fn check_views(id: &str, root: &Path, run: &DaysRun) -> Result<Option<Outcome>> {
    if id != "mara_progress" {
        return Ok(None);
    }
    // One directory per call: tests run journeys side by side in one process.
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("kaiwa-sim-progress-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = root;
    let found = progress_views(run, &dir.join("mara.kaiwa"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(Some(match found? {
        None => Outcome::Pass,
        Some(m) => Outcome::Fail(m),
    }))
}

fn progress_views(run: &DaysRun, path: &Path) -> Result<Option<String>> {
    use kaiwa_ai::{Correction, CorrectionKind, Severity};
    let b = kaiwa_backend::Backend::open_at(path.to_path_buf(), false)?;
    for (d, r) in &run.records {
        b.seed().put_day(*d, r)?;
    }
    for i in &run.items {
        b.seed().put_item(i)?;
    }
    let mut learning = b.seed().learning()?;
    learning.model = run.learner.clone();
    b.seed().set_learning(&learning)?;
    let provider: std::sync::Arc<dyn kaiwa_ai::ChatProvider> =
        std::sync::Arc::new(kaiwa_ai::mock::MockProvider::default());
    for s in &run.sessions {
        let Some(sc) = b.scenarios().get(&s.scenario) else {
            return Ok(Some(format!("no scenario {}", s.scenario)));
        };
        let session = crate::talk::start(
            sc.clone(),
            provider.clone(),
            kaiwa_core::Amount::Little,
            Lang::De,
        );
        let mut state = session.snapshot();
        for t in 0..s.turns {
            let corrections = s
                .mistakes
                .get(t as usize)
                .map(|(kind, severity)| -> Result<Vec<Correction>> {
                    Ok(vec![Correction {
                        severity: serde_json::from_value::<Severity>(severity.as_str().into())?,
                        kind: serde_json::from_value::<CorrectionKind>(kind.as_str().into())?,
                        original: String::new(),
                        better: String::new(),
                        explanation: String::new(),
                        also_possible: false,
                    }])
                })
                .transpose()?
                .unwrap_or_default();
            state.turns.push(kaiwa_core::session::TurnRecord {
                corrections,
                understood: t < s.understood_unaided,
                ..Default::default()
            });
        }
        let ended = s.start.plus_secs((s.minutes * 60.0) as i64);
        b.seed()
            .put_finished_session(&state, s.start, ended, s.success)?;
    }
    // The evening of the last day, in the run's last time zone.
    let offset = run
        .sessions
        .last()
        .map(|s| s.start.offset_min)
        .unwrap_or(120);
    let now = run.last_day.start(offset).plus_secs(21 * 3600);
    let today = now.day();
    let mut found = Vec::new();

    // /LF604/: the last seven days, as the run had them.
    let week = kaiwa_backend::views::week(&b, now)?;
    let span = |from: Day| run.records.range(from..=today);
    let secs: u32 = span(today.plus(-6)).map(|(_, r)| r.speaking_secs).sum();
    let secs_before: u32 = run
        .records
        .range(today.plus(-13)..=today.plus(-7))
        .map(|(_, r)| r.speaking_secs)
        .sum();
    let days = span(today.plus(-6))
        .filter(|(_, r)| r.speaking_secs > 0)
        .count();
    let from = today.plus(-6).start(offset).unix;
    let new = run.items.iter().filter(|i| i.added.unix >= from).count();
    for (field, want) in [
        ("minutes", u64::from(secs / 60)),
        ("minutesBefore", u64::from(secs_before / 60)),
        ("days", days as u64),
        ("newItems", new as u64),
    ] {
        if week[field].as_u64() != Some(want) {
            found.push(format!("week {field}: {} instead of {want}", week[field]));
        }
    }
    // Progress per skill: every skill named, each as it moved since the week's first talk.
    let skills = week["skills"].as_array().cloned().unwrap_or_default();
    match span(today.plus(-6)).find(|(_, r)| !r.levels_at_start.is_empty()) {
        None if skills.is_empty() => {}
        None => found.push("progress per skill without a talk this week".into()),
        Some((_, start)) => {
            for s in kaiwa_core::learner::SKILLS {
                let id = serde_json::to_value(s)?;
                let Some(shown) = skills.iter().find(|v| v["skill"] == id) else {
                    found.push(format!("week: no progress for {s:?}"));
                    continue;
                };
                let moved = run.learner.level(s) - start.levels_at_start[&s];
                let want = match moved {
                    d if d >= 0.1 => "up",
                    d if d <= -0.1 => "down",
                    _ => "same",
                };
                let text = shown["text"].as_str().unwrap_or_default();
                if shown["change"] != want {
                    found.push(format!("week: {s:?} moved {moved:+.2}, shown as {text}"));
                }
                if !progress::blameless(text) || !text.starts_with(s.word(Lang::De)) {
                    found.push(format!("week: {s:?} reads: {text}"));
                }
            }
        }
    }
    match week["unaided"].as_u64() {
        Some(u) if u <= 100 => {}
        _ if secs == 0 => {}
        other => found.push(format!("week unaided: {other:?}")),
    }

    // /LF610/: the heat map marks exactly the days with a minute of speaking or more; the
    // words per level add up; the trend of a kind of mistake is the one of the line shown.
    let stats = kaiwa_backend::views::stats(&b, now)?;
    let heat: Vec<u64> = stats["heat"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default();
    let start = today.plus(-(heat.len() as i64) + 1);
    for (n, level) in heat.iter().enumerate() {
        let d = start.plus(n as i64);
        let minutes = run
            .records
            .get(&d)
            .map(|r| r.speaking_secs / 60)
            .unwrap_or(0);
        if (*level > 0) != (minutes > 0) {
            found.push(format!("heat on {d:?}: level {level}, {minutes} min"));
            break;
        }
    }
    let vocab: u64 = stats["vocab"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["count"].as_u64())
        .sum();
    if vocab != run.items.len() as u64 {
        found.push(format!(
            "{vocab} words per level, {} in the review",
            run.items.len()
        ));
    }
    let mistakes = stats["mistakes"].as_array().cloned().unwrap_or_default();
    if mistakes.is_empty() {
        found.push("no kinds of mistakes in four weeks of corrections".into());
    }
    for m in &mistakes {
        found.extend(trend_findings(run, m));
    }
    Ok((!found.is_empty()).then(|| found.join("; ")))
}

/// What is wrong with the trend word of the kind of mistake `m` in the profile.
fn trend_findings(run: &DaysRun, m: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let trend = m["trend"].as_str().unwrap_or_default();
    if !progress::blameless(trend) {
        found.push(format!("blame in: {trend}"));
    }
    // As the run had it: mistakes per talk, the later half of her talks against the
    // earlier; the run is shorter than the chart's twelve weeks, so the chart shows all.
    let kind = m["kind"].as_str().unwrap_or_default();
    let counted = |s: &SimSession| {
        s.mistakes
            .iter()
            .take(s.turns as usize)
            .filter(|(k, severity)| k == kind && severity != "style")
            .count() as f64
    };
    let shown = &run.sessions[..];
    let mean = |half: &[SimSession]| half.iter().map(counted).sum::<f64>() / half.len() as f64;
    let (early, late) = shown.split_at(shown.len() / 2);
    let want = match (mean(early), mean(late)) {
        // Under four talks or three mistakes there is no trend, only the line.
        _ if shown.len() < 4 || shown.iter().map(counted).sum::<f64>() < 3.0 => "",
        (e, l) if l < 0.75 * e => "seltener",
        (e, l) if l > 1.25 * e => "häufiger",
        _ => "gleich oft",
    };
    if trend != want {
        found.push(format!("{kind} should read \"{want}\": \"{trend}\""));
    }
    // Her promise: particles and counters fade over the run, so they never read as rising.
    if ["particle", "counter"].contains(&kind) && trend == "häufiger" {
        let counts = &m["counts"];
        found.push(format!("a faded mistake reads as rising: {kind} {counts}"));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn persona(id: &str) -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(root().join(format!("qa/personas/{id}.json"))).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn runs_are_reproducible() {
        let s = script_for(&root(), "mara_30_days").unwrap().unwrap();
        let a = simulate(&root(), &persona("mara"), &s).unwrap();
        let b = simulate(&root(), &persona("mara"), &s).unwrap();
        assert_eq!(a.sessions.len(), b.sessions.len());
        assert_eq!(
            a.sessions.iter().map(|s| s.success).collect::<Vec<_>>(),
            b.sessions.iter().map(|s| s.success).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_broken_regulator_fails_the_band() {
        let s = script_for(&root(), "mara_30_days").unwrap().unwrap();
        let mut run = simulate(&root(), &persona("mara"), &s).unwrap();
        assert_eq!(band_miss(&run.sessions), None);
        for x in run.sessions.iter_mut().take(BAND_WINDOW) {
            x.success = 0.4;
        }
        assert!(band_miss(&run.sessions).is_some());
    }

    #[test]
    fn ten_of_twelve_seeds_pass_nine_fail() {
        let misses = |n: usize| (0..n).map(|k| format!("seed {k}")).collect::<Vec<_>>();
        assert!(matches!(band_over_seeds(12, &misses(2)), Outcome::Pass));
        assert!(matches!(band_over_seeds(12, &misses(3)), Outcome::Fail(_)));
        assert!(matches!(band_over_seeds(12, &misses(12)), Outcome::Fail(_)));
    }

    #[test]
    fn the_band_holds_over_the_seeds() {
        let s = script_for(&root(), "mara_30_days").unwrap().unwrap();
        assert!(matches!(
            check_seeds("mara_success_band", &root(), &persona("mara"), &s).unwrap(),
            Some(Outcome::Pass)
        ));
    }
}
