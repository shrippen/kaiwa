//! The checks of the end of a talk: the look back (/LF608/) and the stamps (/LF613/). Talks
//! run on the backend with the demo profile; `tst_summary.qml` and `tst_profile.qml` try what
//! the pages show of it.

use anyhow::{Context, Result, ensure};
use kaiwa_backend::flow::Talk;
use kaiwa_backend::{TempBackend, views};
use kaiwa_core::clock::Moment;
use kaiwa_core::{Input, Lang};
use serde_json::Value;

use crate::run::Outcome;

const NOW: Moment = Moment {
    unix: 1_791_100_000,
    offset_min: 120,
};
const STATION: &str = "n5-06-eki";
/// The station's other talk on the path.
const STATION_OTHER: &str = "n4-10-wasuremono";

/// The outcome of check `id`, or `None` when it is not one of these.
pub fn check(id: &str) -> Option<Outcome> {
    let found = match id {
        "mara_look_back" => look_back(),
        "mara_stamps" => stamps(),
        _ => return None,
    };
    Some(match found {
        Ok(()) => Outcome::Pass,
        Err(e) => Outcome::Fail(format!("{e:#}")),
    })
}

/// The demo profile with only `done` behind it on the path.
fn demo(name: &str, done: &[&str]) -> Result<TempBackend> {
    let b = TempBackend::new(&format!("sim-ending-{name}"), true)?;
    let mut learning = b.seed().learning()?;
    learning.course.scenarios_done = done.iter().map(|t| t.to_string()).collect();
    // One good talk at the station so far: the next one makes it done.
    learning.course.completions.clear();
    learning.course.completions.insert(STATION.into(), 1);
    b.seed().set_learning(&learning)?;
    Ok(b)
}

/// Plays the talk at the station to its end with the help's examples, typed out unasked;
/// its recorded view and the talk.
fn finished_talk(b: &TempBackend) -> Result<(Value, Talk)> {
    let mut talk = Talk::begin(b, STATION, NOW, kaiwa_backend::flow::Length::Full)?.talk;
    for g in talk.session().goals().to_vec() {
        let turned = talk.say(b, &g.help.example, Input::Spoken, NOW)?;
        let Some(recorded) = turned.and_then(|t| t.recorded) else {
            continue;
        };
        let view = b.recorded_view(&recorded, talk.session(), Lang::De).0;
        return Ok((view, talk));
    }
    anyhow::bail!("the talk does not end")
}

fn gamification_off(b: &TempBackend) -> Result<()> {
    let mut p = b.profile()?;
    p.gamification = false;
    b.seed().set_profile(&p)?;
    Ok(())
}

fn look_back() -> Result<()> {
    let b = demo("look-back", &[])?;
    let (view, talk) = finished_talk(&b)?;

    let said = view["unaided"].as_array().context("no sentences")?;
    ensure!((1..=3).contains(&said.len()), "not one to three: {view}");
    let own: Vec<&str> = talk
        .session()
        .turns()
        .iter()
        .map(|t| t.learner.as_str())
        .collect();
    ensure!(
        said.iter()
            .all(|s| s["text"].as_str().is_some_and(|t| own.contains(&t))),
        "a sentence the learner did not say: {view}"
    );
    ensure!(
        view["farewell"].as_str().is_some_and(|t| !t.is_empty()),
        "no goodbye: {view}"
    );
    ensure!(
        view["goal"]["value"].is_number() && view["goal"]["met"].is_boolean(),
        "no daily goal: {view}"
    );

    gamification_off(&b)?;
    let off = b.recorded_view(
        &kaiwa_backend::Recorded {
            success: 1.0,
            change: None,
            scenario_done: true,
            new_items: 0,
            xp: 0,
            day: Default::default(),
        },
        talk.session(),
        Lang::De,
    );
    ensure!(
        off.0["goal"].is_null() && off.0["stamp"].is_null() && off.0["unaided"] == view["unaided"],
        "without gamification: {}",
        off.0
    );
    Ok(())
}

fn station_stamp(b: &TempBackend) -> Result<Value> {
    let profile = views::profile(b)?;
    let all = profile["stamps"].as_array().context("no stamps")?;
    all.iter()
        .find(|s| s["place"] == "bahnhof")
        .cloned()
        .context("no stamp for the station")
}

fn stamps() -> Result<()> {
    let b = demo("stamps", &[STATION_OTHER])?;
    let before = station_stamp(&b)?;
    ensure!(
        before["earned"] == false && before["done"] == 1 && before["total"] == 2,
        "before the talk: {before}"
    );

    let (view, _) = finished_talk(&b)?;
    ensure!(view["stamp"]["place"] == "bahnhof", "no new stamp: {view}");
    ensure!(station_stamp(&b)?["earned"] == true, "not in the profile");

    gamification_off(&b)?;
    ensure!(
        views::profile(&b)?["stamps"].is_null(),
        "stamps without gamification"
    );
    Ok(())
}
