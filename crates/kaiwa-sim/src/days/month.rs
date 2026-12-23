//! A long run, day by day:
//!
//! ```text
//! day ─► forget ─► today's slots ─► session: reviews ─► talk ─► book
//!                                                   └─► path done: more reviews
//! ```

use std::{collections::BTreeMap, path::Path};

use anyhow::{Context, Result};
use kaiwa_core::booking::book_talk;
use kaiwa_core::clock::{Day, Moment};
use kaiwa_core::curriculum::{CourseProgress, Curriculum};
use kaiwa_core::difficulty::{Difficulty, KNOBS, Regulator};
use kaiwa_core::learner::{Evidence, LearnerModel, Skill};
use kaiwa_core::progress::{
    DailyGoal, DayRecord, XP_GOAL, XP_REVIEW, streak, streak_note, talk_secs, turn_xp,
};
use kaiwa_core::session::Input;
use kaiwa_core::srs::{self, Grade, Item};
use kaiwa_core::{Lang, Stats};
use serde_json::Value;

use super::persona::{self, Persona, Slot};
use super::{DaysRun, DaysScript, Rng, SimSession, p_success};

/// What the learner did with the due items before a talk.
struct Reviewed {
    refresher: bool,
    /// Items due when the session began.
    due: usize,
    count: u32,
}

/// The turns and goals of one simulated talk.
struct Talked {
    stats: Stats,
    /// Spoken turns without a mistake in form.
    clean: u32,
    turns: u32,
    typed: u32,
    /// Targets the talk had.
    goals: u32,
}

/// The state a long run carries from day to day.
pub(super) struct Month<'a> {
    script: &'a DaysScript,
    persona: Persona,
    goal: DailyGoal,
    curriculum: Curriculum,
    rng: Rng,
    /// The truth the simulation plays.
    ability: BTreeMap<Skill, f64>,
    start_ability: BTreeMap<Skill, f64>,
    /// The model Kaiwa builds of that truth.
    learner: LearnerModel,
    regulator: Regulator,
    course: CourseProgress,
    /// Planted error id → times corrected.
    corrected: BTreeMap<String, u32>,
    /// See `DaysRun::errors`.
    errors: BTreeMap<String, (u32, u32)>,
    items: Vec<Item>,
    records: BTreeMap<Day, DayRecord>,
    sessions: Vec<SimSession>,
    texts: Vec<String>,
    last_practice: Option<Moment>,
    first_day: Day,
    /// Local offset in minutes.
    offset: i32,
}

/// The script's start, an ISO date.
fn first_day(start: &str) -> Day {
    let p: Vec<u32> = start.split('-').filter_map(|x| x.parse().ok()).collect();
    Day::from_ymd(p[0] as i32, p[1], p[2])
}

impl<'a> Month<'a> {
    pub(super) fn new(root: &Path, persona: &Value, script: &'a DaysScript) -> Result<Self> {
        let curriculum =
            Curriculum::from_dir(&root.join("data/curriculum")).context("data/curriculum")?;
        let ability = persona::true_ability(persona);
        let learner = persona::placed(persona);

        Ok(Month {
            script,
            persona: Persona::read(persona),
            goal: DailyGoal::Minutes(script.daily_goal_minutes.unwrap_or(5)),
            curriculum,
            rng: Rng(script.seed ^ 0x006B_6169_7761),
            start_ability: ability.clone(),
            ability,
            regulator: Regulator::new(Difficulty::for_learner(&learner)),
            learner,
            course: CourseProgress::default(),
            corrected: BTreeMap::new(),
            errors: BTreeMap::new(),
            items: Vec::new(),
            records: BTreeMap::new(),
            sessions: Vec::new(),
            texts: Vec::new(),
            last_practice: None,
            first_day: first_day(&script.start),
            offset: script.offset_hours * 60,
        })
    }

    pub(super) fn day(&mut self, sim_day: u32) {
        if let Some(tz) = &self.script.tz_change
            && sim_day == tz.day
        {
            self.offset = tz.offset_hours * 60;
        }
        let date = self.first_day.plus(i64::from(sim_day));

        // The truth forgets a little every day.
        for (s, a) in self.ability.iter_mut() {
            *a = (*a - self.persona.forgetting).max(self.start_ability[s] - 0.3);
        }
        if self.persona.on_break(sim_day) {
            return;
        }

        let todays = self
            .persona
            .todays(self.script, sim_day, date, &mut self.rng);
        for slot in todays {
            let at = date.start(self.offset).plus_secs(slot.secs);
            self.session(sim_day, at, &slot);
        }
    }

    pub(super) fn finish(mut self) -> DaysRun {
        let last_day = self.first_day.plus(i64::from(self.script.days) - 1);
        if self.persona.gamification {
            self.note_streak(last_day);
        }

        DaysRun {
            script: self.script.clone(),
            goal: self.goal,
            gamification: self.persona.gamification,
            sessions: self.sessions,
            records: self.records,
            items: self.items,
            errors: self.errors,
            course: self.course,
            curriculum: self.curriculum,
            regulator: self.regulator,
            learner: self.learner,
            first_day: self.first_day,
            last_day,
            texts: self.texts,
        }
    }

    fn note_streak(&mut self, day: Day) {
        let s = streak(&self.records, self.goal, &[], day);
        self.texts.push(streak_note(&s, day, Lang::De));
    }

    /// Reviews first (/LF230/, /LF231/), then the conversation.
    fn session(&mut self, sim_day: u32, at: Moment, slot: &Slot) {
        let reviewed = self.reviews(at, &slot.surface);

        // Reviews lock nothing (T-06), so the path has no next scenario only when it is played
        // through; then the learner reviews instead (R-02).
        let Some(scenario) = self.curriculum.next_scenario(&self.course) else {
            let extra = self.more_reviews(at);
            self.book_reviews(at, reviewed.count + extra);
            self.practised(at, slot.minutes);
            return;
        };

        let unit = self.curriculum.unit_of(&scenario).map(|u| u.id.clone());
        let d = self.regulator.difficulty.clone();
        let levels = (d.listening_level(), d.content_level());

        let mut talk = Talked {
            stats: Stats::default(),
            clean: 0,
            turns: (slot.minutes * 2.0).round().max(2.0) as u32,
            typed: 0,
            goals: d.goals().min(4) as u32,
        };
        let mut xp = reviewed.count * XP_REVIEW;
        xp += self.turns(&mut talk, levels);
        let mistakes = self.mistakes(&mut talk.stats, unit.as_deref(), at);
        self.goals(&mut talk, levels.1);
        xp += XP_GOAL * talk.stats.goals_met;
        let success = talk.stats.success();
        self.new_words(&scenario, at);

        // The model learns from the session; the regulator moves one knob at most.
        let ev = evidence_of(&talk.stats, levels, talk.clean);
        let levels_before = levels_of(&self.learner);
        let change = book_talk(
            &mut self.learner,
            &mut self.regulator,
            &mut self.course,
            &ev,
            &scenario,
            success,
            talk.stats.goals_met == talk.goals,
        )
        .change;
        self.practice(slot.minutes);
        self.book_day(at, levels_before, &talk, (slot.minutes, reviewed.count, xp));
        self.practised(at, slot.minutes);

        self.sessions.push(SimSession {
            sim_day,
            start: at,
            minutes: slot.minutes,
            scenario,
            success,
            turns: talk.turns,
            typed: talk.typed,
            reviews: reviewed.count,
            refresher: reviewed.refresher,
            due: reviewed.due,
            changes: usize::from(change.is_some()),
            level: KNOBS
                .iter()
                .map(|k| u32::from(self.regulator.difficulty.get(*k)))
                .sum(),
            xp,
            understood_unaided: talk.stats.understood_unaided,
            mistakes,
        });
    }

    /// The due items: five in the plasmoid, ten in the app.
    fn reviews(&mut self, at: Moment, surface: &str) -> Reviewed {
        let limit = if surface == "plasmoid" { 5 } else { 10 };
        let refresher = srs::refresher(at, self.last_practice);
        if refresher {
            self.note_streak(at.day());
            // Ten are ten (T-07): the rest of what is due moves to the next days.
            srs::spread_after_break(&mut self.items, at);
        }

        let due_now = srs::due(&self.items, at, usize::MAX).len();
        let due: Vec<String> = srs::due(&self.items, at, limit)
            .iter()
            .map(|i| i.text.clone())
            .collect();

        let mut count = 0;
        for text in &due {
            let Some(item) = self.items.iter_mut().find(|i| &i.text == text) else {
                continue;
            };
            let p = 0.45 + 0.5 * item.retrievability(at);
            let right = self.rng.chance(p);
            let helped = self.rng.chance(self.persona.hint_usage * 0.5);
            item.review(Grade::of(right, helped, false), at);
            if let Some(unit) = &item.unit {
                self.course.reviewed(unit, right);
            }
            // A planted error whose item comes back while it still lasts.
            if let Some(e) = self.persona.errors.iter().find(|e| e.right == item.text)
                && e.fade(&self.corrected) >= 0.1
            {
                self.errors.entry(e.id.clone()).or_default().1 += 1;
            }
            count += 1;
        }

        Reviewed {
            refresher,
            due: due_now,
            count,
        }
    }

    /// The path is played through: items with a unit, due or not, ten at most.
    fn more_reviews(&mut self, at: Moment) -> u32 {
        let to_review: Vec<String> = self
            .items
            .iter()
            .filter(|i| i.unit.is_some())
            .map(|i| i.text.clone())
            .take(10)
            .collect();

        let mut count = 0;
        for text in &to_review {
            let Some(item) = self.items.iter_mut().find(|i| &i.text == text) else {
                continue;
            };
            let right = self.rng.chance(0.45 + 0.5 * item.retrievability(at));
            item.review(Grade::of(right, false, false), at);
            if let Some(unit) = &item.unit {
                self.course.reviewed(unit, right);
            }
            count += 1;
        }
        count
    }

    /// The learner's turns at listening level `lis` and content level `con`; returns their XP.
    fn turns(&mut self, talk: &mut Talked, (lis, con): (f64, f64)) -> u32 {
        let mut xp = 0;
        for n in 0..talk.turns {
            let st = &mut talk.stats;
            st.turns += 1;
            let p_l = p_success(self.ability[&Skill::Listening], lis);
            let p_s = p_success(self.ability[&Skill::Speaking], con);

            let input = if self.rng.chance(self.script.typed_share) {
                talk.typed += 1;
                Input::Typed
            } else {
                Input::Spoken
            };
            // There is no text; a long one of its own earns the full XP of its input.
            let text = format!("Zug {n} der Sitzung {}", self.sessions.len());
            xp += turn_xp(&text, input, &[], false).0;

            if self.rng.chance(p_l) {
                st.understood += 1;
                st.understood_unaided += 1;
            } else if self.rng.chance(self.persona.hint_usage) {
                st.understood += 1;
                st.aids += 1;
            }
            if self.rng.chance(p_s) {
                talk.clean += 1;
            }
        }
        xp
    }

    /// Which planted errors happen; the shown ones are corrected and go into the review.
    fn mistakes(
        &mut self,
        st: &mut Stats,
        unit: Option<&str>,
        at: Moment,
    ) -> Vec<(String, String)> {
        let mut made = Vec::new();
        for e in &self.persona.errors {
            let rate = e.fade(&self.corrected);
            if !self.rng.chance(rate) {
                continue;
            }
            *st.mistakes.entry(e.kind.clone()).or_default() += 1;
            made.push((e.kind.clone(), e.severity.clone()));
            if !e.shown {
                continue;
            }
            *self.corrected.entry(e.id.clone()).or_default() += 1;
            self.errors.entry(e.id.clone()).or_default().0 += 1;
            let correction = srs::Corrected {
                better: e.right.clone(),
                kind: e.kind.clone(),
                original: None,
                cue: None,
            };
            let _ = srs::add_from_summary(
                &mut self.items,
                std::slice::from_ref(&e.right),
                &[correction],
                unit,
                at,
            );
        }
        made
    }

    /// The talk's targets at content level `con`.
    fn goals(&mut self, talk: &mut Talked, con: f64) {
        let st = &mut talk.stats;
        for _ in 0..talk.goals {
            let p_s = p_success(self.ability[&Skill::Speaking], con);
            if self.rng.chance(p_s) {
                st.goals_met += 1;
                st.goals_unaided += 1;
            } else if self.rng.chance(self.persona.hint_usage + 0.3) {
                st.goals_met += 1;
                st.helps += 1;
            }
        }
    }

    /// Two new words of the unit per session go into the review (the app takes them from the
    /// analysis).
    fn new_words(&mut self, scenario: &str, at: Moment) {
        let Some(u) = self.curriculum.unit_of(scenario) else {
            return;
        };
        let fresh: Vec<String> = u
            .words
            .iter()
            .filter(|w| !self.items.iter().any(|i| &i.text == *w))
            .take(2)
            .cloned()
            .collect();
        srs::add_from_summary(&mut self.items, &fresh, &[], Some(&u.id), at);
    }

    /// The truth learns from practice, with diminishing returns per session: about a tenth of
    /// a level per week of short daily sessions.
    fn practice(&mut self, minutes: f64) {
        for a in self.ability.values_mut() {
            *a += 0.05 * (1.0 - (-minutes / 20.0).exp());
        }
    }

    /// The day of a session that was reviews only.
    fn book_reviews(&mut self, at: Moment, reviews: u32) {
        let rec = self.records.entry(at.day()).or_default();
        if rec.levels_at_start.is_empty() {
            rec.levels_at_start = levels_of(&self.learner);
        }
        // The core's rule: the day keeps the goal it had (/LF602/).
        rec.keep_goal(at.day(), at.day(), self.goal);
        rec.reviews_done += reviews;
        rec.xp += reviews * XP_REVIEW;
    }

    /// The day of a session with a talk.
    fn book_day(
        &mut self,
        at: Moment,
        levels_before: BTreeMap<Skill, f64>,
        talk: &Talked,
        (minutes, reviews, xp): (f64, u32, u32),
    ) {
        let rec = self.records.entry(at.day()).or_default();
        rec.goal = Some(self.goal);
        rec.reviews_done += reviews;
        rec.add_talk(
            levels_before,
            talk_secs(minutes * 60.0, talk.turns, talk.typed),
            talk.typed,
            xp,
            talk.stats.goals_met == talk.goals,
        );
    }

    fn practised(&mut self, at: Moment, minutes: f64) {
        self.last_practice = Some(at.plus_secs((minutes * 60.0) as i64));
    }
}

/// What a simulated session shows the model: listening at `lis`, speaking and fluency at `con`.
fn evidence_of(st: &Stats, (lis, con): (f64, f64), clean: u32) -> Evidence {
    let mut ev = Evidence {
        mistakes: st.mistakes.clone(),
        turns: st.turns,
        ..Default::default()
    };
    ev.at_level.insert(
        Skill::Listening,
        (lis, f64::from(st.understood_unaided) / f64::from(st.turns)),
    );
    ev.at_level.insert(
        Skill::Speaking,
        (con, f64::from(clean) / f64::from(st.turns)),
    );
    if st.goals_met > 0 {
        ev.at_level.insert(
            Skill::Fluency,
            (con, f64::from(st.goals_unaided) / f64::from(st.goals_met)),
        );
    }
    ev
}

/// The model's level per skill, as a day record keeps it (/LF604/).
fn levels_of(m: &LearnerModel) -> BTreeMap<Skill, f64> {
    kaiwa_core::learner::SKILLS
        .iter()
        .map(|s| (*s, m.level(*s)))
        .collect()
}
