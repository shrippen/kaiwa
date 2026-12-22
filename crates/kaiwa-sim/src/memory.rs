//! /LF123/, /LF711/: Mara talks twice with Tanaka. The first talk leaves keywords with the
//! character, only words Mara said herself; the second tells the tutor and its page names
//! the keyword; "Was verlässt das Gerät?" lists them for a cloud tutor; deleting a keyword
//! (or all) takes it out of the next talk. Through the backend, as the app does it.

use std::path::Path;

use anyhow::Result;
use kaiwa_backend::flow::{Length, Talk};
use kaiwa_backend::log::Log;
use kaiwa_backend::memory;
use kaiwa_backend::{Backend, views};
use kaiwa_core::{Input, Lang};

use crate::profile::{at, temp_dir};
use crate::steps::{opened, said};

const SCENARIO: &str = "n5-02-jikoshoukai";
const TANAKA: &str = "田中 · Tanaka";

/// What Mara says to Tanaka on `day`: each goal's example, as the persona's turns.
fn talk(b: &Backend, day: i64) -> Result<Vec<String>> {
    let now = crate::profile::at(day, 9 * 3600);
    let mut talk = opened(b, SCENARIO, now)?;
    let lines: Vec<String> = talk
        .session()
        .goals()
        .iter()
        .map(|g| g.help.example.clone())
        .collect();
    for (i, line) in lines.iter().enumerate() {
        talk.spend(60);
        said(
            &mut talk,
            b,
            line,
            Input::Spoken,
            now.plus_secs(60 * (i as i64 + 1)),
        )?;
    }
    Ok(lines)
}

/// What the characters remember as the settings tile lists it: (character, keyword, date),
/// each character's newest first.
fn listed(b: &Backend) -> Result<Vec<(String, String, String)>> {
    let view = memory::view(b, Lang::De)?;
    let mut out = Vec::new();
    for c in view["characters"].as_array().into_iter().flatten() {
        for k in c["keywords"].as_array().into_iter().flatten() {
            let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
            out.push((text(&c["character"]), text(&k["keyword"]), text(&k["date"])));
        }
    }
    Ok(out)
}

/// What the next talk with Tanaka is told, newest first.
fn told(b: &Backend, day: i64) -> Result<Vec<String>> {
    let opened = Talk::begin(b, SCENARIO, at(day, 0), Length::Short)?;
    let mem = opened.talk.session().memories();
    Ok(mem.iter().map(|m| m.keyword.clone()).collect())
}

pub fn remembers(_root: &Path) -> Result<Option<String>> {
    let dir = temp_dir("memory");
    let b = Backend::open_at(dir.join("mara.kaiwa"), false)?;
    if !told(&b, 0)?.is_empty() {
        return Ok(Some("a new profile's character remembers something".into()));
    }

    // Only Mara's own words, at most ten, with the day they come from.
    let said_lines = talk(&b, 1)?;
    let all = listed(&b)?;
    if all.is_empty() {
        return Ok(Some("the talk left no keyword".into()));
    }
    if all.len() > kaiwa_core::memory::PER_CHARACTER {
        return Ok(Some(format!("{} keywords for one character", all.len())));
    }
    let (_, month, day) = at(1, 0).day().ymd();
    for (character, keyword, date) in &all {
        if character != TANAKA || !said_lines.iter().any(|l| l.contains(keyword.as_str())) {
            return Ok(Some(format!("{keyword} is not a word of Mara's own line")));
        }
        if *date != format!("{day}.{month}.") {
            return Ok(Some(format!("{keyword} has the date {date}")));
        }
    }

    // The next talk: the tutor is told, the page names the newest keyword.
    let newest = all[0].1.clone();
    let next = Talk::begin(&b, SCENARIO, at(2, 0), Length::Short)?.talk;
    if !next
        .session()
        .reply_instructions()
        .contains(&format!("take up {newest}"))
    {
        return Ok(Some(format!("the tutor is not told to take up {newest}")));
    }
    let view = Log::started(next.session(), Lang::De).view();
    if !view.contains(&format!("\"keyword\":\"{newest}\"")) {
        return Ok(Some(format!("the opening names no {newest}: {view}")));
    }

    // What leaves the device: a cloud tutor receives them, a local one nothing.
    let leaves = |b: &Backend| -> Result<String> {
        let rows = views::privacy(b, Lang::De);
        let row = rows
            .as_array()
            .and_then(|r| r.iter().find(|r| r["part"] == "Gedächtnis der Figuren"))
            .ok_or_else(|| anyhow::anyhow!("no row for the characters' memory: {rows}"))?;
        Ok(row["sends"].as_str().unwrap_or_default().to_string())
    };
    if std::env::var_os("KAIWA_PROVIDER").is_none() {
        let mut p = b.profile()?;
        p.tutor.provider = "ollama".into();
        p.tutor.model = "qwen3:14b".into();
        b.seed().set_profile(&p)?;
        if leaves(&b)? != "nichts" {
            return Ok(Some("a local tutor is sent keywords".into()));
        }
        p.tutor.provider = "anthropic".into();
        b.seed().set_profile(&p)?;
        let sent = leaves(&b)?;
        if !all.iter().all(|(_, k, _)| sent.contains(k.as_str())) {
            return Ok(Some(format!("a cloud tutor's row hides keywords: {sent}")));
        }
        // No key for it here: the next talks run on the recorded tutor.
        p.tutor.provider = String::new();
        b.seed().set_profile(&p)?;
    }

    // A deleted keyword is in no later talk; deleting all leaves none.
    let now = at(3, 0);
    b.forget(TANAKA, Some(&newest), now)?;
    if told(&b, 3)?.contains(&newest) {
        return Ok(Some(format!("{newest} is told after deleting it")));
    }
    talk(&b, 4)?;
    b.forget_all(at(5, 0))?;
    if !listed(&b)?.is_empty() || !told(&b, 5)?.is_empty() {
        return Ok(Some("something is left after deleting all".into()));
    }
    Ok(None)
}
