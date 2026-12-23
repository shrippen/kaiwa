//! The learning path view (/LF600/): the content of the path page as JSON.

use kaiwa_core::Lang;
use kaiwa_core::curriculum::{NodeState, ScenarioNode, UnitNode};
use serde_json::{Value, json};

use crate::Backend;
use crate::views::scenario_title;

/// The learning path (/LF600/): one group per unit with its scenarios, state and due reviews,
/// in one section per level („N5 · A1“, Q-03).
/// `[{ "level", "header", "progress", "units": [{ "id", "number", "title", "canDo", "state",
/// "scenarios", "due", "badge", "place", "face", "note", "open", "review", "showCanDo",
/// "showScenarios" }] }]`. `header` is „N5 · A1 · 2 von 16 Einheiten“ and `progress` the done
/// share 0..1 for its bar; `badge` is „2 fällig“ or empty; `place` and `face` are the picture
/// and the character of the scenario to do next (/LF119/). `open` is what a double click does:
/// `{"scenario": id}`, `{"review": unit}` or null; scenarios carry their `label` and button
/// `emphasis`; `review` is a button of its own with its label. `note` is what unlocks a locked
/// unit, or that reviews are recommended first; `canDo` is a sentence of its own that wraps
/// (/LL303/: narrow windows).
pub fn path(st: &Backend) -> anyhow::Result<Value> {
    let p = st.store.profile()?;
    let lang = p.ui_lang;
    let learning = st.store.learning()?;
    let items = st.store.items()?;
    let today = crate::now().day();
    let units = st.curriculum.path(&learning.course, lang);
    let mut levels: Vec<Value> = Vec::new();
    for unit in &units {
        let level = unit.level.clone().unwrap_or_default();
        if levels.last().is_none_or(|l| l["level"] != level.as_str()) {
            close_level(levels.last_mut(), lang);
            levels.push(json!({ "level": level, "units": [] }));
        }
        let due = items
            .iter()
            .filter(|i| i.unit.as_deref() == Some(unit.id.as_str()) && i.is_due(today))
            .count();
        let node = unit_group(st, &units, unit, due, lang);
        if let Some(list) = levels.last_mut().and_then(|l| l["units"].as_array_mut()) {
            list.push(node);
        }
    }
    close_level(levels.last_mut(), lang);
    Ok(Value::Array(levels))
}

/// Writes the header and progress of the level just ended.
fn close_level(level: Option<&mut Value>, lang: Lang) {
    let Some(level) = level else {
        return;
    };
    let units = level["units"].as_array().map_or(&[][..], Vec::as_slice);
    let total = units.len();
    let done = units.iter().filter(|u| u["state"] == "done").count();
    let (of, word) = lang.pick(("von", "Einheiten"), ("of", "units"));
    let progress = format!("{done} {of} {total} {word}");
    level["header"] = match level["level"].as_str() {
        Some("") | None => json!(progress),
        Some(name) => json!(format!("{name} · {progress}")),
    };
    level["progress"] = json!(done as f64 / total.max(1) as f64);
}

fn state_word(state: NodeState) -> &'static str {
    match state {
        NodeState::Done => "done",
        NodeState::Current => "current",
        NodeState::Open => "open",
        NodeState::Locked => "locked",
    }
}

/// One unit of the path: what it shows and what a double click on it does.
fn unit_group(st: &Backend, units: &[UnitNode], unit: &UnitNode, due: usize, lang: Lang) -> Value {
    let de = lang == Lang::De;
    let locked = unit.state == NodeState::Locked;
    let done = unit.state == NodeState::Done;
    let due = if locked { 0 } else { due };
    let scenarios = scenario_buttons(st, unit, lang);
    let review = (due > 0).then(|| {
        let label = lang.pick(
            format!("Wiederholung · ◆ {due} fällig"),
            format!("Review · ◆ {due} due"),
        );
        json!({ "unit": unit.id, "label": label })
    });
    // Reviews that go badly are recommended, they lock nothing (T-06).
    let note = match unit.state {
        NodeState::Locked => lock_text(units, unit, lang),
        _ if due > 0 && unit.shaky && de => "Empfohlen, bevor es weitergeht".to_string(),
        _ if due > 0 && unit.shaky => "Recommended before you go on".to_string(),
        _ => String::new(),
    };
    let open = click(unit, done && due > 0);
    let next = next_scenario(unit).and_then(|s| st.scenarios.get(&s.id));
    json!({
        "id": unit.id,
        "number": unit.id.to_uppercase(),
        "title": unit.title,
        "canDo": unit.can_do,
        "showCanDo": !locked,
        "state": state_word(unit.state),
        "scenarios": scenarios,
        "showScenarios": !locked,
        "review": review,
        "due": due,
        "badge": due_badge(due, lang),
        "place": next.and_then(|s| s.place.clone()),
        "face": next.and_then(|s| s.face.clone()),
        "open": open,
        "note": note,
    })
}

/// The scenarios of a unit as buttons: the one to do next is primary, done ones are quiet.
fn scenario_buttons(st: &Backend, unit: &UnitNode, lang: Lang) -> Vec<Value> {
    let de = lang == Lang::De;
    unit.scenarios
        .iter()
        .map(|sc| {
            let title = scenario_title(st, &sc.id, lang);
            let (label, emphasis) = match sc.state {
                NodeState::Done if de => (format!("{title} (erledigt)"), "quiet"),
                NodeState::Done => (format!("{title} (done)"), "quiet"),
                NodeState::Current => (title, "primary"),
                _ => (title, "normal"),
            };
            json!({ "id": sc.id, "label": label, "emphasis": emphasis })
        })
        .collect()
}

/// What a double click on the unit does: a done unit with words due reviews them, otherwise the
/// first scenario still to do (all done: the first, to play it again); a locked one nothing.
fn click(unit: &UnitNode, review: bool) -> Value {
    if unit.state == NodeState::Locked {
        return Value::Null;
    }
    if review {
        return json!({ "review": unit.id });
    }
    next_scenario(unit).map_or(Value::Null, |s| json!({ "scenario": s.id }))
}

/// „2 fällig“ for the unit's card; empty where nothing is due.
fn due_badge(due: usize, lang: Lang) -> String {
    if due == 0 {
        return String::new();
    }
    lang.pick(format!("{due} fällig"), format!("{due} due"))
}

/// The scenario still to do (all done: the first, to play it again).
fn next_scenario(unit: &UnitNode) -> Option<&ScenarioNode> {
    unit.scenarios
        .iter()
        .find(|s| s.state != NodeState::Done)
        .or(unit.scenarios.first())
}

/// What unlocks a locked unit, by the names the path shows: „nach An der Konbini (N5-04)“;
/// several joined with „und“.
fn lock_text(units: &[UnitNode], unit: &UnitNode, lang: Lang) -> String {
    let names: Vec<String> = unit
        .missing
        .iter()
        .filter_map(|m| units.iter().find(|u| u.id == *m))
        .map(|u| format!("{} ({})", u.title, u.id.to_uppercase()))
        .collect();
    let (after, and) = lang.pick(("nach", " und "), ("after", " and "));
    format!("{after} {}", names.join(and))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::today;

    #[test]
    fn reviews_that_go_badly_are_recommended_and_lock_nothing() {
        let b = crate::TempBackend::new("shaky", false).unwrap();
        let first = b.curriculum.units[0].clone();
        let second = b.curriculum.units[1].clone();
        assert!(second.requires.contains(&first.id));
        let mut l = b.store.learning().unwrap();
        l.course.scenarios_done.extend(first.scenarios.clone());
        for _ in 0..3 {
            l.course.reviewed(&first.id, false);
        }
        b.store.set_learning(&l).unwrap();
        let mut item = kaiwa_core::srs::Item::new(
            "はじめまして",
            kaiwa_core::srs::ItemKind::Phrase,
            kaiwa_core::srs::Source::NewWord,
            crate::now(),
        );
        item.unit = Some(first.id.clone());
        item.due = crate::now().day();
        b.store.put_item(&item).unwrap();
        let groups = path_units(&b);
        let review = groups
            .iter()
            .find(|u| u["id"] == first.id.as_str())
            .unwrap();
        assert_eq!(review["due"], 1);
        assert_eq!(review["note"], "Empfohlen, bevor es weitergeht");
        assert_eq!(review["review"]["label"], "Wiederholung · ◆ 1 fällig");
        // T-06: the next unit is open all the same.
        let next = groups
            .iter()
            .find(|u| u["id"] == second.id.as_str())
            .unwrap();
        assert_eq!(next["state"], "current");
        assert!(
            today(&b, crate::now())
                .unwrap()
                .to_string()
                .contains(&second.scenarios[0])
        );
    }

    /// The units of the path in order, flattened over the levels.
    fn path_units(b: &Backend) -> Vec<Value> {
        let levels = path(b).unwrap();
        levels
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["units"].as_array().unwrap().clone())
            .collect()
    }

    #[test]
    fn a_path_unit_says_what_it_teaches_and_what_locks_it() {
        let b = crate::TempBackend::new("path-text", false).unwrap();
        let units = path_units(&b);
        let open = units.iter().find(|u| u["state"] == "current").unwrap();
        let locked = units.iter().find(|u| u["state"] == "locked").unwrap();

        // The unit's number once, the can-do sentence apart, so it can wrap.
        assert_eq!(open["number"].as_str().unwrap().len(), "N5-01".len());
        assert!(open["canDo"].as_str().unwrap().starts_with("Ich kann"));
        assert_eq!(open["note"], "");
        assert_eq!(open["showCanDo"], true);
        assert_eq!(open["scenarios"][0]["emphasis"], "primary");
        assert_eq!(
            open["open"],
            json!({ "scenario": open["scenarios"][0]["id"] })
        );
        assert!(locked["note"].as_str().unwrap().starts_with("nach "));
        assert!(locked["open"].is_null());
        assert_eq!(locked["showScenarios"], false);
        assert_eq!(locked["showCanDo"], false);
    }

    // /LF119/: the house of the current unit shows who waits in the next talk.
    #[test]
    fn a_unit_names_the_face_of_its_next_talk() {
        let b = crate::TempBackend::new("path-face", false).unwrap();
        let units = path_units(&b);
        let current = units.iter().find(|u| u["state"] == "current").unwrap();
        let id = current["open"]["scenario"].as_str().unwrap();
        assert_eq!(current["face"], b.scenarios[id].face.clone().unwrap());
    }

    #[test]
    fn a_path_has_one_group_per_unit_with_its_scenarios() {
        let b = crate::TempBackend::new("path-groups", false).unwrap();
        let units = path_units(&b);
        assert_eq!(units.len(), b.curriculum.units.len());
        for (group, unit) in units.iter().zip(&b.curriculum.units) {
            assert_eq!(group["id"], unit.id.as_str());
            let ids: Vec<&str> = group["scenarios"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["id"].as_str().unwrap())
                .collect();
            assert_eq!(ids, unit.scenarios);
        }
        assert!(
            units
                .iter()
                .any(|u| u["scenarios"].as_array().unwrap().len() > 1)
        );

        // Levels in path order, each unit in the level it belongs to.
        let levels = path(&b).unwrap();
        let first = &levels[0];
        assert_eq!(first["level"], "N5 · A1");
        assert!(levels.as_array().unwrap().len() >= 2);
    }

    #[test]
    fn a_locked_unit_names_its_missing_units_as_the_path_shows_them() {
        let b = crate::TempBackend::new("path-lock", false).unwrap();
        let units = path_units(&b);
        let two = b
            .curriculum
            .units
            .iter()
            .find(|u| u.requires.len() > 1)
            .expect("a unit with two prerequisites");
        let group = units.iter().find(|u| u["id"] == two.id.as_str()).unwrap();
        let names: Vec<String> = two
            .requires
            .iter()
            .map(|r| {
                let g = units.iter().find(|u| u["id"] == r.as_str()).unwrap();
                format!(
                    "{} ({})",
                    g["title"].as_str().unwrap(),
                    g["number"].as_str().unwrap()
                )
            })
            .collect();
        assert_eq!(group["state"], "locked");
        assert_eq!(group["note"], format!("nach {}", names.join(" und ")));

        // A prerequisite that is done is not named.
        let mut l = b.store.learning().unwrap();
        let done = &two.requires[0];
        l.course
            .scenarios_done
            .extend(b.curriculum.unit(done).unwrap().scenarios.clone());
        b.store.set_learning(&l).unwrap();
        let group = path_units(&b)
            .into_iter()
            .find(|u| u["id"] == two.id.as_str())
            .unwrap();
        assert!(
            !group["note"]
                .as_str()
                .unwrap()
                .contains(&done.to_uppercase())
        );
    }

    #[test]
    fn a_unit_counts_its_due_reviews() {
        let b = crate::TempBackend::new("path-due", false).unwrap();
        let first = b.curriculum.units[0].clone();
        let mut l = b.store.learning().unwrap();
        l.course.scenarios_done.extend(first.scenarios.clone());
        b.store.set_learning(&l).unwrap();
        for text in ["はじめまして", "おはよう"] {
            let mut item = kaiwa_core::srs::Item::new(
                text,
                kaiwa_core::srs::ItemKind::Phrase,
                kaiwa_core::srs::Source::NewWord,
                crate::now(),
            );
            item.unit = Some(first.id.clone());
            item.due = crate::now().day();
            b.store.put_item(&item).unwrap();
        }
        let units = path_units(&b);
        assert_eq!(units[0]["state"], "done");
        assert_eq!(units[0]["due"], 2);
        assert_eq!(units[0]["note"], "");
        assert_eq!(units[1]["due"], 0);
        assert!(units[1]["review"].is_null());

        // A done unit: the click reviews, every scenario stays a quiet replay button.
        assert_eq!(units[0]["open"], json!({ "review": first.id }));
        assert_eq!(units[0]["showScenarios"], true);
        assert_eq!(units[0]["showCanDo"], true);
        assert!(
            units[0]["scenarios"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["emphasis"] == "quiet")
        );
        assert_eq!(units[0]["review"]["label"], "Wiederholung · ◆ 2 fällig");
    }

    #[test]
    fn a_level_counts_its_done_units_for_the_header_and_bar() {
        let b = crate::TempBackend::new("path-header", false).unwrap();
        let first = b.curriculum.units[0].clone();
        let mut l = b.store.learning().unwrap();
        l.course.scenarios_done.extend(first.scenarios.clone());
        b.store.set_learning(&l).unwrap();
        let levels = path(&b).unwrap();
        let level = &levels[0];
        let total = level["units"].as_array().unwrap().len();
        assert_eq!(
            level["header"],
            format!("N5 · A1 · 1 von {total} Einheiten")
        );
        let share = level["progress"].as_f64().unwrap();
        assert!((share - 1.0 / total as f64).abs() < 1e-9);
    }

    #[test]
    fn a_unit_has_a_due_badge_and_the_place_of_its_next_talk() {
        let b = crate::TempBackend::new("path-place", false).unwrap();
        let units = path_units(&b);
        let current = units.iter().find(|u| u["state"] == "current").unwrap();
        assert_eq!(current["badge"], "");
        let id = current["open"]["scenario"].as_str().unwrap();
        assert_eq!(current["place"], b.scenarios[id].place.clone().unwrap());
        let first = b.curriculum.units[0].clone();
        let mut l = b.store.learning().unwrap();
        l.course.scenarios_done.extend(first.scenarios.clone());
        b.store.set_learning(&l).unwrap();
        for text in ["はじめまして", "おはよう"] {
            let mut item = kaiwa_core::srs::Item::new(
                text,
                kaiwa_core::srs::ItemKind::Phrase,
                kaiwa_core::srs::Source::NewWord,
                crate::now(),
            );
            item.unit = Some(first.id.clone());
            item.due = crate::now().day();
            b.store.put_item(&item).unwrap();
        }
        assert_eq!(path_units(&b)[0]["badge"], "2 fällig");
    }

    /// /LF119/: every scenario names a place whose image is in the app's assets.
    #[test]
    fn every_scenario_has_an_existing_place_image() {
        let b = crate::TempBackend::new("path-images", false).unwrap();
        let assets =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/assets/places");
        assert!(!b.scenarios.is_empty());
        for (id, sc) in &b.scenarios {
            let place = sc
                .place
                .as_deref()
                .unwrap_or_else(|| panic!("{id}: no place"));
            let file = assets.join(format!("{place}.svg"));
            assert!(file.exists(), "{id}: no image {}", file.display());
        }
    }
}
