//! The rules of two offers on the start page: the Monday review of last week (/LF612/) and
//! the surprise talk (/LF609/). The backend gathers the figures; what counts is decided here.

use std::collections::BTreeMap;

use crate::clock::Day;
use crate::scenario::Register;
use crate::session::{TurnRecord, mistake_kinds};

/// Monday is weekday 0 (`Day::weekday`).
const MONDAY: u32 = 0;
const WEEK_DAYS: i64 = 7;

/// The mistakes of one talk per kind. A turn with an incomplete analysis counts none; `None`
/// when no line can be judged (all misrecognised or incomplete), so the talk counts nowhere.
pub fn talk_mistakes(turns: &[TurnRecord]) -> Option<BTreeMap<String, u32>> {
    let mut made = BTreeMap::new();
    let mut judged = false;
    for t in turns.iter().filter(|t| !t.incomplete) {
        judged |= !t.misrecognized;
        for kind in mistake_kinds(t) {
            *made.entry(kind).or_default() += 1;
        }
    }
    judged.then_some(made)
}

/// The mistakes of a week's finished talks: how many talks, and the mistakes per kind.
#[derive(Debug, Default)]
pub struct Mistakes {
    pub talks: u32,
    pub kinds: BTreeMap<String, u32>,
}

impl Mistakes {
    /// Mistakes of `kind` per talk; 0 without a talk.
    fn rate(&self, kind: &str) -> f64 {
        if self.talks == 0 {
            return 0.0;
        }
        f64::from(self.kinds.get(kind).copied().unwrap_or(0)) / f64::from(self.talks)
    }
}

/// The kind of mistake that fell most per talk from the week before to the week of the
/// review: the biggest drop, ties by name. `None` when none fell or a week had no talk, so a
/// week with less practice is not praised for fewer mistakes (4 in 5 talks, then 2 in 1).
pub fn fell_most(before: &Mistakes, week: &Mistakes) -> Option<String> {
    if before.talks == 0 || week.talks == 0 {
        return None;
    }
    before
        .kinds
        .keys()
        .map(|kind| (before.rate(kind) - week.rate(kind), kind))
        .filter(|(drop, _)| *drop > 0.0)
        .max_by(|(a, ka), (b, kb)| a.total_cmp(b).then(kb.cmp(ka)))
        .map(|(_, kind)| kind.clone())
}

/// The character that came up most among `names`, one per talk; ties go to the first name
/// in alphabetical order. `None` without a talk.
pub fn favourite(names: &[String]) -> Option<&str> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for n in names {
        *count.entry(n).or_default() += 1;
    }
    // `max_by_key` keeps the last maximum; reversed, the alphabetically first wins.
    count
        .into_iter()
        .rev()
        .max_by_key(|(_, n)| *n)
        .map(|(name, _)| name)
}

/// The character's line of praise, in the register they speak.
pub fn praise(register: Register) -> &'static str {
    match register {
        Register::Casual => "がんばったね！",
        Register::Polite | Register::Keigo => "よくがんばりましたね。",
    }
}

/// The character's goodbye at the end of a talk (/LF608/), as furigana markup.
pub fn farewell(register: Register) -> &'static str {
    match register {
        Register::Casual => "またね！",
        Register::Polite => "では、また。",
        Register::Keigo => "またお{待|ま}ちしております。",
    }
}

/// The week the Monday review covers, as (first day, day after the last), when `today` is a
/// Monday: the Monday of last week up to this Monday.
pub fn last_week(today: Day) -> Option<(Day, Day)> {
    (today.weekday() == MONDAY).then(|| (today.plus(-WEEK_DAYS), today))
}

/// Whether the review shows on `today`: on a Monday, unless it was hidden that Monday.
pub fn review_open(today: Day, hidden: Option<Day>) -> bool {
    today.weekday() == MONDAY && hidden != Some(today)
}

/// The scenario the day's surprise talks on: one of the `done` ones (sorted), by the day.
/// `None` without one.
pub fn surprise_pick(done: &[String], today: Day) -> Option<&str> {
    let n = i64::try_from(done.len()).ok().filter(|n| *n > 0)?;
    let at = usize::try_from(today.0.rem_euclid(n)).ok()?;
    done.get(at).map(String::as_str)
}

/// Whether the surprise is on offer: not used today and the daily goal still open.
pub fn surprise_open(today: Day, used: Option<Day>, goal_met: bool) -> bool {
    used != Some(today) && !goal_met
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(v: &[(&str, u32)]) -> BTreeMap<String, u32> {
        v.iter().map(|(k, n)| (k.to_string(), *n)).collect()
    }

    #[test]
    fn the_biggest_drop_wins_and_a_rise_never() {
        let m = |kinds| Mistakes { talks: 1, kinds };
        let before = m(kinds(&[("particle", 5), ("counter", 3), ("polite", 1)]));
        let week = m(kinds(&[("particle", 4), ("counter", 0), ("polite", 4)]));
        assert_eq!(fell_most(&before, &week).as_deref(), Some("counter"));
        let worse = m(kinds(&[("particle", 6)]));
        assert_eq!(fell_most(&m(kinds(&[("particle", 5)])), &worse), None);
        assert_eq!(
            fell_most(&m(kinds(&[])), &m(kinds(&[("particle", 1)]))),
            None
        );
    }

    #[test]
    fn fewer_mistakes_in_fewer_talks_is_no_drop() {
        // 4 in 5 talks before, 2 in 1 talk now: more per talk.
        let before = Mistakes {
            talks: 5,
            kinds: kinds(&[("particle", 4)]),
        };
        let week = Mistakes {
            talks: 1,
            kinds: kinds(&[("particle", 2)]),
        };
        assert_eq!(fell_most(&before, &week), None);
    }

    #[test]
    fn the_favourite_is_the_most_frequent_then_the_first_by_name() {
        let n = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(favourite(&n(&["b", "a", "b"])), Some("b"));
        assert_eq!(favourite(&n(&["b", "a"])), Some("a"));
        assert_eq!(favourite(&n(&[])), None);
    }

    #[test]
    fn the_goodbye_follows_the_register() {
        assert_eq!(farewell(Register::Casual), "またね！");
        assert_eq!(farewell(Register::Polite), "では、また。");
        assert_eq!(
            crate::plain(farewell(Register::Keigo)),
            "またお待ちしております。"
        );
    }

    #[test]
    fn the_review_is_a_mondays_until_hidden() {
        let monday = Day(4);
        assert_eq!(monday.weekday(), MONDAY);
        assert!(review_open(monday, None));
        assert!(review_open(monday, Some(monday.plus(-7))));
        assert!(!review_open(monday, Some(monday)));
        assert!(!review_open(monday.plus(1), None));
        assert_eq!(last_week(monday), Some((monday.plus(-7), monday)));
        assert_eq!(last_week(monday.plus(3)), None);
    }

    #[test]
    fn the_surprise_picks_by_the_day_and_needs_an_open_goal() {
        let done = vec!["a".to_string(), "b".to_string()];
        let day = Day(10);
        assert_ne!(surprise_pick(&done, day), surprise_pick(&done, day.plus(1)));
        assert_eq!(surprise_pick(&done, day), surprise_pick(&done, day.plus(2)));
        assert_eq!(surprise_pick(&[], day), None);
        assert!(surprise_open(day, None, false));
        assert!(!surprise_open(day, Some(day), false));
        assert!(surprise_open(day, Some(day.plus(-1)), false));
        assert!(!surprise_open(day, None, true));
    }
}
