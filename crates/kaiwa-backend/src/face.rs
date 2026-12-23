//! The characters' faces (/LF118/): who a character is and which mood it shows. The faces
//! are drawn by the app (`app/src/pixel`); a scenario names its character in `face`. The mood
//! follows the talk: a line of the character shows the mood it was said in, and the line the
//! learner is answered on looks thoughtful while the tutor answers (see [`crate::log::Log`]).

use kaiwa_core::{Lang, scenario::Scenario};
use serde_json::{Value, json};

/// How a character looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Neutral,
    /// The learner's last turn reached a goal, or was understood with nothing to correct.
    Happy,
    /// The tutor is answering.
    Thinking,
}

impl Mood {
    /// The word in the view.
    pub fn as_str(self) -> &'static str {
        match self {
            Mood::Neutral => "neutral",
            Mood::Happy => "happy",
            Mood::Thinking => "thinking",
        }
    }
}

/// What the tutor made of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// Understood, and the analysis is whole.
    Whole,
    /// Not understood, or the analysis has gaps: no correction does not mean no mistake.
    Unsure,
}

impl Reading {
    pub fn of(understood: bool, incomplete: bool) -> Self {
        if understood && !incomplete {
            return Reading::Whole;
        }
        Reading::Unsure
    }
}

/// The mood of the character's answer to a turn that reached `goals` goals and showed
/// `corrections` corrections.
pub fn mood_after(goals: usize, reading: Reading, corrections: usize) -> Mood {
    let clean = reading == Reading::Whole && corrections == 0;
    if goals > 0 || clean {
        return Mood::Happy;
    }
    Mood::Neutral
}

/// Who the page shows as the talk's character: `{ name, role, face, place }`; `role`, `face`
/// and `place` (the picture's name, /LF119/) are empty where the scenario has none.
pub fn figure_view(s: &Scenario, lang: Lang) -> Value {
    json!({
        "name": s.name.clone().unwrap_or_else(|| lang.pick("Figur", "Character").into()),
        "role": s.role.as_ref().map_or("", |r| r.get(lang)),
        "face": s.face.clone().unwrap_or_default(),
        "place": s.place.clone().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiwa_core::scenario::Scenario;
    use std::path::{Path, PathBuf};

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn scenarios() -> Vec<Scenario> {
        let dir = root().join("data/scenarios");
        let mut all = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            all.push(serde_json::from_str(&text).unwrap());
        }
        all
    }

    /// /LF118/: every scenario has a character with face and role. That the app draws each
    /// face is tried by the tests of `app/src/pixelview.rs`.
    #[test]
    fn every_scenario_has_a_face_and_a_role() {
        let all = scenarios();
        assert!(!all.is_empty());
        for s in all {
            assert!(s.face.is_some(), "{}: no face", s.id);
            assert!(s.role.is_some(), "{}: no role", s.id);
        }
    }

    /// A face belongs to one character: scenarios sharing it show the same name.
    #[test]
    fn a_face_belongs_to_one_name() {
        let mut names: std::collections::BTreeMap<String, String> = Default::default();
        for s in scenarios() {
            let (face, name) = (s.face.unwrap(), s.name.unwrap());
            let known = names.entry(face.clone()).or_insert_with(|| name.clone());
            assert_eq!(*known, name, "{face}");
        }
    }

    /// /LF117/: a figure is somebody, not a job ("店員 · Kasse"), and two faces do not share
    /// a name, which also keys what a figure remembers (/LF123/).
    #[test]
    fn every_figure_has_its_own_name() {
        const ROLES: [&str; 5] = ["店員", "駅員", "通行人", "受付", "宿の人"];
        // Shared before this rule.
        const SHARED: [&str; 4] = [
            "鈴木 · Suzuki",
            "佐藤 · Satō",
            "山田 · Yamada",
            "小林 · Kobayashi",
        ];

        let mut faces: std::collections::BTreeMap<String, String> = Default::default();
        for s in scenarios() {
            let name = s.name.unwrap_or_else(|| panic!("{}: no name", s.id));
            let role = ROLES.iter().any(|r| name.starts_with(r));
            assert!(!role, "{}: {name} is a role", s.id);

            let face = s.face.unwrap();
            let owner = faces.entry(name.clone()).or_insert_with(|| face.clone());
            assert!(
                *owner == face || SHARED.contains(&name.as_str()),
                "{name}: {owner} and {face}"
            );
        }
    }

    #[test]
    fn the_mood_follows_the_last_turn() {
        assert_eq!(mood_after(0, Reading::Whole, 0), Mood::Happy);
        assert_eq!(mood_after(1, Reading::Whole, 2), Mood::Happy);
        assert_eq!(mood_after(0, Reading::Whole, 1), Mood::Neutral);
        assert_eq!(mood_after(0, Reading::Unsure, 0), Mood::Neutral);
        assert_eq!(mood_after(1, Reading::Unsure, 0), Mood::Happy);
    }

    #[test]
    fn the_figure_view_names_face_and_role() {
        let all = scenarios();
        let s = all.iter().find(|s| s.id == "n5-02-jikoshoukai").unwrap();
        let v = figure_view(s, Lang::En);
        assert_eq!(v["face"], "tanaka-yui");
        assert_eq!(v["role"], "Host");
        assert_eq!(Some(v["place"].as_str().unwrap()), s.place.as_deref());
        assert_eq!(v["name"], "田中 · Tanaka");
    }
}
