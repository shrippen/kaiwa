//! The review round's check (/LF230/, D-7) and the words page's (/LF611/, F-7).

use std::path::Path;

use anyhow::Result;
use kaiwa_backend::{TempBackend, views, wordlist};
use kaiwa_core::srs::{Item, ItemKind, Source};
use serde_json::{Value, json};

/// Two words of a unit with two talks: one knows which of them it comes from.
const KNOWS: &str = "店長";
const FORGOT: &str = "割引";

/// The checks of review rounds and the words tab, by id.
pub fn check(id: &str, root: &Path) -> Result<Option<String>> {
    if id == "mara_words" {
        return words(root);
    }
    if id == "mara_review_figure" {
        return figures();
    }
    review_round()
}

/// /LF230/, D-7: the backend counts a review round. The total stays while the learner answers,
/// each saved answer moves "done" by one, "right" counts the ones known without help, the round is finished
/// when nothing is left, and leaving its result starts the next round at zero.
/// `tst_review.qml` tries what the page shows of it.
pub fn review_round() -> Result<Option<String>> {
    // The demo's items fall due by the real clock.
    let now = kaiwa_backend::now();
    let b = TempBackend::new("sim-ui-review-round", true)?;
    let items = views::review(&b, now, 10)?;
    let items = items.as_array().cloned().unwrap_or_default();
    if items.len() < 2 {
        return Ok(Some("the demo has fewer than two due items".into()));
    }
    let round = || b.review_round(now, "");
    let total = round()?["total"].clone();
    let mut found = Vec::new();
    let mut known = 0;
    for (n, item) in items.iter().enumerate() {
        let text = item["text"].as_str().unwrap_or_default();
        // The first answer is wrong, the others are the item itself.
        let said = if n == 0 { "" } else { text };
        let v: Value = b.answer_review(text, said, false, now);
        known += usize::from(v["right"] == true);
        let r = round()?;
        if r["done"] != n + 1 || r["right"] != known || r["total"] != total {
            found.push(format!(
                "after answer {}: {r}, wanted right {known}, total {total}",
                n + 1
            ));
        }
    }
    let r = round()?;
    found.extend((r["finished"] != true).then(|| format!("round not finished at the end: {r}")));
    b.close_round(now);
    let r = round()?;
    let goes_on = r["done"] != 0 || r["finished"] != false;
    found.extend(goes_on.then(|| format!("the round goes on after its result was left: {r}")));
    Ok((!found.is_empty()).then(|| found.join("; ")))
}

/// /LF230/: what comes back from a talk names who it was with, so the page can show them in
/// their place: the item's own talk, without one the only talk of its unit, else nobody.
/// `tst_review.qml` tries what the page shows.
fn figures() -> Result<Option<String>> {
    let now = kaiwa_backend::now();
    let b = TempBackend::new("sim-ui-review-figure", true)?;
    // One of a unit with two talks that knows its talk, and one that does not.
    let units = &b.curriculum().units;
    let two = units.iter().find(|u| u.scenarios.len() > 1);
    let Some(two) = two else {
        return Ok(Some("no unit has two talks".into()));
    };
    for (text, talk) in [(KNOWS, Some(two.scenarios[1].clone())), (FORGOT, None)] {
        let mut item = Item::new(text, ItemKind::Word, Source::NewWord, now);
        item.unit = Some(two.id.clone());
        item.talk = talk;
        item.due = now.day();
        b.seed().put_item(&item)?;
    }

    let due = views::review(&b, now, 50)?;
    let due = due.as_array().cloned().unwrap_or_default();
    let talks: Vec<&Value> = due.iter().filter(|r| !r["cue"].is_null()).collect();
    if talks.is_empty() {
        return Ok(Some("the demo has no mini conversation due".into()));
    }
    let mut found: Vec<String> = [KNOWS, FORGOT]
        .iter()
        .filter(|t| !due.iter().any(|r| r["text"] == **t))
        .map(|t| format!("{t} is not due"))
        .collect();
    for row in due.iter() {
        let unit = row["unit"].as_str().unwrap_or_default();
        let scenarios = units.iter().find(|u| u.id == unit).map(|u| &u.scenarios);
        let talk = match scenarios.map(Vec::as_slice) {
            Some([only]) => Some(only),
            _ if row["text"] == KNOWS => Some(&two.scenarios[1]),
            _ => None,
        };
        let want = talk.and_then(|s| b.scenario(s)).and_then(|s| s.face);
        if row["figure"]["face"].as_str() != want.as_deref() {
            found.push(format!(
                "{} of {unit} shows {}, wanted {want:?}",
                row["text"], row["figure"]
            ));
        }
    }
    Ok((!found.is_empty()).then(|| found.join("; ")))
}

fn rows(v: &Value) -> Vec<Value> {
    v["rows"].as_array().cloned().unwrap_or_default()
}

fn texts(v: &Value) -> Vec<String> {
    let mut t: Vec<String> = rows(v)
        .iter()
        .filter_map(|r| r["text"].as_str().map(String::from))
        .collect();
    t.sort();
    t
}

/// A word with a meaning is found by its text, its reading and its meaning; what misses it.
fn find_ways(all: &Value, find: impl Fn(&str) -> Result<Value>) -> Result<Vec<String>> {
    let mut found = phrase_meanings(all, &find)?;
    // A single word: its meaning is the dictionary's.
    let word =
        |r: &Value| !kaiwa_backend::lookup::is_phrase(r["text"].as_str().unwrap_or_default());
    let Some(row) = rows(all)
        .into_iter()
        .find(|r| word(r) && r["meaning"] != "")
    else {
        found.push("no demo word has a meaning in the dictionary excerpt".into());
        return Ok(found);
    };
    let text = row["text"].as_str().unwrap_or_default().to_string();
    let reading = kaiwa_lang::words::hiragana(&kaiwa_core::spoken(
        row["markup"].as_str().unwrap_or_default(),
    ));
    let meaning = row["meaning"]
        .as_str()
        .and_then(|m| m.split(", ").next())
        .unwrap_or_default()
        .to_uppercase();
    for (how, query) in [
        ("text", &text),
        ("reading", &reading),
        ("meaning", &meaning),
    ] {
        let hit = texts(&find(query)?);
        found.extend(
            (!hit.contains(&text)).then(|| format!("a search by {how} ({query}) misses {text}")),
        );
    }
    Ok(found)
}

/// The demo, its phrases translated by the recorded tutor the way a front end asks: one
/// request at a time (/LF611/, owner 22.12.2026).
fn demo_with_meanings(now: kaiwa_core::Moment) -> Result<TempBackend> {
    let b = TempBackend::new("sim-ui-words", true)?;
    let mut round = b.phrase_round(now)?;
    while let Some(ask) = round.ask() {
        if let (_, Some(e)) = b.take_meaning(now, ask.run()) {
            return Err(anyhow::anyhow!(e));
        }
    }
    Ok(b)
}

/// /LF611/: every phrase of the list (more than one word) shows a meaning, and a search by
/// that meaning finds it.
fn phrase_meanings(all: &Value, find: impl Fn(&str) -> Result<Value>) -> Result<Vec<String>> {
    let phrases: Vec<Value> = rows(all)
        .into_iter()
        .filter(|r| kaiwa_backend::lookup::is_phrase(r["text"].as_str().unwrap_or_default()))
        .collect();
    if phrases.is_empty() {
        return Ok(vec!["the demo has no phrase in its words".into()]);
    }
    let mut found = Vec::new();
    for row in phrases {
        let text = row["text"].as_str().unwrap_or_default();
        let meaning = row["meaning"].as_str().unwrap_or_default();
        if meaning.is_empty() {
            found.push(format!("the phrase {text} shows no meaning"));
            continue;
        }
        let hit = texts(&find(meaning)?);
        found.extend(
            (!hit.iter().any(|t| t == text))
                .then(|| format!("a search by the meaning ({meaning}) misses {text}")),
        );
    }
    Ok(found)
}

/// "Anhören" (/LF611/): the items of the words list or the review without text or voice to say.
fn unheard(words: &serde_json::Value, due: &serde_json::Value) -> Option<String> {
    let said = |v: &serde_json::Value| {
        let (m, voice) = (v["markup"].as_str(), v["voice"].as_str());
        m.is_some_and(|m| !m.is_empty()) && voice.is_some_and(|v| !v.is_empty())
    };
    let rows = words["rows"].as_array().into_iter().flatten();
    let silent = rows
        .chain(due.as_array().into_iter().flatten())
        .filter(|r| !said(r))
        .count();
    (silent > 0).then(|| format!("{silent} items have no markup or voice to hear"))
}

/// /LF611/, F-7: the words page lists every word of the review; firm and unsure split them
/// without remainder; a search finds a word by its kanji, its kana and its meaning; "review
/// these" starts a round of exactly the shown words, which counts only them (and leaves the
/// round of what is due alone); leaving the review ends it (`wordlist` tests). `tst_words.qml` tries what
/// the page does with it.
pub fn words(root: &Path) -> Result<Option<String>> {
    let now = kaiwa_backend::now();
    let dict = root.join("data/dict/kaiwa-dict-excerpt.sqlite");
    let b = demo_with_meanings(now)?;
    let find = |filter: &str, query: &str| wordlist::words_in(&b, &dict, now, filter, query);
    let all = find("all", "")?;
    let names = texts(&all);
    if names.len() < 2 {
        return Ok(Some("the demo has fewer than two words".into()));
    }
    let mut found = Vec::new();
    let mut split = texts(&find("sure", "")?);
    split.extend(texts(&find("unsure", "")?));
    split.sort();
    found.extend((split != names).then(|| "sure and unsure do not split all words".to_string()));

    found.extend(find_ways(&all, |q| find("all", q))?);

    // The round of a search: only its words, apart from the round of what is due.
    let due_before = b.review_round(now, "")?;
    let first = names[0].clone();
    let hit = texts(&find("all", &first)?);
    let n = b.review_these(now, "all", &first)?;
    let due = views::review(&b, now, 50)?;
    found.extend(unheard(&all, &due));
    let round = texts(&json!({ "rows": due }));
    found.extend(
        (round != hit || n != hit.len())
            .then(|| format!("the round holds {round:?}, the search showed {hit:?}")),
    );
    let r = b.review_round(now, "")?;
    found.extend((r["total"] != hit.len()).then(|| format!("the round counts {r}")));
    for t in &round {
        b.answer_review(t, t, false, now);
    }
    b.end_review_pick();
    let due_after = b.review_round(now, "")?;
    found.extend((due_before["done"] != due_after["done"]).then(|| {
        format!("the picked answers counted in the due round: {due_before} then {due_after}")
    }));
    Ok((!found.is_empty()).then(|| found.join("; ")))
}
