//! The start page's daily goal in words and its week of minutes per day.

use kaiwa_core::Lang;
use kaiwa_core::clock::Moment;
use kaiwa_core::progress::DailyGoal;
use serde_json::{Value, json};

use crate::{Backend, Profile};
use kaiwa_store::Today;

/// The minutes spoken today and the rest of the sentence: "2" and "von 5 Minuten gesprochen".
pub(crate) fn goal_words(lang: Lang, goal_minutes: u32, speaking_secs: u32) -> (u32, String) {
    let rest = lang.pick(
        format!("von {goal_minutes} Minuten gesprochen"),
        format!("of {goal_minutes} minutes spoken"),
    );
    (speaking_secs / 60, rest)
}

/// Today's daily goal as the start page and the end of a talk show it (/LF601/, /LF608/).
pub(crate) struct Goal {
    pub spoken: u32,
    /// "von 5 Minuten gesprochen".
    pub rest: String,
    pub value: u32,
    pub met: bool,
    pub streak: u32,
    pub fraction: f64,
}

pub(crate) fn goal(p: &Profile, t: &Today) -> Goal {
    let DailyGoal::Minutes(value) = p.daily_goal;
    let (spoken, rest) = goal_words(p.ui_lang, value, t.record.speaking_secs);
    Goal {
        spoken,
        rest,
        value,
        met: t.record.met(p.daily_goal),
        streak: t.streak.days,
        fraction: t.goal_fraction,
    }
}

/// The calendar week, Monday to Sunday, for the start page's bars: its labels, the minutes
/// spoken per day, whether the goal was met, and which index is today.
pub(crate) fn bars(
    st: &Backend,
    now: Moment,
    goal: DailyGoal,
    lang: Lang,
) -> anyhow::Result<Value> {
    let days = st.store.days()?;
    let today = now.day();
    let monday = today.plus(-i64::from(today.weekday()));
    let labels = lang.pick(
        ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
        ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
    );
    let week: Vec<_> = (0..7).map(|i| days.get(&monday.plus(i))).collect();
    Ok(json!({
        "labels": labels,
        "minutes": week.iter().map(|r| r.map_or(0, |r| r.speaking_secs / 60)).collect::<Vec<_>>(),
        "met": (0..7).map(|i| week[i].is_some_and(|r| r.met_on(monday.plus(i as i64), today, goal))).collect::<Vec<_>>(),
        "today": today.weekday(),
    }))
}

#[cfg(test)]
mod tests {
    use crate::views::today;
    use kaiwa_core::Lang;

    #[test]
    fn a_past_day_is_met_by_the_goal_it_had() {
        let b = crate::TempBackend::new("week-goal", true).unwrap();
        // Not a Monday, so Monday is a past day.
        let mut now = crate::now();
        if now.day().weekday() == 0 {
            now = now.plus_secs(86_400);
        }
        let monday = now.day().plus(-i64::from(now.day().weekday()));
        let rec = |secs, goal| kaiwa_core::progress::DayRecord {
            speaking_secs: secs,
            goal,
            ..Default::default()
        };
        // Monday: goal 5, spoke 6. Later the goal became 10.
        let five = Some(kaiwa_core::progress::DailyGoal::Minutes(5));
        b.store.put_day(monday, &rec(360, five)).unwrap();
        let ten = kaiwa_core::progress::DailyGoal::Minutes(10);
        let w = super::bars(&b, now, ten, Lang::De).unwrap();
        assert_eq!(w["met"][0], true, "{w}");
    }

    #[test]
    fn today_carries_the_week_and_the_review_estimate() {
        let b = crate::TempBackend::new("today-week", true).unwrap();
        let now = crate::now();
        let monday = now.day().plus(-i64::from(now.day().weekday()));
        let rec = |secs| kaiwa_core::progress::DayRecord {
            speaking_secs: secs,
            ..Default::default()
        };
        b.store.put_day(monday, &rec(600)).unwrap();
        b.store.put_day(now.day(), &rec(130)).unwrap();
        let v = today(&b, now).unwrap();
        let w = &v["week"];
        let at = now.day().weekday() as usize;
        assert_eq!(w["labels"].as_array().unwrap().len(), 7);
        assert_eq!(w["minutes"][0], if at == 0 { 2 } else { 10 }, "{w}");
        assert_eq!(w["minutes"][at], 2, "{w}");
        assert_eq!(w["today"], at, "{w}");
        assert_eq!(w["met"][at], false, "{w}");
        assert_eq!(v["goalSpoken"], 2);
        assert_eq!(v["goalRest"], "von 5 Minuten gesprochen");
        assert_eq!(v["goalText"], "2 von 5 Minuten gesprochen");
        let due = v["due"].as_u64().unwrap() as usize;
        assert_eq!(v["reviewMinutes"], kaiwa_core::srs::review_minutes(due));
    }
}
