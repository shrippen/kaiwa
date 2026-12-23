//! The readings Kaiwa finds itself agree with those the scenarios and the recorded answers
//! carry (/LF110/): their texts are read again without markup. With
//! UniDic where it is installed; CI has IPADIC only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kaiwa_lang::words::hiragana;
use kaiwa_lang::{Words, furigana};

/// The text without markup, and per kanji run (its place in the text) the run and its reading.
fn runs(markup: &str) -> (String, BTreeMap<usize, (String, String)>) {
    let mut plain = String::new();
    let mut out = BTreeMap::new();
    let mut rest = markup;
    while let Some((before, tail)) = rest.split_once('{') {
        plain.push_str(before);
        let Some((inner, after)) = tail.split_once('}') else {
            break;
        };
        let mut parts = inner.split('|');
        let kanji = parts.next().unwrap_or_default();
        if let Some(reading) = parts.next() {
            out.insert(plain.len(), (kanji.to_string(), hiragana(reading)));
        }
        plain.push_str(kanji);
        rest = after;
    }
    plain.push_str(rest);
    (plain, out)
}

fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        serde_json::Value::Object(m) => m.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            json_files(&path, out);
            continue;
        }
        if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
}

#[test]
fn readings_agree_with_the_scenarios() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    json_files(&root.join("data"), &mut files);
    json_files(&root.join("qa/fixtures"), &mut files);
    let mut texts = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap();
        strings(&serde_json::from_str(&text).unwrap(), &mut texts);
    }

    let words = Words::new().unwrap();
    let mut same = 0;
    let mut wrong = Vec::new();
    for text in texts.iter().filter(|t| t.contains('{')) {
        let (plain, want) = runs(text);
        let (_, got) = runs(&furigana(&words, &plain));
        for (at, (kanji, reading)) in &want {
            // Left without a reading, or the word is cut in another place.
            let Some((_, found)) = got.get(at).filter(|(k, _)| k == kanji) else {
                continue;
            };
            if found == reading {
                same += 1;
                continue;
            }
            wrong.push(format!("{kanji}: {reading}, not {found}: {plain}"));
        }
    }

    assert!(same > 300, "only {same} compared");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
