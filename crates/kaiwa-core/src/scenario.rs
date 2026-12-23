//! Scenarios (/LF115/, /LF117/): a role, a register, an opening line, goals the learner has
//! to reach, and help in three steps per goal (/LF114/). Stored as JSON in `data/scenarios/`.

use crate::Lang;
use serde::{Deserialize, Serialize};

/// Text in the UI languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub de: String,
    pub en: String,
}

impl Text {
    pub fn get(&self, lang: Lang) -> &str {
        lang.pick(&self.de, &self.en)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Register {
    Casual,
    Polite,
    Keigo,
}

/// Help for one goal, from a nudge to a full sentence to say after the character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Help {
    /// Step 1: a keyword (Japanese, with reading).
    pub keyword: String,
    /// Step 2: the start of a sentence.
    pub start: String,
    /// Step 3: a full example sentence.
    pub example: String,
}

impl Help {
    /// Whether `text` is the full example, read out.
    pub(crate) fn is_example(&self, text: &str) -> bool {
        crate::norm(&self.example) == crate::norm(text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub text: Text,
    pub help: Help,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    /// The curriculum unit it belongs to, by its id (`n5-04`), or `frei` for free talk.
    pub unit: String,
    /// Where it plays, by the name of its image (`konbini`, `bahnhof`; /LF119/).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The character's name as the conversation shows it, e.g. "田中 · Tanaka".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The character's face (/LF118/): its id in the app's cast (`app/src/pixel/cast.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    /// Who the character is, in a word: "Lehrerin", "Friend".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Text>,
    pub title: Text,
    /// The character: who they are and how they speak (goes into the tutor's instructions).
    pub character: Text,
    pub register: Register,
    /// The character's interim voice (a Japanese Kokoro voice, H-02); the app picks one if unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// The character's first line (furigana markup as in KanteRubyText).
    pub opening: String,
    /// The first line in the UI languages, for the listening aid without a tutor call (/LF111/).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening_translation: Option<Text>,
    pub goals: Vec<Goal>,
}

/// The word the character says when a goal is reached (/LF124/), by register.
const CHEER_CASUAL: &str = "いいね！";
const CHEER_POLITE: &str = "いいですね！";

impl Scenario {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The character's one word for a goal reached (/LF124/), in the scenario's register.
    pub fn cheer(&self) -> &'static str {
        match self.register {
            Register::Casual => CHEER_CASUAL,
            Register::Polite | Register::Keigo => CHEER_POLITE,
        }
    }

    pub fn goal(&self, id: &str) -> Option<&Goal> {
        self.goals.iter().find(|g| g.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// /LF124/: the cheer follows the register, in every bundled scenario.
    #[test]
    fn the_cheer_follows_the_register() {
        let mut s = Scenario::from_json(include_str!(
            "../../../data/scenarios/n5-02-jikoshoukai.json"
        ))
        .unwrap();
        assert_eq!(s.register, Register::Polite);
        assert_eq!(s.cheer(), "いいですね！");
        s.register = Register::Casual;
        assert_eq!(s.cheer(), "いいね！");
    }

    #[test]
    fn bundled_scenarios_load() {
        let s = Scenario::from_json(include_str!(
            "../../../data/scenarios/n5-02-jikoshoukai.json"
        ))
        .unwrap();
        assert_eq!(s.unit, "n5-02");
        assert_eq!(s.register, Register::Polite);
        assert!(s.goals.len() >= 3);
        for g in &s.goals {
            assert!(
                !g.help.example.is_empty(),
                "goal {} has a full example",
                g.id
            );
        }
    }

    /// Grammar lint, register (INHALT-ENTWURF 3.2, /LF221/): in a polite or keigo scenario every
    /// sentence of the help ends in a です/ます form, in a casual one none does. Set phrases
    /// (どうぞ) and short questions ending in は？ count for both.
    #[test]
    fn the_examples_keep_the_register_of_their_scenario() {
        const POLITE: [&str; 15] = [
            "です",
            "ます",
            "ません",
            "ました",
            "ましょう",
            "でした",
            "ください",
            "ございます",
            "ございました",
            "申します",
            "おります",
            "いたします",
            "伺います",
            "ませんか",
            "でしょう",
        ];
        const ANY: [&str; 4] = ["どうぞ", "はい", "いいえ", "すみません"];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut wrong = Vec::new();
        for entry in std::fs::read_dir(root.join("data/scenarios")).unwrap() {
            let path = entry.unwrap().path();
            let s = Scenario::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
            for g in &s.goals {
                for sentence in g.help.example.split_inclusive(['。', '！', '？']) {
                    let core = sentence.trim_end_matches(['。', '！', '？', ' ']);
                    if core.is_empty() || ANY.contains(&core) || sentence.ends_with("は？") {
                        continue;
                    }
                    let bare = core.trim_end_matches(['か', 'ね', 'よ', 'が']);
                    let polite = POLITE
                        .iter()
                        .any(|p| bare.ends_with(p) || core.ends_with(p));
                    let ok = match s.register {
                        Register::Polite | Register::Keigo => polite,
                        Register::Casual => !polite,
                    };
                    if !ok {
                        wrong.push(format!("{} ({:?}): {sentence}", s.id, s.register));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "register does not match: {wrong:#?}");
    }

    #[test]
    fn every_scenario_and_its_fixtures_load() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for entry in std::fs::read_dir(root.join("data/scenarios")).unwrap() {
            let path = entry.unwrap().path();
            let s = Scenario::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(
                path.file_stem().unwrap(),
                s.id.as_str(),
                "file name is the id"
            );
            let fixtures = root.join(format!("qa/fixtures/{}.json", s.id));
            if fixtures.exists() {
                let m = std::fs::read_to_string(fixtures).unwrap();
                let parsed: Vec<kaiwa_ai::mock::Fixture> = serde_json::from_str(&m).unwrap();
                for f in parsed {
                    for g in &f.analysis.goals_met {
                        assert!(
                            s.goal(g).is_some(),
                            "{}: fixture names unknown goal {g}",
                            s.id
                        );
                    }
                }
            }
        }
    }
}
