//! The surprise talk (/LF609/): at most once a day, while the daily goal is open, the start
//! page offers a short talk with a character who is not named, on a scenario of the units
//! already done. The offer carries a token, not the scenario: the page starts a talk on the
//! token ([`SURPRISE`]), and `Talk::start` takes the offer and books the day.

use kaiwa_core::Event;
use kaiwa_core::clock::Moment;
use kaiwa_core::recap;
use serde_json::{Value, json};

use crate::keys::Key;
use crate::{Backend, journal};

/// What the page starts a talk on to answer the offer.
pub(crate) const SURPRISE: &str = "surprise";

/// What the offer says the talk lasts.
const MINUTES: u32 = 2;

impl Backend {
    /// The scenario on offer today, if any: not used today, goal open, done scenarios exist.
    pub(crate) fn surprise_scenario(&self, now: Moment) -> anyhow::Result<Option<String>> {
        let p = self.store.profile()?;
        let today = now.day();
        let record = self.store.days()?.get(&today).cloned().unwrap_or_default();
        if !recap::surprise_open(today, p.surprise_used, record.met(p.daily_goal)) {
            return Ok(None);
        }
        let done: Vec<String> = self
            .store
            .learning()?
            .course
            .scenarios_done
            .into_iter()
            .filter(|id| self.scenarios.get(id).is_some_and(|s| s.unit != "frei"))
            .collect();
        Ok(recap::surprise_pick(&done, today).map(str::to_string))
    }

    /// Takes today's offer: its scenario, and the day booked as used. What went wrong comes
    /// back in the list; without an offer there is no scenario.
    pub(crate) fn take_surprise(&self, now: Moment) -> (Option<String>, Vec<anyhow::Error>) {
        let offered = match self.surprise_scenario(now) {
            Ok(id) => id,
            Err(e) => return (None, vec![e]),
        };
        if offered.is_none() {
            return (None, Vec::new());
        }
        let used = Event::Setting {
            key: Key::SurpriseUsed.name().into(),
            value: now.day().0.to_string(),
        };
        let failed = journal::record(self, &used, now).err().map(Into::into);
        (offered, failed.into_iter().collect())
    }
}

/// The offer for the start page, `{ "talk", "minutes" }`; `null` when there is none.
pub(crate) fn view(st: &Backend, now: Moment) -> anyhow::Result<Value> {
    Ok(st.surprise_scenario(now)?.map_or(
        Value::Null,
        |_| json!({ "talk": SURPRISE, "minutes": MINUTES }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow::Talk;

    fn done(b: &Backend, ids: &[&str]) {
        let mut learning = b.store.learning().unwrap();
        learning
            .course
            .scenarios_done
            .extend(ids.iter().map(|s| s.to_string()));
        b.store.set_learning(&learning).unwrap();
    }

    #[test]
    fn nothing_done_nothing_offered() {
        let b = crate::TempBackend::new("surprise-none", false).unwrap();
        assert!(view(&b, crate::now()).unwrap().is_null());
        assert!(Talk::start(&b, SURPRISE, crate::now()).opened.is_none());
    }

    #[test]
    fn a_done_scenario_is_offered_the_same_all_day_without_naming_it() {
        let b = crate::TempBackend::new("surprise-offer", false).unwrap();
        done(&b, &["n5-01-aisatsu", "n5-02-jikoshoukai"]);
        let now = crate::now();
        let a = view(&b, now).unwrap();
        assert_eq!(a, json!({ "talk": SURPRISE, "minutes": MINUTES }));
        assert_eq!(a, view(&b, now.plus_secs(60)).unwrap());
        let today = crate::views::today(&b, now).unwrap();
        assert_eq!(today["cards"]["surprise"], a);
    }

    #[test]
    fn an_open_goal_is_needed() {
        let b = crate::TempBackend::new("surprise-goal", false).unwrap();
        done(&b, &["n5-01-aisatsu"]);
        let now = crate::now();
        let goal = kaiwa_core::progress::DayRecord {
            speaking_secs: 600,
            ..Default::default()
        };
        b.store.put_day(now.day(), &goal).unwrap();
        assert!(view(&b, now).unwrap().is_null());
        assert!(Talk::start(&b, SURPRISE, now).opened.is_none());
    }

    #[test]
    fn answering_starts_a_short_talk_on_a_done_scenario_once_a_day() {
        let b = crate::TempBackend::new("surprise-once", false).unwrap();
        done(&b, &["n5-01-aisatsu"]);
        let now = crate::now();
        let started = Talk::start(&b, SURPRISE, now);
        assert!(started.failed.is_empty());
        let talk = started.opened.unwrap().unwrap().talk;
        assert_eq!(talk.session().scenario.id, "n5-01-aisatsu");
        let goals = |t: &Talk| {
            t.session()
                .difficulty
                .get(kaiwa_core::difficulty::Knob::Goals)
        };
        assert_eq!(goals(&talk), 0, "two goals, as a short talk");
        assert_eq!(b.store.profile().unwrap().surprise_used, Some(now.day()));

        // Used up for today, back tomorrow.
        assert!(view(&b, now).unwrap().is_null());
        assert!(Talk::start(&b, SURPRISE, now).opened.is_none());
        assert!(!view(&b, now.plus_secs(86_400)).unwrap().is_null());
    }

    #[test]
    fn another_talk_is_neither_short_nor_uses_the_offer() {
        let b = crate::TempBackend::new("surprise-other", false).unwrap();
        done(&b, &["n5-01-aisatsu"]);
        let now = crate::now();
        let other = Talk::start(&b, "n5-02-jikoshoukai", now)
            .opened
            .unwrap()
            .unwrap();
        assert_eq!(other.talk.session().scenario.id, "n5-02-jikoshoukai");
        assert!(!view(&b, now).unwrap().is_null());
    }
}
