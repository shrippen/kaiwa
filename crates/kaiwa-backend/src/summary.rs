//! The summary page of a finished talk: what the end of the session did, in words
//! (/LF310/, /LF603/, /LF605/), and the look back at what went well (/LF608/).

use kaiwa_core::Lang;
use kaiwa_core::feedback::{Shown, kind_word, severity_word};
use kaiwa_core::{Session, Summary, lookback, recap};
use serde_json::{Value, json};

use crate::{Backend, Recorded, lookup};

/// One correction as the pages show it.
pub fn shown_view(s: &Shown, lang: Lang) -> Value {
    let tier_text = if s.correction.also_possible {
        lang.pick("Auch möglich", "Also possible")
    } else {
        severity_word(s.correction.severity, lang)
    };
    json!({
        "tier": s.tier,
        "tierText": tier_text,
        "meta": kind_word(s.correction.kind, lang),
        "parts": s.parts,
        "better": s.correction.better,
        "explanation": s.correction.explanation,
        "interrupts": s.interrupts,
    })
}

/// The goals of a talk with which are reached, during the talk and on the summary. `cheer` is
/// the character's word for a goal reached (/LF124/). `new` marks the goals met in the turn
/// just taken (`fresh`, the turn's `goals_met_now`), in whatever order; none for goals met
/// earlier or when a talk is reopened.
pub fn goals_view(s: &Session, lang: Lang, fresh: &[String]) -> Vec<Value> {
    let met = s.summary().goals_met;
    let cheer = s.scenario.cheer();
    s.goals()
        .iter()
        .map(|g| {
            json!({
                "id": g.id,
                "text": g.text.get(lang),
                "done": met.contains(&g.id),
                "new": fresh.contains(&g.id),
                "cheer": cheer,
            })
        })
        .collect()
}

/// What the session says about itself at the end: goals met, the top corrections, the
/// review, the turns by kind.
pub fn summary_view(s: &Session, lang: Lang) -> Value {
    let sum: Summary = s.summary();
    json!({
        "goalsMet": sum.goals_met.len(),
        "goalsTotal": sum.goals_total,
        "top": sum.top.iter().map(|x| shown_view(x, lang)).collect::<Vec<_>>(),
        "review": sum.review,
        "spoken": sum.spoken_turns,
        "typed": sum.typed_turns,
        "helps": sum.helps_used,
    })
}

/// The learner's sentences that worked without help, with furigana as the transcript has them.
fn unaided_view(s: &Session) -> Vec<Value> {
    lookback::unaided(s.turns())
        .iter()
        .map(|t| {
            let line = if t.markup.is_empty() {
                lookup::own_line(&t.learner)
            } else {
                lookup::line(&t.markup)
            };
            json!({ "text": t.learner, "segments": line["segments"] })
        })
        .collect()
}

impl Backend {
    /// Today's daily goal for the lantern at the end of a talk; null with gamification off (/LF605/).
    fn goal_view(&self) -> anyhow::Result<Value> {
        let p = self.store.profile()?;
        if !p.gamification {
            return Ok(Value::Null);
        }

        let goal = crate::week::goal(&p, &self.opened_today(crate::now())?);
        Ok(json!({
            "spoken": goal.spoken,
            "value": goal.value,
            "met": goal.met,
            "streak": goal.streak,
            "fraction": goal.fraction,
        }))
    }

    /// The talk the path offers now; `None` when the path is played through.
    fn next_on_path(&self) -> anyhow::Result<Option<String>> {
        let course = self.store.learning()?.course;
        Ok(self.curriculum.next_scenario(&course))
    }

    /// The summary of a recorded talk, and why the profile could not be read if it could not:
    /// the page then shows the summary with the defaults and says so.
    pub fn recorded_view(&self, r: &Recorded, s: &Session, lang: Lang) -> (Value, Option<String>) {
        let profile = self.profile();
        let unread = profile.as_ref().err().map(|e| e.to_string());
        let gamification = profile.map(|p| p.gamification).unwrap_or(true);

        // A stamp only for the talk that just became done (/LF613/).
        let stamp = (gamification && r.scenario_done)
            .then(|| crate::stamps::earned(self, &s.scenario.id, lang));
        let (stamp, no_stamp) = match stamp.transpose() {
            Ok(stamp) => (stamp, None),
            Err(e) => (None, Some(e.to_string())),
        };
        let (goal, no_goal) = match self.goal_view() {
            Ok(goal) => (goal, None),
            Err(e) => (Value::Null, Some(e.to_string())),
        };
        let (next, no_next) = match self.next_on_path() {
            Ok(next) => (next, None),
            Err(e) => (None, Some(e.to_string())),
        };
        let change = r.change.as_ref().map(|c| c.words(lang));
        let view = json!({
            "xp": if gamification { Some(r.xp) } else { None },
            "xpWhy": if gamification { s.summary().xp.explain(lang) } else { Vec::new() },
            "change": change,
            "newItems": r.new_items,
            "scenarioDone": r.scenario_done,
            "stamp": stamp,
            "minutes": r.day.speaking_secs / 60,
            "unaided": unaided_view(s),
            "farewell": recap::farewell(s.scenario.register),
            "goal": goal,
            "next": next,
        });
        (view, unread.or(no_stamp).or(no_goal).or(no_next))
    }
}

#[cfg(test)]
mod tests {
    use kaiwa_core::progress::DayRecord;

    use super::*;
    use crate::TempBackend;
    use kaiwa_core::recap;

    const XP: u32 = 40;

    fn recorded() -> Recorded {
        Recorded {
            success: 1.0,
            change: None,
            scenario_done: false,
            new_items: 2,
            xp: XP,
            day: DayRecord::default(),
        }
    }

    fn session(b: &Backend) -> Session {
        let scenario = b.scenarios.values().next().unwrap().clone();
        b.new_talk(scenario).unwrap().0
    }

    #[test]
    fn xp_shows_only_with_gamification_on() {
        let b = TempBackend::new("summary-xp", false).unwrap();
        let s = session(&b);

        let (view, unread) = b.recorded_view(&recorded(), &s, Lang::En);
        assert_eq!(view["xp"], XP);
        assert_eq!(view["newItems"], 2);
        assert!(unread.is_none());

        b.store.update_profile(|p| p.gamification = false).unwrap();
        let (view, unread) = b.recorded_view(&recorded(), &s, Lang::En);
        assert!(view["xp"].is_null());
        assert!(view["xpWhy"].as_array().unwrap().is_empty());
        assert!(unread.is_none());
    }

    #[test]
    fn the_goals_say_which_are_reached() {
        let b = TempBackend::new("summary-goals", false).unwrap();
        let s = session(&b);

        let goals = goals_view(&s, Lang::En, &[]);

        assert_eq!(goals.len(), s.goals().len());
        assert!(
            goals
                .iter()
                .all(|g| g["done"] == false && g["id"].is_string())
        );
        assert_eq!(summary_view(&s, Lang::En)["goalsTotal"], goals.len());
        assert_eq!(summary_view(&s, Lang::En)["goalsMet"], 0);
    }

    /// /LF124/: every goal carries the character's word for it; the page holds none.
    #[test]
    fn each_goal_carries_the_characters_cheer() {
        let b = TempBackend::new("summary-cheer", false).unwrap();
        let s = session(&b);

        let goals = goals_view(&s, Lang::En, &[]);

        assert!(!goals.is_empty());
        assert!(goals.iter().all(|g| g["cheer"] == s.scenario.cheer()));
        assert!(!s.scenario.cheer().is_empty());
    }

    /// /LF124/: the goals name the ones met in this turn, whatever their place in the list.
    /// Goals met earlier, or already when a talk is reopened, are not new.
    #[test]
    fn the_goals_name_those_met_this_turn() {
        let b = TempBackend::new("summary-new", false).unwrap();
        let s = session(&b);
        let ids: Vec<String> = s.goals().iter().map(|g| g.id.clone()).collect();
        assert!(ids.len() >= 2);
        let (first, second) = (ids[0].clone(), ids[1].clone());
        let with_met = |met: &[&String]| {
            let mut state = s.snapshot();
            state.goals_met = met.iter().map(|g| (*g).clone()).collect();
            let scenario = s.scenario.clone();
            b.continued_talk(scenario, state).unwrap().0
        };
        let news = |s: &Session, fresh: &[String]| -> Vec<bool> {
            goals_view(s, Lang::En, fresh)
                .iter()
                .map(|g| g["new"] == true)
                .collect()
        };
        let none = vec![false; ids.len()];
        let mut only_second = none.clone();
        only_second[1] = true;
        let mut only_first = none.clone();
        only_first[0] = true;

        // Nothing met, nothing new.
        assert_eq!(news(&s, &[]), none);
        // The second goal first: it is the new one.
        let s2 = with_met(&[&second]);
        assert_eq!(news(&s2, std::slice::from_ref(&second)), only_second);
        // Then the first: only it is new, the second is met but not new.
        let s3 = with_met(&[&first, &second]);
        assert_eq!(news(&s3, std::slice::from_ref(&first)), only_first);
        // The same goals reopened: met, none new.
        assert_eq!(news(&s3, &[]), none);
        assert!(
            goals_view(&s3, Lang::En, &[])
                .iter()
                .take(2)
                .all(|g| g["done"] == true)
        );
    }

    /// /LF608/: the sentences that worked, the goodbye and the goal, for the look back.
    #[test]
    fn the_look_back_has_sentences_goodbye_and_goal() {
        // The demo's recorded tutor understands this line.
        let b = TempBackend::new("summary-lookback", true).unwrap();
        let scenario = b.scenarios["n5-02-jikoshoukai"].clone();
        let mut s = b.new_talk(scenario).unwrap().0;
        let said = "マラです。よろしくおねがいします。";
        s.turn(said, kaiwa_core::Input::Spoken).unwrap();
        let now = crate::now();
        let rec = DayRecord {
            speaking_secs: 200,
            ..Default::default()
        };
        b.store.put_day(now.day(), &rec).unwrap();

        let (view, _) = b.recorded_view(&recorded(), &s, Lang::De);

        assert_eq!(view["unaided"][0]["text"], said);
        assert!(view["unaided"][0]["segments"].as_array().unwrap().len() > 1);
        assert_eq!(view["farewell"], recap::farewell(s.scenario.register));
        let goal = &view["goal"];
        assert_eq!(goal["spoken"], 3, "{goal}");
        assert_eq!(goal["value"], 5);
        assert_eq!(goal["met"], false);
        let today = crate::views::today(&b, now).unwrap();
        assert_eq!(goal["streak"], today["streakDays"]);
        assert_eq!(goal["fraction"], today["goalFraction"]);
        assert_eq!(view["next"], today["next"]["id"]);

        b.store.update_profile(|p| p.gamification = false).unwrap();
        let (view, _) = b.recorded_view(&recorded(), &s, Lang::De);
        assert!(view["goal"].is_null());
        assert_eq!(view["unaided"][0]["text"], said);
    }

    #[test]
    fn an_unreadable_profile_is_returned_and_the_summary_has_defaults() {
        let b = TempBackend::new("summary-unread", false).unwrap();
        let s = session(&b);
        let db = rusqlite::Connection::open(&b.path).unwrap();
        // The profile row holds a string, not a profile.
        db.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('profile', '\"unreadable\"')",
            [],
        )
        .unwrap();

        let (view, unread) = b.recorded_view(&recorded(), &s, Lang::En);

        assert!(unread.is_some());
        assert_eq!(view["xp"], XP);
        assert_eq!(view["newItems"], 2);
    }
}
