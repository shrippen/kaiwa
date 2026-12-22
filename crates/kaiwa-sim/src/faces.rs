//! /LF118/: every character of the scenarios has a face for each mood, the talk view names it,
//! and the character's mood follows the talk: thoughtful while the tutor answers, happy after
//! a turn without correction. How the page draws the face is tried by `tst_faces.qml` (see
//! [`crate::qml`]).

use std::path::Path;

use anyhow::Result;
use kaiwa_backend::face::{Mood, figure_view, file};
use kaiwa_backend::log::Log;
use kaiwa_core::{Input, Lang, Scenario};

/// `None` when it holds, else what is wrong.
pub fn check(root: &Path) -> Result<Option<String>> {
    for entry in std::fs::read_dir(root.join("data/scenarios"))? {
        let scenario = Scenario::from_json(&std::fs::read_to_string(entry?.path())?)?;
        let view = figure_view(&scenario, Lang::De);
        let Some(face) = view["face"].as_str().filter(|f| !f.is_empty()) else {
            return Ok(Some(format!("{}: no face in the view", scenario.id)));
        };
        for mood in Mood::ALL {
            let name = file(face, mood);
            if !root.join("app/assets").join(&name).is_file() {
                return Ok(Some(format!("{}: {name} is missing", scenario.id)));
            }
        }
    }
    Ok(mood_follows_talk())
}

/// The first line of a talk is neutral, thoughtful while a turn waits, neutral again when the
/// tutor failed to answer.
fn mood_follows_talk() -> Option<String> {
    let mut log = Log::opened("こんにちは");
    let mood = |log: &mut Log| -> String {
        let lines: Vec<serde_json::Value> = serde_json::from_str(&log.view()).unwrap_or_default();
        lines[0]["mood"].as_str().unwrap_or_default().to_string()
    };
    if mood(&mut log) != "neutral" {
        return Some("the opening line is not neutral".into());
    }
    let turn = log.add_learner("はい", Input::Typed);
    if mood(&mut log) != "thinking" {
        return Some("the character does not think while the tutor answers".into());
    }
    log.fail(turn);
    if mood(&mut log) != "neutral" {
        return Some("the character keeps thinking after a failed turn".into());
    }
    None
}
