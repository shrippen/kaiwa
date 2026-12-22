//! The checks of the start page's offers: the review of last week on Mondays (/LF612/) and the
//! surprise talk (/LF609/). They run on the backend with the demo profile;
//! `tst_start.qml` tries what the page shows of them.

use anyhow::Result;

use crate::run::Outcome;
use kaiwa_backend::flow::Talk;
use kaiwa_backend::short::ShortTalk;
use kaiwa_backend::{TempBackend, views};
use kaiwa_core::clock::{Day, Moment};
use kaiwa_core::difficulty::Knob;
use kaiwa_core::progress::DayRecord;
use serde_json::{Value, json};

const DAY_SECS: i64 = 86_400;
const NOON_SECS: i64 = 12 * 3600;
/// What the demo's first day of this check is: a Monday, and a day with a Monday before it.
const MONDAY: (i32, u32, u32) = (2026, 12, 21);
const SURPRISE_DAY: Moment = Moment {
    unix: 1_791_100_000,
    offset_min: 120,
};

/// What a check found wrong.
struct Finding(String);

impl From<anyhow::Error> for Finding {
    fn from(e: anyhow::Error) -> Self {
        Self(format!("{e:#}"))
    }
}

impl From<kaiwa_store::StoreError> for Finding {
    fn from(e: kaiwa_store::StoreError) -> Self {
        Self(e.to_string())
    }
}

fn ensure(holds: bool, what: impl FnOnce() -> String) -> Result<(), Finding> {
    if holds { Ok(()) } else { Err(Finding(what())) }
}

/// The outcome of check `id`, or `None` when it is not one of the offers'.
pub fn check(id: &str) -> Option<Outcome> {
    let found = match id {
        "mara_week_review" => week_review(),
        "mara_surprise" => surprise(),
        _ => return None,
    };
    Some(match found {
        Ok(()) => Outcome::Pass,
        Err(Finding(why)) => Outcome::Fail(why),
    })
}

fn demo(name: &str) -> Result<TempBackend> {
    TempBackend::new(&format!("sim-ui-{name}"), true)
}

fn spoke(secs: u32) -> DayRecord {
    DayRecord {
        speaking_secs: secs,
        ..Default::default()
    }
}

fn card(b: &TempBackend, at: Moment) -> Result<Value> {
    Ok(views::today(b, at)?["cards"]["weekReview"].clone())
}

fn monday() -> Moment {
    let (y, m, d) = MONDAY;
    Moment::new(Day::from_ymd(y, m, d).0 * DAY_SECS + NOON_SECS, 0)
}

/// Last week's minutes by the day record, as the card counts them (whole minutes per day).
fn minutes_of(b: &TempBackend, from: Day) -> Result<u32> {
    let days = b.seed().days()?;
    Ok((0..7)
        .map(|i| days.get(&from.plus(i)).map_or(0, |r| r.speaking_secs / 60))
        .sum())
}

/// /LF612/: on a Monday the start page has last week's minutes and a line of the character
/// spoken with most, only that Monday, hidden until the next one, and without the line when
/// gamification is off.
fn week_review() -> Result<(), Finding> {
    let b = demo("week-review")?;
    let now = monday();
    let last = now.day().plus(-7);
    b.seed().put_day(last, &spoke(600))?;
    b.seed().put_day(last.plus(3), &spoke(185))?;
    b.seed().put_day(now.day(), &spoke(900))?;
    let then = now.plus_secs(-3 * DAY_SECS);
    let mut talk = ShortTalk::start(&b, then)?;
    for g in talk.session().goals().to_vec() {
        talk.say(&b, &g.help.example, false, then)?;
    }

    // The demo world has days of its own: the card adds up those of last week.
    let expected = minutes_of(&b, last)?;
    let shown = card(&b, now)?;
    ensure(expected >= 13 && shown["minutes"] == expected, || {
        format!("last week's minutes are not {expected}: {shown}")
    })?;
    ensure(
        shown["line"]["text"]
            .as_str()
            .is_some_and(|t| !t.is_empty()),
        || format!("no line of the character: {shown}"),
    )?;
    only_on_mondays(&b, now)?;
    without_gamification(&b, now, expected)?;
    hidden_until_monday(&b, now, last)
}

fn only_on_mondays(b: &TempBackend, now: Moment) -> Result<(), Finding> {
    for day in [1, 2, 6] {
        let other = card(b, now.plus_secs(day * DAY_SECS))?;
        ensure(other.is_null(), || {
            format!("a card {day} days after the Monday")
        })?;
    }
    Ok(())
}

fn without_gamification(b: &TempBackend, now: Moment, minutes: u32) -> Result<(), Finding> {
    let mut p = b.profile()?;
    p.gamification = false;
    b.seed().set_profile(&p)?;
    let off = card(b, now)?;
    ensure(off["line"].is_null() && off["minutes"] == minutes, || {
        format!("without gamification: {off}")
    })
}

fn hidden_until_monday(b: &TempBackend, now: Moment, last: Day) -> Result<(), Finding> {
    let day = card(b, now)?["day"].to_string();
    b.set_setting("weekHidden", &day, now)
        .map_err(|e| Finding(format!("{e:?}")))?;
    ensure(card(b, now)?.is_null(), || {
        "the card stays after \"Ausblenden\"".into()
    })?;
    b.seed().put_day(last.plus(7), &spoke(300))?;
    let again = card(b, now.plus_secs(7 * DAY_SECS))?;
    ensure(!again.is_null(), || {
        "the card does not return next Monday".into()
    })
}

fn offer(b: &TempBackend, at: Moment) -> Result<Value> {
    Ok(views::today(b, at)?["cards"]["surprise"].clone())
}

/// /LF609/: once a day, while the goal is open, a short talk is on offer from the scenarios
/// already done; answering starts it and uses the offer up.
fn surprise() -> Result<(), Finding> {
    let b = demo("surprise")?;
    let now = SURPRISE_DAY;
    let mut learning = b.seed().learning()?;
    let done = std::mem::take(&mut learning.course.scenarios_done);
    b.seed().set_learning(&learning)?;
    ensure(offer(&b, now)?.is_null(), || {
        "an offer without a unit done".into()
    })?;

    learning.course.scenarios_done = done;
    b.seed().set_learning(&learning)?;
    let offered = offer(&b, now)?;
    ensure(!offered.is_null(), || "no offer with units done".into())?;
    // Nothing but the talk's kind and length: no scenario, no character.
    ensure(offered == json!({"talk": "surprise", "minutes": 2}), || {
        format!("the offer says more than it may: {offered}")
    })?;
    ensure(offered == offer(&b, now.plus_secs(3600))?, || {
        "the offer changes within a day".into()
    })?;
    goal_met_no_offer(&b, now)?;
    answered(&b, now, &offered, &learning.course.scenarios_done)
}

fn goal_met_no_offer(b: &TempBackend, now: Moment) -> Result<(), Finding> {
    b.seed().put_day(now.day(), &spoke(3600))?;
    ensure(offer(b, now)?.is_null(), || {
        "an offer with the goal met".into()
    })?;
    b.seed().put_day(now.day(), &spoke(0))?;
    Ok(())
}

fn answered(
    b: &TempBackend,
    now: Moment,
    offered: &Value,
    done: &std::collections::BTreeSet<String>,
) -> Result<(), Finding> {
    let token = offered["talk"].as_str().unwrap_or_default();
    let started = Talk::start(b, token, now);
    let opened = started
        .opened
        .ok_or_else(|| Finding("the offer starts no talk".into()))?;
    let talk = opened?.talk;
    let scenario = &talk.session().scenario.id;
    ensure(done.contains(scenario), || {
        format!("{scenario} is not a scenario done")
    })?;
    ensure(talk.session().difficulty.get(Knob::Goals) == 0, || {
        "the talk is not a short one".into()
    })?;
    ensure(offer(b, now)?.is_null(), || {
        "the offer stays after it was used".into()
    })?;
    let tomorrow = offer(b, now.plus_secs(DAY_SECS))?;
    ensure(!tomorrow.is_null(), || "no offer the next day".into())
}
