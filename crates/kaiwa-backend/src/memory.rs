//! What the characters remember (/LF123/): the keywords the learner said themselves, which
//! the next talk with that character tells the tutor. The rules (which words, how many) are
//! `kaiwa_core::memory`; this is the flow around them:
//!
//! ```text
//!   talk finished ─► journal TalkFinished ─► finish_talk ─► remember_talk ─► store
//!   settings tile ─► forget / forget_all  ─► journal Forgot ─► forgot       ─► store
//!   talk begins   ─► memories_of(character) ─► the tutor's instructions, the note on the page
//! ```
//!
//! Remembering happens when the journal applies the finished talk, so folding the journal on
//! another device gives the same list; a deletion is an event too and wins over the talks
//! before it in the journal's order.

use kaiwa_ai::privacy::Flow;
use kaiwa_core::clock::{Day, Moment};
use kaiwa_core::memory::{self, Memory, Noun};
use kaiwa_core::{Event, Lang, Scenario, Session};
use serde_json::{Value, json};

use crate::journal::{self, JournalError};
use crate::{Backend, lookup};

/// IPADIC subtypes of a noun a keyword may be: things and activities, not names, numbers,
/// pronouns, times (今日) or the nouns that only lean on another word (こと).
const KEYWORD_SUBS: [&str; 2] = ["一般", "サ変接続"];

/// Nouns that are polite set phrases in a talk (おねがいします), not something to remember.
const SET_PHRASES: [&str; 2] = ["おねがい", "お願い"];

/// The nouns of a line a keyword may be made of.
fn nouns(text: &str) -> Vec<Noun> {
    lookup::words()
        .words(text)
        .into_iter()
        .filter(|w| w.pos == "名詞" && KEYWORD_SUBS.contains(&w.sub.as_str()))
        // A lone kana is a sound or a particle gone astray, not a keyword.
        .filter(|w| !lone_kana(&w.key) && !SET_PHRASES.contains(&w.key.as_str()))
        .map(|w| Noun {
            key: w.key,
            reading: w.reading,
        })
        .collect()
}

/// One kana alone (の, ー).
fn lone_kana(s: &str) -> bool {
    s.chars().count() == 1 && s.chars().all(|c| matches!(c, '\u{3040}'..='\u{30ff}'))
}

impl Backend {
    /// What the character of `scenario` remembers, newest first; nothing for a scenario
    /// without a named character.
    pub fn memories_of(&self, scenario: &Scenario) -> anyhow::Result<Vec<Memory>> {
        let Some(name) = scenario.name.as_deref() else {
            return Ok(Vec::new());
        };
        let all = self.store.memories()?;
        Ok(memory::of(&all, name).into_iter().cloned().collect())
    }

    /// After a recorded talk `talk` on `day`: its character remembers what the learner said.
    pub(crate) fn remember_talk(
        &self,
        session: &Session,
        talk: &str,
        day: Day,
    ) -> anyhow::Result<()> {
        let Some(name) = session.scenario.name.as_deref() else {
            return Ok(());
        };
        let said = memory::said(session.turns(), name, nouns);
        if said.is_empty() {
            return Ok(());
        }
        let mut all = self.store.memories()?;
        memory::remember(&mut all, name, &said, day, talk);
        self.store.set_memories(&all)?;
        Ok(())
    }

    /// The learner deletes one keyword of a character, or all of its keywords.
    pub fn forget(
        &self,
        character: &str,
        keyword: Option<&str>,
        now: Moment,
    ) -> Result<(), JournalError> {
        let event = Event::Forgot {
            character: character.into(),
            keyword: keyword.map(str::to_string),
        };
        journal::record(self, &event, now)?;
        Ok(())
    }

    /// The learner deletes everything the characters remember.
    pub fn forget_all(&self, now: Moment) -> Result<(), JournalError> {
        journal::record(self, &Event::ForgotAll, now)?;
        Ok(())
    }
}

/// What a journaled deletion does.
pub(crate) fn forgot(b: &Backend, event: &Event) -> anyhow::Result<()> {
    let mut all = b.store.memories()?;
    match event {
        Event::Forgot { character, keyword } => {
            memory::forget(&mut all, character, keyword.as_deref());
        }
        _ => all.clear(),
    }
    b.store.set_memories(&all)?;
    Ok(())
}

/// The character as the learner reads it in either UI language: the Japanese name and the
/// title of a talk with it ("原田 (An der Konbini)"); a name without a scenario stays whole.
fn label(b: &Backend, character: &str, lang: Lang) -> String {
    let title = b
        .scenarios
        .values()
        .find(|s| s.name.as_deref() == Some(character))
        .map(|s| s.title.get(lang));
    match (character.split_once(" · "), title) {
        (Some((japanese, _)), Some(title)) => format!("{japanese} ({title})"),
        _ => character.to_string(),
    }
}

/// "18.12." or "Dec 18".
fn date(day: Day, lang: Lang) -> String {
    let (_, month, d) = day.ymd();
    if lang == Lang::De {
        return format!("{d}.{month}.");
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{} {d}", MONTHS[(month as usize - 1) % 12])
}

/// The note the talk page shows under the character's opening: the keyword the tutor was
/// told to take up (the newest) and the day of the talk it comes from. `None` without one.
pub fn note(memories: &[Memory], lang: Lang) -> Option<Value> {
    let first = memories.first()?;
    Some(json!({ "keyword": first.keyword, "date": date(first.day, lang) }))
}

/// The settings tile "Was sich die Figuren merken": per character its keywords, newest first.
/// Characters are listed by their newest keyword, the newest first.
pub fn view(b: &Backend, lang: Lang) -> anyhow::Result<Value> {
    let all = b.store.memories()?;
    let mut characters: Vec<&str> = Vec::new();
    for m in all.iter().rev() {
        if !characters.contains(&m.character.as_str()) {
            characters.push(&m.character);
        }
    }
    let rows: Vec<Value> = characters
        .into_iter()
        .map(|c| {
            let keywords: Vec<Value> = memory::of(&all, c)
                .into_iter()
                .map(|m| {
                    json!({
                        "keyword": m.keyword,
                        // The reading of a word in kana is the word.
                        "reading": if m.reading == m.keyword { "" } else { m.reading.as_str() },
                        "date": date(m.day, lang),
                    })
                })
                .collect();
            json!({ "character": c, "name": label(b, c, lang), "keywords": keywords })
        })
        .collect();
    Ok(json!({ "total": all.len(), "characters": rows }))
}

/// The row of "What leaves the device?" (/LF711/, /LF123/): the remembered keywords go to
/// the tutor with each talk, so a cloud tutor receives them. It follows the tutor's row.
pub fn flow(b: &Backend, tutor: &Flow, lang: Lang) -> anyhow::Result<Flow> {
    let all = b.store.memories()?;
    let de = lang == Lang::De;
    let words = all
        .iter()
        .rev()
        .map(|m| format!("{} ({})", m.keyword, label(b, &m.character, lang)))
        .collect::<Vec<_>>()
        .join(", ");
    let shown = match (all.is_empty(), de) {
        (true, true) => "noch keine",
        (true, false) => "none yet",
        (false, _) => &words,
    };
    let sends = match (tutor.cloud, de) {
        (false, true) => "nichts".to_string(),
        (false, false) => "nothing".to_string(),
        (true, true) => format!("Stichworte, die sich Figuren merken: {shown}"),
        (true, false) => format!("Keywords the characters remember: {shown}"),
    };
    Ok(flow_of(tutor, de, sends))
}

fn flow_of(tutor: &Flow, de: bool, sends: String) -> Flow {
    Flow {
        part: if de {
            "Gedächtnis der Figuren"
        } else {
            "What the characters remember"
        }
        .into(),
        provider: tutor.provider.clone(),
        cloud: tutor.cloud,
        place: tutor.place.clone(),
        sends,
    }
}

#[cfg(test)]
mod tests {
    use kaiwa_core::Input;
    use serde_json::Value;

    use super::*;
    use crate::TempBackend;
    use crate::flow::{Length, Talk};

    const T0: Moment = Moment {
        unix: 1_791_100_000,
        offset_min: 120,
    };
    const HOUR: i64 = 3_600;
    const SCENARIO: &str = "n5-02-jikoshoukai";
    const TANAKA: &str = "田中 · Tanaka";

    fn backend(name: &str) -> TempBackend {
        TempBackend::new(&format!("memory-{name}"), false).unwrap()
    }

    /// Only the words the name is made of stay out, not every word written with its kanji.
    #[test]
    fn a_word_inside_a_name_is_remembered() {
        for (name, line, want) in [
            ("清水 · Shimizu", "水をください", &["水"][..]),
            ("橋本 · Hashimoto", "本を読みます", &["本"]),
            ("田中先生 · Tanaka-sensei", "先生と本を読みます", &["本"]),
            ("さくら · Sakura", "さくらと水を飲みます", &["水"]),
            ("さくら · Sakura", "さくらさん、水を飲みますか", &["水"]),
            ("さくら · Sakura", "さくらさま、水を飲みますか", &["水"]),
        ] {
            let turn = kaiwa_core::session::TurnRecord {
                learner: line.into(),
                ..Default::default()
            };
            let said = memory::said(&[turn], name, nouns);
            let keys: Vec<&str> = said.iter().map(|n| n.key.as_str()).collect();
            assert_eq!(keys, want, "{name}: {line}");
        }
    }

    /// A whole short talk on the recorded tutor, begun at `at`: the learner says each goal's
    /// example.
    fn talk(b: &Backend, at: Moment) {
        let mut talk = Talk::begin(b, SCENARIO, at, Length::Short).unwrap().talk;
        let goals = talk.session().goals().to_vec();
        for (i, g) in goals.iter().enumerate() {
            talk.spend(60);
            let now = at.plus_secs(60 * (i as i64 + 1));
            talk.say(b, &g.help.example, Input::Spoken, now)
                .unwrap()
                .unwrap();
        }
        assert!(talk.finished());
    }

    fn keywords(b: &Backend) -> Vec<String> {
        b.store
            .memories()
            .unwrap()
            .into_iter()
            .map(|m| m.keyword)
            .collect()
    }

    fn keys(words: &str) -> Vec<String> {
        nouns(words).into_iter().map(|n| n.key).collect()
    }

    #[test]
    fn a_keyword_is_a_thing_not_a_name_a_time_or_a_pronoun() {
        assert_eq!(keys("コーヒーが好きです。"), ["コーヒー"]);
        assert_eq!(keys("私は昨日ビールを飲みました。"), ["ビール"]);
        assert_eq!(
            keys("東京に住んでいます。"),
            Vec::<String>::new(),
            "a place"
        );
        assert_eq!(keys("三人で行きました。"), Vec::<String>::new(), "a number");
        assert_eq!(keys("仕事は何ですか。"), ["仕事"]);
        assert_eq!(
            keys("おねがいします。"),
            Vec::<String>::new(),
            "a set phrase"
        );
    }

    #[test]
    fn a_finished_talk_leaves_the_learners_nouns_with_the_character() {
        let b = backend("finish");
        assert!(keywords(&b).is_empty());
        talk(&b, T0);

        let all = b.store.memories().unwrap();
        assert!(!all.is_empty() && all.len() <= kaiwa_core::memory::PER_TALK);
        let day = T0.plus_secs(180).day();
        for m in &all {
            assert_eq!(m.character, TANAKA);
            assert_eq!(m.day, day);
            assert!(!m.talk.is_empty());
        }
        // Words only the tutor said are not among them.
        let tutor_only = ["はじめまして", "お名前"];
        assert!(
            all.iter()
                .all(|m| !tutor_only.contains(&m.keyword.as_str()))
        );
    }

    #[test]
    fn the_next_talk_with_the_character_is_told_and_its_page_says_so() {
        let b = backend("told");
        talk(&b, T0);
        let newest = b.store.memories().unwrap().last().unwrap().keyword.clone();

        let talk = Talk::begin(&b, SCENARIO, T0.plus_secs(24 * HOUR), Length::Short)
            .unwrap()
            .talk;
        let told = talk.session().memories();
        assert_eq!(told[0].keyword, newest);
        assert!(
            talk.session()
                .reply_instructions()
                .contains(&format!("take up {newest}"))
        );

        let mut log = crate::log::Log::started(talk.session(), Lang::De);
        let view: Value = serde_json::from_str(&log.view()).unwrap();
        let first = &view[0];
        assert_eq!(first["memory"]["keyword"], newest.as_str());
        assert!(first["memory"]["date"].as_str().unwrap().ends_with('.'));

        // Another character is told nothing of it.
        let other = Talk::begin(&b, "n5-04-konbini", T0, Length::Short)
            .unwrap()
            .talk;
        assert!(other.session().memories().is_empty());
    }

    #[test]
    fn a_deleted_keyword_is_in_no_later_talk_and_not_in_a_resumed_one() {
        let b = backend("deleted");
        talk(&b, T0);
        let all = keywords(&b);
        let gone = all[0].clone();
        let mut open = Talk::begin(&b, SCENARIO, T0.plus_secs(24 * HOUR), Length::Short)
            .unwrap()
            .talk;
        assert!(open.session().memories().iter().any(|m| m.keyword == gone));
        // One line said, so the talk is one to continue.
        let line = open.session().goals()[0].help.example.clone();
        open.say(&b, &line, Input::Spoken, T0.plus_secs(24 * HOUR + 60))
            .unwrap();

        b.forget(TANAKA, Some(&gone), T0.plus_secs(25 * HOUR))
            .unwrap();

        assert!(!keywords(&b).contains(&gone));
        assert_eq!(keywords(&b).len(), all.len() - 1);
        // The open talk continues without it: the settings are not behind a running talk,
        // but a talk resumed later is told what is left.
        let resumed = Talk::resume(&b, T0.plus_secs(26 * HOUR)).unwrap().unwrap();
        assert!(
            resumed
                .talk
                .session()
                .memories()
                .iter()
                .all(|m| m.keyword != gone)
        );
    }

    #[test]
    fn deleting_one_or_all_is_journaled_and_folds_to_the_same() {
        let live = backend("live");
        talk(&live, T0);
        let first = keywords(&live)[0].clone();
        live.forget(TANAKA, Some(&first), T0.plus_secs(24 * HOUR))
            .unwrap();
        talk(&live, T0.plus_secs(48 * HOUR));
        let events = live.store.events().unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e.event, Event::Forgot { .. }))
        );

        // Folding the journal so far gives the list the learner has.
        let folded = backend("folded");
        for e in &live.store.events().unwrap() {
            journal::apply(&folded, &e.id, &e.event, e.at, journal::Pass::Live).unwrap();
        }
        assert_eq!(
            folded.store.memories().unwrap(),
            live.store.memories().unwrap()
        );

        live.forget_all(T0.plus_secs(72 * HOUR)).unwrap();
        assert!(keywords(&live).is_empty());
        assert!(
            live.store
                .events()
                .unwrap()
                .iter()
                .any(|e| matches!(e.event, Event::ForgotAll))
        );
    }

    #[test]
    fn two_devices_keep_each_others_keywords_once_and_a_deletion_stays() {
        let a = backend("dev-a");
        let b = backend("dev-b");
        a.share_base(T0).unwrap();
        b.merge(&a.journal().unwrap(), T0).unwrap();

        // The same talk on both devices says the same words: they must not double.
        talk(&a, T0.plus_secs(HOUR));
        talk(&b, T0.plus_secs(2 * HOUR));
        let once = keywords(&a).len();
        let from_a = a.journal().unwrap();
        a.merge(&b.journal().unwrap(), T0).unwrap();
        b.merge(&from_a, T0).unwrap();
        assert_eq!(keywords(&a), keywords(&b));
        assert_eq!(keywords(&a).len(), once, "{:?}", keywords(&a));

        // A deletion on one device is a later event: it holds after both merge.
        let gone = keywords(&a)[0].clone();
        b.forget(TANAKA, Some(&gone), T0.plus_secs(3 * HOUR))
            .unwrap();
        let from_b = b.journal().unwrap();
        a.merge(&from_b, T0).unwrap();
        assert!(!keywords(&a).contains(&gone));
        assert_eq!(keywords(&a), keywords(&b));

        // A talk on the other device from before the deletion does not bring it back.
        let c = backend("dev-c");
        c.merge(&a.journal().unwrap(), T0).unwrap();
        assert_eq!(keywords(&c), keywords(&a));
    }

    #[test]
    fn the_tile_lists_each_character_with_its_keywords_newest_first() {
        let b = backend("view");
        assert_eq!(view(&b, Lang::De).unwrap()["total"], 0);
        talk(&b, T0);
        let v = view(&b, Lang::De).unwrap();
        let all = b.store.memories().unwrap();
        assert_eq!(v["total"], all.len());
        let c = &v["characters"][0];
        assert_eq!(c["character"], TANAKA);
        assert_eq!(c["name"], "田中 (Sich vorstellen)");
        let en = view(&b, Lang::En).unwrap();
        assert_eq!(en["characters"][0]["name"], "田中 (Introducing yourself)");
        assert_eq!(
            c["keywords"][0]["keyword"],
            all.last().unwrap().keyword.as_str()
        );
    }

    #[test]
    fn what_leaves_the_device_names_the_keywords_for_a_cloud_tutor_only() {
        let b = backend("privacy");
        talk(&b, T0);
        let word = keywords(&b)[0].clone();
        let local = Flow {
            part: "Tutor".into(),
            provider: "Ollama".into(),
            cloud: false,
            place: "Lokal".into(),
            sends: "nichts".into(),
        };
        let row = flow(&b, &local, Lang::De).unwrap();
        assert!(!row.cloud && row.sends == "nichts", "{row:?}");

        let cloud = Flow {
            cloud: true,
            provider: "Anthropic".into(),
            place: "Cloud".into(),
            ..local
        };
        let row = flow(&b, &cloud, Lang::De).unwrap();
        assert!(row.cloud && row.sends.contains(&word), "{row:?}");
        assert!(row.sends.contains("田中 (Sich vorstellen)"), "{row:?}");
        let row = flow(&b, &cloud, Lang::En).unwrap();
        assert!(row.sends.starts_with("Keywords the characters remember"));

        // It is a row of the view the page reads, right after the tutor's.
        let rows = crate::sync_view::privacy(&b, Lang::De);
        assert_eq!(rows[2]["part"], "Gedächtnis der Figuren");
    }
}
