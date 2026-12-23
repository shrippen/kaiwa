//! `data/places.json` against the scenarios and the curriculum (/LF613/).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kaiwa_core::stamps::Places;
use kaiwa_core::{CourseProgress, Curriculum, Scenario};

#[test]
fn every_place_has_a_stamp_and_a_talk_on_the_path() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let places = std::fs::read_to_string(data.join("places.json")).unwrap();
    let places = Places::from_json(&places).unwrap();
    let curriculum = Curriculum::from_dir(&data.join("curriculum")).unwrap();
    let scenarios: BTreeMap<String, Scenario> = std::fs::read_dir(data.join("scenarios"))
        .unwrap()
        .map(|f| {
            let json = std::fs::read_to_string(f.unwrap().path()).unwrap();
            let s = Scenario::from_json(&json).unwrap();
            (s.id.clone(), s)
        })
        .collect();

    let known: BTreeSet<&str> = places.places.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(known.len(), places.places.len(), "a place listed twice");
    let used: BTreeSet<&str> = scenarios
        .values()
        .filter_map(|s| s.place.as_deref())
        .collect();
    let unlisted: Vec<_> = used.difference(&known).collect();
    assert!(unlisted.is_empty(), "not in places.json: {unlisted:?}");

    for stamp in places.stamps(&curriculum, &scenarios, &CourseProgress::default()) {
        assert!(stamp.total > 0, "no talk on the path: {}", stamp.place.id);
    }
    let stamped = places.stamps(&curriculum, &scenarios, &CourseProgress::default());
    assert_eq!(stamped.len(), places.places.len());
}
