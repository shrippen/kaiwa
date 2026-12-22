//! What the start page takes from the content in `data/scenarios`: the free-talk topics and,
//! as "Satz des Tages" and at the place of the next talk (/LF607/), a line picked by the day,
//! so the page shows the same one all day.

use kaiwa_core::Lang;
use kaiwa_core::clock::Moment;
use kaiwa_core::curriculum::CourseProgress;
use kaiwa_core::scenario::Scenario;
use serde_json::{Value, json};

use crate::Backend;

/// The voice of a character whose scenario names none.
pub const DEFAULT_VOICE: &str = "jf_tebukuro";

/// How many of the latest finished talks the sentence may come from.
const RECENT_TALKS: usize = 7;

/// The talk the sentence comes from: the next unit's, or a finished one.
const FROM_NEXT: &str = "next";
const FROM_TALK: &str = "talk";

/// A line with its meaning for the card: furigana markup, the meaning in the UI language and
/// the voice that says it.
fn line(s: &Scenario, lang: Lang) -> Value {
    json!({
        "markup": s.opening,
        "meaning": s.opening_translation.as_ref().map(|t| t.get(lang)).unwrap_or_default(),
        "voice": s.voice.as_deref().unwrap_or(DEFAULT_VOICE),
    })
}

/// The sentence: the opening line of one of the latest finished talks (other than the next
/// scenario, whose line "waiting" shows), by the day; without a talk, the next scenario's.
fn sentence(st: &Backend, next: &Scenario, now: Moment, lang: Lang) -> anyhow::Result<Value> {
    let mut pool: Vec<&Scenario> = Vec::new();
    for row in st.store.sessions(RECENT_TALKS)? {
        let Some(s) = st.scenarios.get(&row.scenario) else {
            continue;
        };
        let known = pool.iter().any(|p| p.id == s.id);
        if row.finished && s.id != next.id && s.unit != "frei" && !known {
            pool.push(s);
        }
    }
    let pick = usize::try_from(now.day().0.rem_euclid(pool.len().max(1) as i64)).unwrap_or(0);
    let (from, s) = pool
        .get(pick)
        .map_or((FROM_NEXT, next), |s| (FROM_TALK, *s));
    let mut v = line(s, lang);
    v["from"] = json!(from);
    v["title"] = json!(s.title.get(lang));
    v["unit"] = json!(st.curriculum.unit_of(&s.id).map(|u| u.title.get(lang)));
    Ok(v)
}

/// Free talk (/LF116/): the topic scenarios outside the path, `[{id, topic}]`.
pub fn free_talk(st: &Backend, lang: Lang) -> Vec<Value> {
    st.scenarios
        .values()
        .filter(|s| s.unit == "frei")
        .map(|s| {
            let topic = s.title.get(lang);
            let topic = topic.rsplit(": ").next().unwrap_or(topic);
            json!({ "id": s.id, "topic": topic })
        })
        .collect()
}

/// The cards of the start page, `{ "sentence", "waiting", "weekReview", "surprise" }`. The
/// first two are null without a next scenario; the last two when they are not on offer today
/// (/LF612/, /LF609/; no surprise without a tutor).
pub fn cards(
    st: &Backend,
    course: &CourseProgress,
    now: Moment,
    lang: Lang,
    needs_tutor: bool,
) -> anyhow::Result<Value> {
    let surprise = match needs_tutor {
        true => Value::Null,
        false => crate::surprise::view(st, now)?,
    };
    let mut cards = json!({
        "sentence": null,
        "waiting": null,
        "weekReview": crate::lastweek::view(st, now)?,
        "surprise": surprise,
    });
    let next = st.curriculum.next_scenario(course);
    let Some(next) = next.and_then(|id| st.scenarios.get(&id)) else {
        return Ok(cards);
    };
    // Name, role, face and place of who waits, with their line.
    let mut waiting = crate::face::figure_view(next, lang);
    for (key, value) in line(next, lang).as_object().into_iter().flatten() {
        waiting[key] = value.clone();
    }
    cards["sentence"] = sentence(st, next, now, lang)?;
    cards["waiting"] = waiting;
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(b: &Backend) -> CourseProgress {
        b.store.learning().unwrap().course
    }

    fn finish(b: &Backend, id: &str, started: Moment) {
        let scenario = b.scenarios.get(id).cloned().unwrap();
        let (provider, _) = b.provider(id);
        let s = kaiwa_core::Session::new(scenario, provider, kaiwa_core::Amount::Little, Lang::De);
        b.store
            .put_finished_session(&s.snapshot(), started, started.plus_secs(300), 0.8)
            .unwrap();
    }

    #[test]
    fn a_new_learner_gets_the_next_units_line() {
        let b = crate::TempBackend::new("daily-new", false).unwrap();
        let v = crate::views::today(&b, crate::now()).unwrap();
        let (s, w) = (&v["cards"]["sentence"], &v["cards"]["waiting"]);
        assert_eq!(s["from"], FROM_NEXT, "{s}");
        assert_eq!(s["markup"], w["markup"]);
        assert!(!s["meaning"].as_str().unwrap().is_empty(), "{s}");
        assert!(w["name"].as_str().unwrap().contains('·'), "{w}");
    }

    /// The start page draws who waits in its place (/LF607/).
    #[test]
    fn the_waiting_character_has_face_place_and_role() {
        let b = crate::TempBackend::new("daily-figure", false).unwrap();
        let w = cards(&b, &course(&b), crate::now(), Lang::En, false).unwrap()["waiting"].clone();
        let next = &b.scenarios["n5-01-aisatsu"];
        assert_eq!(w["face"].as_str(), next.face.as_deref(), "{w}");
        assert_eq!(w["place"].as_str(), next.place.as_deref(), "{w}");
        let role = next.role.as_ref().unwrap().get(Lang::En);
        assert_eq!(w["role"], role, "{w}");
    }

    #[test]
    fn the_sentence_comes_from_a_finished_talk_and_stays_all_day() {
        let b = crate::TempBackend::new("daily-talk", false).unwrap();
        let now = crate::now();
        finish(&b, "n5-02-jikoshoukai", now.plus_secs(-3600));
        let a = cards(&b, &course(&b), now, Lang::De, false).unwrap();
        let later = cards(&b, &course(&b), now.plus_secs(60), Lang::De, false).unwrap();
        assert_eq!(a, later);
        assert_eq!(a["sentence"]["from"], FROM_TALK, "{a}");
        let opening = &b.scenarios["n5-02-jikoshoukai"].opening;
        assert_eq!(a["sentence"]["markup"], json!(opening));
        let next_opening = &b.scenarios["n5-01-aisatsu"].opening;
        assert_eq!(a["waiting"]["markup"], json!(next_opening));
    }

    #[test]
    fn the_day_picks_among_the_latest_talks() {
        let b = crate::TempBackend::new("daily-pick", false).unwrap();
        let now = crate::now();
        finish(&b, "n5-02-jikoshoukai", now.plus_secs(-7200));
        finish(&b, "n5-03-jugyou", now.plus_secs(-3600));
        let seen: std::collections::BTreeSet<String> = (0..2)
            .map(|d| {
                let c = cards(&b, &course(&b), now.plus_secs(d * 86_400), Lang::De, false);
                c.unwrap()["sentence"]["markup"].to_string()
            })
            .collect();
        assert_eq!(seen.len(), 2, "two days, two sentences");
    }
}
