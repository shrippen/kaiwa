//! What a phrase of the word list means (/LF611/): the dictionary knows single words only, so
//! the set-up tutor translates a phrase the first time the list shows it, and Kaiwa keeps the
//! answer per text and UI language (journaled, so synced devices pay once).
//!
//! ```text
//!  list shown ─► phrase_round ─► ask ─► run (no lock) ─► take_meaning ─► journal PhraseMeant
//!                 (which, how many,       one at a time,       books cost, keeps the answer
//!                  tutor, limit)          newest first
//! ```
//!
//! No tutor set up: nothing is asked. Limit reached or a tutor error: the round ends with a
//! note and nothing more is asked until the list is shown again. The recorded tutor of the
//! demo and the simulation answers from fixtures; one without a recording is skipped quietly.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use kaiwa_ai::{AiError, ChatProvider};
use kaiwa_core::{Event, Lang, Moment};

use crate::Backend;
use crate::journal;
use crate::lookup::is_phrase;
use crate::words;

/// Phrases asked at most per showing of the list.
pub const MAX_PER_SHOWING: usize = 20;

/// Phrases being asked right now, so no two requests ask the same one.
/// Keyed by profile file and text.
static ASKING: Mutex<Option<HashSet<String>>> = Mutex::new(None);

fn busy_key(scope: &str, text: &str) -> String {
    format!("{scope}\n{text}")
}

fn asking<T>(f: impl FnOnce(&mut HashSet<String>) -> T) -> T {
    let mut guard = ASKING.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(HashSet::new))
}

/// The phrases to ask for one showing of the list, newest first.
pub struct PhraseRound {
    provider: Arc<dyn ChatProvider>,
    lang: Lang,
    /// The profile file, to tell its requests from another profile's.
    scope: String,
    queue: VecDeque<String>,
    /// Why nothing is asked although phrases wait (the cost limit), in words.
    pub refused: Option<String>,
}

/// One request, to run without any lock.
pub struct PhraseAsk {
    provider: Arc<dyn ChatProvider>,
    scope: String,
    text: String,
    lang: Lang,
}

/// The tutor's answer to a [`PhraseAsk`], to hand to [`Backend::take_meaning`].
pub struct PhraseAnswer {
    scope: String,
    text: String,
    lang: Lang,
    result: Result<String, AiError>,
}

/// What taking an answer did.
pub enum Taken {
    /// The meaning is kept: the list shows it now.
    Kept,
    /// Nothing to keep (an empty answer, a phrase without a recording): go on.
    Skipped,
    /// The tutor failed: the round ends; why, in words.
    Stopped(String),
}

/// The muted note above the list: the limit has its own sentence, any other failure is a
/// failed translation.
fn note(e: &AiError, lang: Lang) -> String {
    match e {
        AiError::Budget => words::tutor_failed(e, lang),
        _ => words::translation_failed(e, lang),
    }
}

impl PhraseRound {
    /// The next request; `None` when the round is done.
    pub fn ask(&mut self) -> Option<PhraseAsk> {
        loop {
            let text = self.queue.pop_front()?;
            if !asking(|set| set.insert(busy_key(&self.scope, &text))) {
                continue;
            }
            return Some(PhraseAsk {
                provider: self.provider.clone(),
                scope: self.scope.clone(),
                text,
                lang: self.lang,
            });
        }
    }

    /// How many phrases are left to ask.
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }
}

impl PhraseAsk {
    /// Asks the tutor.
    pub fn run(self) -> PhraseAnswer {
        let result = self.provider.translate(&self.text, self.lang.code());
        PhraseAnswer {
            scope: self.scope,
            text: self.text,
            lang: self.lang,
            result,
        }
    }
}

impl Backend {
    /// The round for the tutor of the profile (the recorded one in a demo build without any).
    pub fn phrase_round(&self, now: Moment) -> anyhow::Result<PhraseRound> {
        let (provider, recorded) = self.provider("");
        let ready = recorded || self.tutor_set_up();
        self.round_with(provider, ready, now)
    }

    /// [`Backend::phrase_round`] on `provider`; `ready` says whether a tutor is set up.
    fn round_with(
        &self,
        provider: Arc<dyn ChatProvider>,
        ready: bool,
        now: Moment,
    ) -> anyhow::Result<PhraseRound> {
        let lang = self.store.profile()?.ui_lang;
        let mut round = PhraseRound {
            provider,
            lang,
            scope: self.path.display().to_string(),
            queue: VecDeque::new(),
            refused: None,
        };
        if !ready {
            return Ok(round);
        }

        let told = self.store.meanings_in(lang.code())?;
        let mut items = self.store.items()?;
        items.sort_by(|a, b| b.added.unix.cmp(&a.added.unix).then(a.text.cmp(&b.text)));
        let busy = asking(|set| set.clone());
        let scope = round.scope.clone();
        round.queue = items
            .into_iter()
            .map(|i| i.text)
            .filter(|t| {
                !told.contains_key(t) && !busy.contains(&busy_key(&scope, t)) && is_phrase(t)
            })
            .take(MAX_PER_SHOWING)
            .collect();
        if round.queue.is_empty() {
            return Ok(round);
        }

        // No call while the limit is reached; otherwise the brake is armed for the calls.
        if self.over_budget(now)? {
            round.queue.clear();
            round.refused = Some(note(&AiError::Budget, lang));
            return Ok(round);
        }
        self.arm_brake(now)?;
        Ok(round)
    }

    /// Books what the request cost and keeps the meaning it gave; a failure to save is the
    /// error beside it.
    pub fn take_meaning(&self, now: Moment, got: PhraseAnswer) -> (Taken, Option<anyhow::Error>) {
        asking(|set| set.remove(&busy_key(&got.scope, &got.text)));
        let mut failed = self.book_costs(now, false).err();
        let meaning = match got.result {
            Ok(m) => m.trim().to_string(),
            // The recorded tutor has no answer: no error to the learner.
            Err(AiError::NoFixture) => return (Taken::Skipped, failed),
            Err(e) => {
                let note = note(&e, got.lang);
                return (Taken::Stopped(note), failed);
            }
        };
        if meaning.is_empty() {
            return (Taken::Skipped, failed);
        }
        let event = Event::PhraseMeant {
            text: got.text,
            lang: got.lang,
            meaning,
        };
        match journal::record(self, &event, now) {
            Ok(_) => (Taken::Kept, failed),
            Err(e) => {
                failed = failed.or(Some(e.into()));
                (Taken::Skipped, failed)
            }
        }
    }
}

/// What a journaled meaning does.
pub(crate) fn kept(b: &Backend, event: &Event) -> anyhow::Result<()> {
    let Event::PhraseMeant {
        text,
        lang,
        meaning,
    } = event
    else {
        return Ok(());
    };
    b.store.put_meaning(&kaiwa_store::Meaning {
        text: text.clone(),
        lang: lang.code().into(),
        meaning: meaning.clone(),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use kaiwa_ai::{Analysis, TurnRequest};
    use kaiwa_core::srs::{Item, ItemKind, Source};
    use serde_json::Value;

    use super::*;
    use crate::TempBackend;

    const T0: Moment = Moment {
        unix: 1_791_100_000,
        offset_min: 60,
    };
    const PHRASE: &str = "ビールを二つください";

    /// A tutor that counts its translations and answers `answer`.
    struct Counting {
        calls: AtomicUsize,
        answer: Result<&'static str, AiError>,
    }

    impl Counting {
        fn new(answer: Result<&'static str, AiError>) -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                answer,
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl ChatProvider for Counting {
        fn reply(&self, _: &TurnRequest) -> Result<String, AiError> {
            Err(AiError::NoFixture)
        }
        fn analyse(&self, _: &TurnRequest) -> Result<Analysis, AiError> {
            Err(AiError::NoFixture)
        }
        fn translate(&self, line: &str, lang: &str) -> Result<String, AiError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match &self.answer {
                Ok(a) => Ok(format!("{a} [{lang}] {line}")),
                Err(AiError::Budget) => Err(AiError::Budget),
                Err(_) => Err(AiError::Network("down".into())),
            }
        }
    }

    fn backend(name: &str) -> TempBackend {
        TempBackend::new(name, false).unwrap()
    }

    fn put(b: &Backend, text: &str, kind: ItemKind, at: i64) {
        let item = Item::new(text, kind, Source::NewWord, Moment::new(at, 60));
        b.store.put_item(&item).unwrap();
    }

    /// Runs a round to its end the way a front end does; returns how it ended.
    fn drain(b: &Backend, mut round: PhraseRound) -> Option<String> {
        while let Some(ask) = round.ask() {
            match b.take_meaning(T0, ask.run()) {
                (Taken::Stopped(e), _) => return Some(e),
                (_, Some(e)) => panic!("not saved: {e}"),
                _ => {}
            }
        }
        None
    }

    fn row(b: &Backend, text: &str) -> Value {
        let v = crate::wordlist::words_in(b, std::path::Path::new("none"), T0, "all", "").unwrap();
        v["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["text"] == text)
            .cloned()
            .unwrap()
    }

    #[test]
    fn a_phrase_is_asked_once_and_remembered() {
        let b = backend("meant-once");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("Zwei Bier"));
        assert_eq!(row(&b, PHRASE)["meaning"], "");

        assert!(drain(&b, b.round_with(tutor.clone(), true, T0).unwrap()).is_none());
        assert_eq!(tutor.calls(), 1);
        assert_eq!(
            row(&b, PHRASE)["meaning"],
            format!("Zwei Bier [de] {PHRASE}")
        );

        // The second showing asks nothing.
        let round = b.round_with(tutor.clone(), true, T0).unwrap();
        assert_eq!(round.waiting(), 0);
        drain(&b, round);
        assert_eq!(tutor.calls(), 1);
    }

    #[test]
    fn german_and_english_are_kept_apart() {
        let b = backend("meant-langs");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        drain(&b, b.round_with(tutor.clone(), true, T0).unwrap());

        b.set_setting("uiLang", "en", T0).unwrap();
        assert_eq!(row(&b, PHRASE)["meaning"], "", "not asked in English yet");
        drain(&b, b.round_with(tutor.clone(), true, T0).unwrap());
        assert_eq!(tutor.calls(), 2);
        assert_eq!(row(&b, PHRASE)["meaning"], format!("x [en] {PHRASE}"));
    }

    #[test]
    fn a_single_word_is_never_asked() {
        let b = backend("meant-word");
        put(&b, "天気", ItemKind::Word, 100);
        let tutor = Counting::new(Ok("x"));
        let round = b.round_with(tutor.clone(), true, T0).unwrap();
        assert_eq!(round.waiting(), 0);
        drain(&b, round);
        assert_eq!(tutor.calls(), 0);
    }

    #[test]
    fn without_a_tutor_nothing_is_asked() {
        let b = backend("meant-none");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        let round = b.round_with(tutor.clone(), false, T0).unwrap();
        assert_eq!(round.waiting(), 0);
        assert!(round.refused.is_none());
        assert_eq!(tutor.calls(), 0);
    }

    #[test]
    fn with_the_limit_reached_nothing_is_asked() {
        let b = backend("meant-limit");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        b.set_cost_limit(Some(0), T0).unwrap();
        let tutor = Counting::new(Ok("x"));
        let round = b.round_with(tutor.clone(), true, T0).unwrap();
        assert_eq!(round.waiting(), 0);
        assert!(round.refused.unwrap().contains("Kostenlimit"));
        assert_eq!(tutor.calls(), 0);
    }

    #[test]
    fn an_error_ends_the_round_and_a_new_showing_asks_again() {
        let b = backend("meant-error");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        put(&b, "おはようございます", ItemKind::Phrase, 200);
        let down = Counting::new(Err(AiError::Network("x".into())));
        let stopped = drain(&b, b.round_with(down.clone(), true, T0).unwrap());
        assert!(stopped.unwrap().contains("down"));
        assert_eq!(
            down.calls(),
            1,
            "the second phrase waits for the next showing"
        );
        assert_eq!(row(&b, PHRASE)["meaning"], "");

        let up = Counting::new(Ok("ok"));
        drain(&b, b.round_with(up.clone(), true, T0).unwrap());
        assert_eq!(up.calls(), 2);
    }

    #[test]
    fn an_empty_answer_is_not_remembered_and_a_missing_recording_is_skipped() {
        let b = backend("meant-empty");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        struct Blank;
        impl ChatProvider for Blank {
            fn reply(&self, _: &TurnRequest) -> Result<String, AiError> {
                Ok("  ".into())
            }
            fn analyse(&self, _: &TurnRequest) -> Result<Analysis, AiError> {
                Err(AiError::NoFixture)
            }
        }
        assert!(drain(&b, b.round_with(Arc::new(Blank), true, T0).unwrap()).is_none());
        assert!(b.store.meanings().unwrap().is_empty());

        struct Unrecorded;
        impl ChatProvider for Unrecorded {
            fn reply(&self, _: &TurnRequest) -> Result<String, AiError> {
                Err(AiError::NoFixture)
            }
            fn analyse(&self, _: &TurnRequest) -> Result<Analysis, AiError> {
                Err(AiError::NoFixture)
            }
        }
        assert!(drain(&b, b.round_with(Arc::new(Unrecorded), true, T0).unwrap()).is_none());
        assert!(b.store.meanings().unwrap().is_empty());
    }

    #[test]
    fn at_most_twenty_are_asked_per_showing_newest_first() {
        let b = backend("meant-cap");
        for n in 0..(MAX_PER_SHOWING + 5) {
            put(
                &b,
                &format!("ビールを{n}つください"),
                ItemKind::Pattern,
                100 + n as i64,
            );
        }
        let mut round = b.round_with(Counting::new(Ok("x")), true, T0).unwrap();
        assert_eq!(round.waiting(), MAX_PER_SHOWING);
        let first = round.ask().unwrap();
        assert_eq!(
            first.text,
            format!("ビールを{}つください", MAX_PER_SHOWING + 4)
        );
        asking(|set| set.remove(&busy_key(&first.scope, &first.text)));
    }

    #[test]
    fn a_phrase_being_asked_is_not_asked_twice() {
        let b = backend("meant-busy");
        put(&b, "ビールを七つください", ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        let mut first = b.round_with(tutor.clone(), true, T0).unwrap();
        let ask = first.ask().unwrap();

        assert_eq!(
            b.round_with(tutor.clone(), true, T0).unwrap().waiting(),
            0,
            "in flight"
        );
        b.take_meaning(T0, ask.run());
        assert_eq!(b.round_with(tutor, true, T0).unwrap().waiting(), 0, "kept");
    }

    #[test]
    fn the_meaning_is_found_by_search_and_survives_a_refold() {
        let b = backend("meant-fold");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        drain(
            &b,
            b.round_with(Counting::new(Ok("Zwei Bier")), true, T0)
                .unwrap(),
        );
        let v = crate::wordlist::words_in(&b, std::path::Path::new("none"), T0, "all", "zwei bier")
            .unwrap();
        assert_eq!(v["rows"].as_array().unwrap().len(), 1);

        // Folding the journal on another profile gives the same meanings.
        let folded = backend("meant-folded");
        for e in &b.store.events().unwrap() {
            journal::apply(&folded, &e.id, &e.event, e.at, journal::Pass::Live).unwrap();
        }
        assert_eq!(
            folded.store.meanings().unwrap(),
            b.store.meanings().unwrap()
        );
        assert!(
            b.store
                .events()
                .unwrap()
                .iter()
                .any(|e| matches!(e.event, Event::PhraseMeant { .. }))
        );
    }

    #[test]
    fn export_import_and_a_wipe_carry_them() {
        let mut b = backend("meant-export");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        drain(&b, b.round_with(Counting::new(Ok("x")), true, T0).unwrap());
        let exported = b.store.export(T0).unwrap();
        assert_eq!(exported["meanings"].as_array().unwrap().len(), 1);

        let other = backend("meant-import");
        other.store.import(&exported).unwrap();
        assert_eq!(other.store.meanings().unwrap(), b.store.meanings().unwrap());

        b.wipe().unwrap();
        assert!(b.store.meanings().unwrap().is_empty());
    }

    #[test]
    fn the_recorded_tutor_translates_the_demo_phrases_in_both_languages() {
        let tutor = crate::recorded_tutor("");
        assert_eq!(tutor.translate(PHRASE, "de").unwrap(), "Zwei Bier, bitte.");
        assert_eq!(tutor.translate(PHRASE, "en").unwrap(), "Two beers, please.");
        assert_eq!(
            tutor.translate("全く別の文です", "de"),
            Err(AiError::NoFixture)
        );
    }
}
