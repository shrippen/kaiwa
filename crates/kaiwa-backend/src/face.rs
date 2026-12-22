//! The characters' faces (/LF118/): which drawing a character has and which mood it shows.
//! The drawings are `app/assets/faces/<face>-<mood>.svg` (made by `tools/gen-faces.py`); a
//! scenario names its face in `face`. The mood follows the talk: a line of the character
//! shows the mood it was said in, and the line the learner is answered on looks thoughtful
//! while the tutor answers (see [`crate::log::Log`]).

use kaiwa_core::{Lang, scenario::Scenario};
use serde_json::{Value, json};

/// How a character looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Neutral,
    /// The learner's last turn reached a goal or had nothing to correct.
    Happy,
    /// The tutor is answering.
    Thinking,
}

impl Mood {
    /// The word in the view, and the end of the drawing's file name.
    pub fn as_str(self) -> &'static str {
        match self {
            Mood::Neutral => "neutral",
            Mood::Happy => "happy",
            Mood::Thinking => "thinking",
        }
    }

    /// The moods a drawing exists in.
    pub const ALL: [Mood; 3] = [Mood::Neutral, Mood::Happy, Mood::Thinking];
}

/// The mood of the character's answer to a turn that reached a goal (`goal_reached`) and
/// showed `corrections` corrections.
pub fn mood_after(goal_reached: bool, corrections: usize) -> Mood {
    if goal_reached || corrections == 0 {
        return Mood::Happy;
    }
    Mood::Neutral
}

/// The drawing's file below `app/assets/`.
pub fn file(face: &str, mood: Mood) -> String {
    format!("faces/{face}-{}.svg", mood.as_str())
}

/// Who the page shows as the talk's character: `{ name, role, face }`; `role` and `face` are
/// empty where the scenario has none, and the page then shows the name alone.
pub fn figure_view(s: &Scenario, lang: Lang) -> Value {
    json!({
        "name": s.name.clone().unwrap_or_else(|| lang.pick("Figur", "Character").into()),
        "role": s.role.as_ref().map_or("", |r| r.get(lang)),
        "face": s.face.clone().unwrap_or_default(),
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

    /// /LF118/: every character has its drawing in each mood, and the qrc lists it.
    #[test]
    fn every_character_has_a_face_in_each_mood() {
        let qrc = std::fs::read_to_string(root().join("app/assets/faces.qrc")).unwrap();
        let all = scenarios();
        assert!(!all.is_empty());
        for s in all {
            let face = s
                .face
                .as_deref()
                .unwrap_or_else(|| panic!("{}: no face", s.id));
            assert!(s.role.is_some(), "{}: no role", s.id);
            for mood in Mood::ALL {
                let name = file(face, mood);
                assert!(
                    root().join("app/assets").join(&name).is_file(),
                    "{}: {name}",
                    s.id
                );
                assert!(
                    qrc.contains(&format!("<file>{name}</file>")),
                    "{name} not in the qrc"
                );
            }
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

    #[test]
    fn the_mood_follows_the_last_turn() {
        assert_eq!(mood_after(false, 0), Mood::Happy);
        assert_eq!(mood_after(true, 2), Mood::Happy);
        assert_eq!(mood_after(false, 1), Mood::Neutral);
    }

    #[test]
    fn the_figure_view_names_face_and_role() {
        let all = scenarios();
        let s = all.iter().find(|s| s.id == "n5-02-jikoshoukai").unwrap();
        let v = figure_view(s, Lang::En);
        assert_eq!(v["face"], "tanaka-yui");
        assert_eq!(v["role"], "Host");
        assert_eq!(v["name"], "田中 · Tanaka");
    }
}
