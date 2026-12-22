//! The Monday review of last week on the start page (/LF612/): the minutes spoken, the new
//! words, the kind of mistake that fell most and a line of the character the learner spoke
//! with most. Which week, which kind and which character is decided in `kaiwa_core::recap`.
//! "Ausblenden" is the setting `weekHidden` with the card's day (`today.cards.weekReview.day`).

use std::collections::BTreeMap;

use kaiwa_core::clock::{Day, Moment};
use kaiwa_core::recap;
use kaiwa_core::scenario::Register;
use kaiwa_core::srs::ItemKind;
use serde_json::{Value, json};

use crate::Backend;
use crate::views::kind_word;

const DAY_SECS: i64 = 86_400;
/// Talks of the week and the one before it.
const TWO_WEEKS: i64 = 14;
/// A margin for the zone, so the first day of the earlier week is in.
const MARGIN_DAYS: i64 = 2;

/// A talk of one of the two weeks: its day, the character, their register and the mistakes
/// of each kind.
struct Talk {
    day: Day,
    name: Option<String>,
    register: Option<Register>,
    made: BTreeMap<String, u32>,
}

impl Backend {
    /// The finished talks of the two weeks before `to`, with their mistakes.
    fn talks_before(&self, to: Day, now: Moment) -> anyhow::Result<Vec<Talk>> {
        let from = now.unix - (TWO_WEEKS + MARGIN_DAYS) * DAY_SECS;
        let mut talks = Vec::new();
        for row in self.store.finished_since(from)? {
            if row.started.day() >= to {
                continue;
            }
            let Ok(state) = self.store.session_state(&row.id) else {
                continue;
            };
            let mut made: BTreeMap<String, u32> = BTreeMap::new();
            for t in state.turns.iter().filter(|t| !t.incomplete) {
                for kind in kaiwa_core::session::mistake_kinds(t) {
                    *made.entry(kind).or_default() += 1;
                }
            }
            let scenario = self.scenarios.get(&row.scenario);
            talks.push(Talk {
                day: row.started.day(),
                name: scenario.and_then(|s| s.name.clone()),
                register: scenario.map(|s| s.register),
                made,
            });
        }
        Ok(talks)
    }
}

/// The talks of `week` (first day, day after the last) and their mistakes per kind.
fn mistakes(talks: &[Talk], week: (Day, Day)) -> recap::Mistakes {
    let mut sum = recap::Mistakes::default();
    for t in talks.iter().filter(|t| t.day >= week.0 && t.day < week.1) {
        sum.talks += 1;
        for (kind, n) in &t.made {
            *sum.kinds.entry(kind.clone()).or_default() += n;
        }
    }
    sum
}

/// "Partikel seltener falsch" for the kind that fell most; `None` when none fell.
fn fell(talks: &[Talk], week: (Day, Day), lang: kaiwa_core::Lang) -> Option<Value> {
    let before = (week.0.plus(-7), week.0);
    let kind = recap::fell_most(&mistakes(talks, before), &mistakes(talks, week))?;
    let word = kind_word(&kind, lang);
    Some(json!({
        "kind": kind,
        "text": lang.pick(format!("{word} seltener falsch"), format!("{word} less often wrong")),
    }))
}

/// The line of the character spoken with most in `week`; `None` without a named one.
fn line(talks: &[Talk], week: (Day, Day)) -> Option<Value> {
    let of_week: Vec<&Talk> = talks
        .iter()
        .filter(|t| t.day >= week.0 && t.day < week.1 && t.name.is_some())
        .collect();
    let names: Vec<String> = of_week.iter().filter_map(|t| t.name.clone()).collect();
    let name = recap::favourite(&names)?;
    let register = of_week
        .iter()
        .rev()
        .find(|t| t.name.as_deref() == Some(name))
        .and_then(|t| t.register)?;
    Some(json!({ "name": name, "text": recap::praise(register) }))
}

/// The count of the figure, or `Null` when there is none.
fn figure(n: usize) -> Value {
    if n == 0 { Value::Null } else { json!(n) }
}

/// The review card, `{ "day", "minutes", "newWords", "fell", "line" }`, each but `day` `null`
/// without a figure;
/// `null` itself when it is not Monday, it was hidden, or last week brought nothing. With
/// gamification off there is no line.
pub(crate) fn view(st: &Backend, now: Moment) -> anyhow::Result<Value> {
    let p = st.store.profile()?;
    let today = now.day();
    let Some(week) = recap::last_week(today).filter(|_| recap::review_open(today, p.week_hidden))
    else {
        return Ok(Value::Null);
    };
    let days = st.store.days()?;
    let minutes: u32 = (week.0.0..week.1.0)
        .map(|d| days.get(&Day(d)).map_or(0, |r| r.speaking_secs / 60))
        .sum();
    let talks = st.talks_before(today, now)?;
    let spoke = talks.iter().any(|t| t.day >= week.0);
    if minutes == 0 && !spoke {
        return Ok(Value::Null);
    }
    let words = st
        .store
        .items()?
        .iter()
        .filter(|i| i.kind == ItemKind::Word && i.added.day() >= week.0 && i.added.day() < week.1)
        .count();
    Ok(json!({
        "day": today.0,
        "minutes": figure(minutes as usize),
        "newWords": figure(words),
        "fell": fell(&talks, week, p.ui_lang),
        "line": line(&talks, week).filter(|_| p.gamification),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiwa_core::Lang;

    /// A Monday, noon.
    fn monday() -> Moment {
        let day = Day::from_ymd(2026, 12, 21);
        assert_eq!(day.weekday(), 0);
        Moment::new(day.0 * DAY_SECS + 12 * 3600, 0)
    }

    fn talk(b: &Backend, id: &str, at: Moment, line: &str) {
        let scenario = b.scenarios.get(id).cloned().unwrap();
        let (provider, _) = b.provider(id);
        let mut s =
            kaiwa_core::Session::new(scenario, provider, kaiwa_core::Amount::Little, Lang::De);
        s.turn(line, kaiwa_core::Input::Spoken).unwrap();
        b.store
            .put_finished_session(&s.snapshot(), at, at.plus_secs(300), 0.8)
            .unwrap();
    }

    fn rec(secs: u32) -> kaiwa_core::progress::DayRecord {
        kaiwa_core::progress::DayRecord {
            speaking_secs: secs,
            ..Default::default()
        }
    }

    const WRONG: &str = "コーヒーを好きです。";
    const RIGHT: &str = "マラです。よろしくおねがいします。";

    fn setup(name: &str) -> (crate::TempBackend, Moment) {
        let b = crate::TempBackend::new(name, false).unwrap();
        let now = monday();
        let last = now.day().plus(-7);
        b.store.put_day(last, &rec(600)).unwrap();
        b.store.put_day(last.plus(2), &rec(125)).unwrap();
        // This week's minutes do not count.
        b.store.put_day(now.day(), &rec(900)).unwrap();
        // Two talks with Yamada-like scenario in the week, one other; a mistake the week before.
        let at = |d: i64| now.plus_secs(-d * DAY_SECS);
        talk(&b, "n5-02-jikoshoukai", at(6), RIGHT);
        talk(&b, "n5-02-jikoshoukai", at(5), RIGHT);
        talk(&b, "n5-01-aisatsu", at(4), RIGHT);
        talk(&b, "n5-02-jikoshoukai", at(10), WRONG);
        (b, now)
    }

    #[test]
    fn only_a_monday_shows_last_weeks_minutes() {
        let (b, now) = setup("lastweek-monday");
        let v = view(&b, now).unwrap();
        // 10 + 2 whole minutes of the days; this Monday's 15 are not in.
        assert_eq!(v["minutes"], 12, "{v}");
        assert!(view(&b, now.plus_secs(DAY_SECS)).unwrap().is_null());
        assert!(view(&b, now.plus_secs(-DAY_SECS)).unwrap().is_null());
    }

    #[test]
    fn a_kind_that_fell_is_named_and_a_figure_without_value_is_null() {
        let (b, now) = setup("lastweek-fell");
        let v = view(&b, now).unwrap();
        let word = kind_word("particle", Lang::De);
        assert_eq!(v["fell"]["text"], format!("{word} seltener falsch"), "{v}");
        assert!(v["newWords"].is_null(), "{v}");
    }

    #[test]
    fn new_words_are_the_items_first_seen_last_week() {
        let (b, now) = setup("lastweek-words");
        let last = now.day().plus(-7);
        let item = |text: &str, day: Day| {
            kaiwa_core::srs::Item::new(
                text,
                ItemKind::Word,
                kaiwa_core::srs::Source::Lookup,
                Moment::new(day.0 * DAY_SECS + 3600, 0),
            )
        };
        for (text, day) in [
            ("学校", last),
            ("先生", last.plus(6)),
            ("珈琲", last.plus(-1)),
            ("水", now.day()),
        ] {
            b.store.put_item(&item(text, day)).unwrap();
        }
        assert_eq!(view(&b, now).unwrap()["newWords"], 2);
    }

    #[test]
    fn the_line_is_the_favourites_and_gone_without_gamification() {
        let (b, now) = setup("lastweek-line");
        let v = view(&b, now).unwrap();
        let name = b.scenarios["n5-02-jikoshoukai"].name.clone().unwrap();
        assert_eq!(v["line"]["name"], json!(name), "{v}");
        assert!(!v["line"]["text"].as_str().unwrap().is_empty());
        b.store.update_profile(|p| p.gamification = false).unwrap();
        let off = view(&b, now).unwrap();
        assert!(off["line"].is_null(), "{off}");
        assert_eq!(off["minutes"], 12);
    }

    #[test]
    fn hiding_lasts_until_the_next_monday() {
        let (b, now) = setup("lastweek-hide");
        let day = view(&b, now).unwrap()["day"].to_string();
        b.set_setting("weekHidden", &day, now).unwrap();
        assert!(view(&b, now).unwrap().is_null());
        let next = now.plus_secs(7 * DAY_SECS);
        b.store.put_day(next.day().plus(-7), &rec(300)).unwrap();
        assert!(!view(&b, next).unwrap().is_null());
    }

    #[test]
    fn a_week_without_practice_has_no_card() {
        let b = crate::TempBackend::new("lastweek-empty", false).unwrap();
        assert!(view(&b, monday()).unwrap().is_null());
    }
}
