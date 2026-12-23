//! The stamps of the places (/LF613/) as the profile and the summary show them.

use kaiwa_core::Lang;
use kaiwa_core::stamps::Place;
use serde_json::{Value, json};

use crate::{Backend, Profile};

/// Every place with its stamp, for the profile; null with gamification off (/LF605/).
pub(crate) fn album(st: &Backend, profile: &Profile) -> anyhow::Result<Value> {
    if !profile.gamification {
        return Ok(Value::Null);
    }

    let course = st.store.learning()?.course;
    let stamps = st.places.stamps(&st.curriculum, &st.scenarios, &course);
    Ok(stamps
        .iter()
        .map(|s| {
            let mut v = shown(s.place, profile.ui_lang);
            v["done"] = json!(s.done);
            v["total"] = json!(s.total);
            v["earned"] = json!(s.earned());
            v
        })
        .collect())
}

/// The stamp the talk on `scenario` has earned by becoming done; null when it brought none.
pub(crate) fn earned(st: &Backend, scenario: &str, lang: Lang) -> anyhow::Result<Value> {
    let course = st.store.learning()?.course;
    let stamp = st
        .places
        .earned_by(scenario, &st.curriculum, &st.scenarios, &course);
    Ok(stamp.map_or(Value::Null, |s| shown(s.place, lang)))
}

fn shown(place: &Place, lang: Lang) -> Value {
    json!({ "place": place.id, "name": place.name.get(lang), "markup": place.markup })
}

#[cfg(test)]
mod tests {
    use kaiwa_core::Lang;
    use kaiwa_core::progress::DayRecord;
    use serde_json::json;

    use crate::{Backend, Recorded, TempBackend};

    const STATION: &str = "n5-06-eki";

    /// The station's two talks, one of them at N4.
    const STATION_TALKS: [&str; 2] = [STATION, "n4-10-wasuremono"];

    fn done(b: &Backend, talks: &[&str]) {
        let mut l = b.store.learning().unwrap();
        l.course.scenarios_done = talks.iter().map(|t| t.to_string()).collect();
        b.store.set_learning(&l).unwrap();
    }

    /// The summary of a talk at the station that has just become done.
    fn summary(b: &Backend, lang: Lang) -> serde_json::Value {
        let scenario = b.scenarios[STATION].clone();
        let session = b.new_talk(scenario).unwrap().0;
        let recorded = Recorded {
            success: 1.0,
            change: None,
            scenario_done: true,
            new_items: 0,
            xp: 0,
            day: DayRecord::default(),
        };
        b.recorded_view(&recorded, &session, lang).0
    }

    fn profile(b: &Backend, lang: Lang) -> serde_json::Value {
        b.store.update_profile(|p| p.ui_lang = lang).unwrap();
        crate::views::profile(b).unwrap()
    }

    fn station(view: &serde_json::Value) -> serde_json::Value {
        let all = view["stamps"].as_array().expect("stamps");
        all.iter()
            .find(|s| s["place"] == "bahnhof")
            .unwrap()
            .clone()
    }

    #[test]
    fn the_profile_lists_every_place_with_its_stamp() {
        let b = TempBackend::new("stamps-profile", false).unwrap();
        done(&b, &STATION_TALKS[..1]);

        let de = profile(&b, Lang::De);
        assert_eq!(de["stamps"].as_array().unwrap().len(), 14);
        assert_eq!(de["stamps"][0]["place"], "zuhause");
        assert_eq!(
            station(&de),
            json!({ "place": "bahnhof", "name": "Bahnhof", "markup": "{駅|えき}",
                    "done": 1, "total": 2, "earned": false })
        );

        done(&b, &STATION_TALKS);
        let en = station(&profile(&b, Lang::En));
        assert_eq!(en["name"], "Station");
        assert_eq!(en["done"], 2);
        assert_eq!(en["earned"], true);
    }

    #[test]
    fn the_summary_names_the_new_stamp() {
        let b = TempBackend::new("stamps-summary", false).unwrap();
        done(&b, &STATION_TALKS);
        let stamp = |name| json!({ "place": "bahnhof", "name": name, "markup": "{駅|えき}" });

        assert_eq!(summary(&b, Lang::De)["stamp"], stamp("Bahnhof"));
        assert_eq!(summary(&b, Lang::En)["stamp"], stamp("Station"));
    }

    #[test]
    fn no_stamps_with_gamification_off() {
        let b = TempBackend::new("stamps-off", false).unwrap();
        done(&b, &STATION_TALKS);
        b.store.update_profile(|p| p.gamification = false).unwrap();

        for lang in [Lang::De, Lang::En] {
            assert!(profile(&b, lang)["stamps"].is_null());
            assert!(summary(&b, lang)["stamp"].is_null());
        }
    }
}
