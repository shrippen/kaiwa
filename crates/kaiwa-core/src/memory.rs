//! What a character remembers (/LF123/): keywords the learner said themselves, at most
//! [`PER_CHARACTER`] per character, the newest kept. A finished talk adds the nouns of the
//! learner's own lines; the next talk with that character tells the tutor, which may pick one
//! up. A keyword is gone when the learner deletes it, and then it is in no later talk.
//!
//! ```text
//!   learner's turns ──► said() ──► remember() ──► the list (old … new) ──► prompt()
//!        (nouns of each line         at most 3 per talk,                     newest first
//!         by the caller's              10 per character
//!         segmenter)
//! ```
//!
//! Which words are nouns is the language data's business (`kaiwa-lang`); the core takes the
//! segmenter as a function and knows no dictionary.

use serde::{Deserialize, Serialize};

use crate::clock::Day;
use crate::session::TurnRecord;

/// Keywords one character keeps; the oldest goes first.
pub const PER_CHARACTER: usize = 10;
/// Keywords one talk adds at most (the newest of what the learner said), so one long talk
/// does not fill the character's memory alone.
pub const PER_TALK: usize = 3;
/// Between a character's Japanese and Latin name ("田中 · Tanaka").
const NAME_SEP: &str = " · ";

/// A keyword a character remembers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    /// The character, by the scenario's name ("田中 · Tanaka").
    pub character: String,
    /// The word as the learner said it, in its dictionary form.
    pub keyword: String,
    /// Its reading in hiragana; empty when unknown.
    #[serde(default)]
    pub reading: String,
    /// The day of the talk it comes from.
    pub day: Day,
    /// That talk's id.
    pub talk: String,
}

/// A noun of a line, as the segmenter hands it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Noun {
    pub key: String,
    pub reading: String,
}

/// The name a learner reads: "Tanaka" of "田中 · Tanaka", else the whole.
pub fn short_name(character: &str) -> &str {
    character.rsplit(NAME_SEP).next().unwrap_or(character)
}

/// The nouns of the learner's own lines, once each, in the order they were last said.
/// Lines marked as misrecognised (/LF113/) and words of the character's own name stay out;
/// nothing the character said is looked at.
pub fn said(turns: &[TurnRecord], character: &str, nouns: impl Fn(&str) -> Vec<Noun>) -> Vec<Noun> {
    let mut out: Vec<Noun> = Vec::new();
    for turn in turns.iter().filter(|t| !t.misrecognized) {
        for noun in nouns(&turn.learner) {
            let named = character.split(NAME_SEP).any(|p| p.contains(&noun.key));
            if named {
                continue;
            }
            out.retain(|n| n.key != noun.key);
            out.push(noun);
        }
    }
    out
}

/// Adds the newest [`PER_TALK`] of `said` to `all` (oldest first, all characters) as the
/// talk `talk` of `day`; a keyword the character had already moves to the end. Then the
/// character keeps its newest [`PER_CHARACTER`].
pub fn remember(all: &mut Vec<Memory>, character: &str, said: &[Noun], day: Day, talk: &str) {
    let first = said.len().saturating_sub(PER_TALK);
    for noun in &said[first..] {
        all.retain(|m| !(m.character == character && m.keyword == noun.key));
        all.push(Memory {
            character: character.into(),
            keyword: noun.key.clone(),
            reading: noun.reading.clone(),
            day,
            talk: talk.into(),
        });
    }
    let over = all
        .iter()
        .filter(|m| m.character == character)
        .count()
        .saturating_sub(PER_CHARACTER);
    let mut drop = over;
    all.retain(|m| {
        if drop > 0 && m.character == character {
            drop -= 1;
            return false;
        }
        true
    });
}

/// Deletes `keyword` of `character`; with no keyword, all of the character's.
pub fn forget(all: &mut Vec<Memory>, character: &str, keyword: Option<&str>) {
    all.retain(|m| m.character != character || keyword.is_some_and(|k| k != m.keyword));
}

/// What one character remembers, newest first: what its next talk tells the tutor.
pub fn of<'a>(all: &'a [Memory], character: &str) -> Vec<&'a Memory> {
    all.iter()
        .rev()
        .filter(|m| m.character == character)
        .collect()
}

/// The tutor's instruction for a character's memory (newest first); empty without any.
/// The first word is the one to take up, so the note on the page names it too.
pub fn prompt(memories: &[Memory]) -> String {
    let Some(first) = memories.first() else {
        return String::new();
    };
    let list = memories
        .iter()
        .map(|m| format!("{} (said in the talk of {})", m.keyword, m.day.iso()))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "\nYou remember these words from earlier talks, which the learner said themselves, newest first: {list}.\n\
         In your first reply, take up {first} briefly and naturally, if it fits the scene; otherwise leave it. \
         Mention the other words only when the learner brings them up.",
        first = first.keyword,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Input;

    fn turn(text: &str, misrecognized: bool) -> TurnRecord {
        TurnRecord {
            learner: text.into(),
            input: Input::Spoken,
            corrections: vec![],
            new_words: vec![],
            understood: true,
            aided: false,
            from_help: false,
            xp: 0,
            reply: "tutor says パン".into(),
            misrecognized,
            disputed: vec![],
            markup: String::new(),
            incomplete: false,
        }
    }

    /// A segmenter for the tests: every katakana run is a noun.
    fn katakana(text: &str) -> Vec<Noun> {
        let mut out = Vec::new();
        let mut run = String::new();
        for c in text.chars().chain(std::iter::once(' ')) {
            if ('ァ'..='ヺ').contains(&c) || c == 'ー' {
                run.push(c);
                continue;
            }
            if !run.is_empty() {
                out.push(Noun {
                    key: std::mem::take(&mut run),
                    reading: String::new(),
                });
            }
        }
        out
    }

    fn keys(all: &[Memory]) -> Vec<&str> {
        all.iter().map(|m| m.keyword.as_str()).collect()
    }

    fn nouns(words: &[&str]) -> Vec<Noun> {
        words
            .iter()
            .map(|w| Noun {
                key: (*w).into(),
                reading: String::new(),
            })
            .collect()
    }

    #[test]
    fn only_the_learners_own_words_count() {
        let turns = [turn("コーヒーが好きです", false), turn("ビールも", false)];
        let said = said(&turns, "田中 · Tanaka", katakana);
        // "パン" is in the tutor's reply only.
        assert_eq!(said, nouns(&["コーヒー", "ビール"]));
    }

    #[test]
    fn a_misrecognised_line_and_the_characters_name_stay_out() {
        let turns = [turn("タナカさんとコーヒー", false), turn("ビール", true)];
        let said = said(&turns, "タナカ · Tanaka", katakana);
        assert_eq!(said, nouns(&["コーヒー"]));
    }

    #[test]
    fn a_word_said_twice_counts_where_it_was_said_last() {
        let turns = [turn("コーヒー ビール", false), turn("コーヒー", false)];
        assert_eq!(
            said(&turns, "田中 · Tanaka", katakana),
            nouns(&["ビール", "コーヒー"])
        );
    }

    #[test]
    fn a_talk_adds_its_newest_three() {
        let mut all = Vec::new();
        let said = nouns(&["a", "b", "c", "d", "e"]);
        remember(&mut all, "田中 · Tanaka", &said, Day(10), "dev-1");
        assert_eq!(keys(&all), ["c", "d", "e"]);
        assert!(all.iter().all(|m| m.day == Day(10) && m.talk == "dev-1"));
    }

    #[test]
    fn a_character_keeps_ten_and_drops_the_oldest() {
        let mut all = Vec::new();
        for i in 0..5 {
            let said = nouns(&[&format!("w{i}a"), &format!("w{i}b"), &format!("w{i}c")]);
            remember(&mut all, "田中 · Tanaka", &said, Day(i), "t");
        }
        // Another character is not touched by Tanaka's limit.
        remember(&mut all, "山田 · Yamada", &nouns(&["x"]), Day(9), "t");
        let tanaka: Vec<&str> = all
            .iter()
            .filter(|m| m.character == "田中 · Tanaka")
            .map(|m| m.keyword.as_str())
            .collect();
        assert_eq!(tanaka.len(), PER_CHARACTER);
        assert_eq!(tanaka[0], "w1c", "the five oldest are gone: {tanaka:?}");
        assert_eq!(tanaka[9], "w4c");
        assert!(keys(&all).contains(&"x"));
    }

    #[test]
    fn a_keyword_said_again_moves_to_the_newest_with_its_new_talk() {
        let mut all = Vec::new();
        remember(&mut all, "田中 · Tanaka", &nouns(&["a", "b"]), Day(1), "t1");
        remember(&mut all, "田中 · Tanaka", &nouns(&["a"]), Day(2), "t2");
        assert_eq!(keys(&all), ["b", "a"]);
        assert_eq!(all[1].day, Day(2));
        assert_eq!(all[1].talk, "t2");
    }

    #[test]
    fn forgetting_takes_one_keyword_or_all_of_a_character() {
        let mut all = Vec::new();
        remember(&mut all, "田中 · Tanaka", &nouns(&["a", "b"]), Day(1), "t");
        remember(&mut all, "山田 · Yamada", &nouns(&["a"]), Day(1), "t");
        forget(&mut all, "田中 · Tanaka", Some("a"));
        assert_eq!(keys(&all), ["b", "a"]);
        forget(&mut all, "田中 · Tanaka", None);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].character, "山田 · Yamada");
    }

    #[test]
    fn the_prompt_names_the_newest_first_and_is_empty_without_memory() {
        assert_eq!(prompt(&[]), "");
        let mut all = Vec::new();
        remember(
            &mut all,
            "田中 · Tanaka",
            &nouns(&["ビール", "コーヒー"]),
            Day(20_800),
            "t",
        );
        let list: Vec<Memory> = of(&all, "田中 · Tanaka").into_iter().cloned().collect();
        let p = prompt(&list);
        assert!(p.contains("コーヒー (said in the talk of"), "{p}");
        assert!(p.contains("take up コーヒー"), "{p}");
        assert!(p.find("コーヒー").unwrap() < p.find("ビール").unwrap());
    }

    /// The recorded tutor answers by the learner's line alone: a memory in the instructions
    /// changes nothing it answers (demo and persona runs stay as they were).
    #[test]
    fn a_memory_changes_the_instructions_not_the_recorded_answers() {
        use crate::{Amount, Lang, Scenario, Session};
        use kaiwa_ai::mock::MockProvider;
        use std::sync::Arc;

        let scenario = || {
            Scenario::from_json(include_str!(
                "../../../data/scenarios/n5-02-jikoshoukai.json"
            ))
            .unwrap()
        };
        let tutor = || {
            Arc::new(
                MockProvider::from_json(include_str!(
                    "../../../qa/fixtures/n5-02-jikoshoukai.json"
                ))
                .unwrap(),
            )
        };
        let name = scenario().name.unwrap();
        let mut all = Vec::new();
        remember(&mut all, &name, &nouns(&["コーヒー"]), Day(20_800), "t");
        let told: Vec<Memory> = of(&all, &name).into_iter().cloned().collect();

        let mut plain = Session::new(scenario(), tutor(), Amount::Little, Lang::De);
        let mut with =
            Session::new(scenario(), tutor(), Amount::Little, Lang::De).with_memories(told.clone());
        assert!(!plain.reply_instructions().contains("コーヒー"));
        assert!(with.reply_instructions().contains("take up コーヒー"));
        assert_eq!(with.memories(), told);

        let line = "マラです。よろしくおねがいします。";
        let a = plain.turn(line, Input::Typed).unwrap();
        let b = with.turn(line, Input::Typed).unwrap();
        assert_eq!(a.reply, b.reply);
    }

    #[test]
    fn the_short_name_is_the_latin_one() {
        assert_eq!(short_name("田中 · Tanaka"), "Tanaka");
        assert_eq!(short_name("Tanaka"), "Tanaka");
    }
}
