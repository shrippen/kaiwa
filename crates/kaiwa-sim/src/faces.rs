//! /LF118/: every scenario has a character with face and role, one face stands for one name,
//! and the character is thoughtful while the tutor answers. When a reply is happy is tried by
//! the tests of `kaiwa_backend::log`; that the app hands each face its mood and mouth by the
//! QML tests (see [`crate::qml`]), that it draws each face by the tests of `app/src/pixelview.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use kaiwa_backend::face::figure_view;
use kaiwa_backend::log::Log;
use kaiwa_core::{Input, Lang, Scenario};

use crate::run::Outcome;

pub fn check(id: &str, root: &Path) -> Option<Outcome> {
    if id != "mara_faces" {
        return None;
    }
    Some(match faces(root) {
        Ok(None) => Outcome::Pass,
        Ok(Some(why)) => Outcome::Fail(why),
        Err(e) => Outcome::Fail(format!("{e:#}")),
    })
}

/// `None` when it holds, else what is wrong.
fn faces(root: &Path) -> Result<Option<String>> {
    let mut names = BTreeMap::new();
    for entry in std::fs::read_dir(root.join("data/scenarios"))? {
        let scenario = Scenario::from_json(&std::fs::read_to_string(entry?.path())?)?;
        let view = figure_view(&scenario, Lang::De);
        let text = |key: &str| view[key].as_str().unwrap_or_default().to_string();
        let (face, name) = (text("face"), text("name"));
        if face.is_empty() || text("role").is_empty() {
            return Ok(Some(format!(
                "{}: no face or role in the view",
                scenario.id
            )));
        }
        if *names.entry(face.clone()).or_insert_with(|| name.clone()) != name {
            return Ok(Some(format!("{face} stands for more than one name")));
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
