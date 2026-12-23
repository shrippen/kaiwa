//! One stamp per place (/LF613/), like those of Japanese railway stations: earned when all the
//! course's talks there are done. Derived from the progress, never stored.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::curriculum::{CourseProgress, Curriculum};
use crate::scenario::{Scenario, Text};

/// A place talks play at (`data/places.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The `place` of the scenarios.
    pub id: String,
    pub name: Text,
    /// The Japanese word with furigana, e.g. "{駅|えき}".
    pub markup: String,
}

/// The places in the order they first appear on the path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    pub places: Vec<Place>,
}

/// The stamp of one place as the progress has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp<'a> {
    pub place: &'a Place,
    pub done: usize,
    pub total: usize,
}

impl Stamp<'_> {
    pub fn earned(&self) -> bool {
        self.total > 0 && self.done == self.total
    }
}

impl Places {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Every place's stamp. Only the talks of the units count: free talk is not on the path,
    /// and a skipped unit's talks are not done.
    pub fn stamps<'a>(
        &'a self,
        curriculum: &Curriculum,
        scenarios: &BTreeMap<String, Scenario>,
        progress: &CourseProgress,
    ) -> Vec<Stamp<'a>> {
        self.places
            .iter()
            .map(|place| {
                let talks: Vec<&String> = curriculum
                    .units
                    .iter()
                    .flat_map(|u| &u.scenarios)
                    .filter(|t| place_of(scenarios, t) == Some(&place.id))
                    .collect();
                let done = talks
                    .iter()
                    .filter(|t| progress.scenarios_done.contains(**t))
                    .count();
                Stamp {
                    place,
                    done,
                    total: talks.len(),
                }
            })
            .collect()
    }

    /// The stamp a finished talk has just earned. Call it only for the talk that made `talk`
    /// done: the same talk again earns nothing.
    pub fn earned_by<'a>(
        &'a self,
        talk: &str,
        curriculum: &Curriculum,
        scenarios: &BTreeMap<String, Scenario>,
        progress: &CourseProgress,
    ) -> Option<Stamp<'a>> {
        // Free talk can become done too, but it is on no unit.
        curriculum.unit_of(talk)?;
        let place = place_of(scenarios, talk)?;
        self.stamps(curriculum, scenarios, progress)
            .into_iter()
            .find(|s| s.place.id == *place && s.earned())
    }
}

/// Where the talk `id` plays.
fn place_of<'a>(scenarios: &'a BTreeMap<String, Scenario>, id: &str) -> Option<&'a String> {
    scenarios.get(id)?.place.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACES: &str = r#"{"places":[
        {"id":"cafe","name":{"de":"Café","en":"Café"},"markup":"{喫茶店|きっさてん}"},
        {"id":"bahnhof","name":{"de":"Bahnhof","en":"Station"},"markup":"{駅|えき}"}]}"#;

    fn scenario(id: &str, place: &str) -> (String, Scenario) {
        let json = format!(
            r#"{{"id":"{id}","unit":"u","place":"{place}","title":{{"de":"t","en":"t"}},
            "character":{{"de":"c","en":"c"}},"register":"polite","voice":"v","opening":"a",
            "goals":[]}}"#
        );
        (id.to_string(), Scenario::from_json(&json).unwrap())
    }

    /// Two talks at the café in two units, one at the station, and a free talk at the café.
    fn world() -> (Places, Curriculum, BTreeMap<String, Scenario>) {
        let course = r#"{"id":"n5","units":[
            {"id":"u1","title":{"de":"a","en":"a"},"can_do":{"de":"a","en":"a"},
             "scenarios":["cafe-1","station"]},
            {"id":"u2","title":{"de":"b","en":"b"},"can_do":{"de":"b","en":"b"},
             "scenarios":["cafe-2"]}]}"#;
        let scenarios = [
            scenario("cafe-1", "cafe"),
            scenario("cafe-2", "cafe"),
            scenario("station", "bahnhof"),
            scenario("frei", "cafe"),
        ];
        (
            Places::from_json(PLACES).unwrap(),
            Curriculum::from_json(course).unwrap(),
            scenarios.into(),
        )
    }

    fn done(talks: &[&str]) -> CourseProgress {
        CourseProgress {
            scenarios_done: talks.iter().map(|t| t.to_string()).collect(),
            ..Default::default()
        }
    }

    fn counts(progress: &CourseProgress) -> Vec<(String, usize, usize, bool)> {
        let (places, course, scenarios) = world();
        places
            .stamps(&course, &scenarios, progress)
            .iter()
            .map(|s| (s.place.id.clone(), s.done, s.total, s.earned()))
            .collect()
    }

    fn earned_by(talk: &str, progress: &CourseProgress) -> Option<String> {
        let (places, course, scenarios) = world();
        places
            .earned_by(talk, &course, &scenarios, progress)
            .map(|s| s.place.id.clone())
    }

    #[test]
    fn a_stamp_takes_all_talks_at_its_place() {
        let row = |id: &str, done, total, earned| (id.to_string(), done, total, earned);
        assert_eq!(
            counts(&done(&["cafe-1"])),
            [row("cafe", 1, 2, false), row("bahnhof", 0, 1, false)]
        );
        // The free talk counts for nothing.
        assert_eq!(
            counts(&done(&["cafe-1", "cafe-2", "frei"])),
            [row("cafe", 2, 2, true), row("bahnhof", 0, 1, false)]
        );
    }

    #[test]
    fn a_skipped_unit_is_not_done_for_a_stamp() {
        let mut p = done(&["cafe-1"]);
        p.skipped_units.insert("u2".into());
        assert!(!counts(&p)[0].3);
    }

    #[test]
    fn a_finished_talk_earns_the_stamp_of_its_place_only() {
        let all = done(&["cafe-1", "cafe-2", "frei"]);
        assert_eq!(earned_by("cafe-2", &all).as_deref(), Some("cafe"));
        assert_eq!(earned_by("station", &all), None, "not all done there");
        assert_eq!(earned_by("cafe-1", &done(&["cafe-1"])), None);
        // A free talk at a finished place brings no stamp.
        assert_eq!(earned_by("frei", &all), None);
    }
}
