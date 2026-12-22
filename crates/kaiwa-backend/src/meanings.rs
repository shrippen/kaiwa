//! What a phrase of the word list means (/LF611/): the dictionary knows single words only, so
//! the set-up tutor translates a phrase the first time the list shows it, and Kaiwa keeps the
//! answer per text and UI language (journaled, so synced devices pay once).
//!
//! ```text
//!  list shown ─► phrase_round ─► ask ─► run (no lock) ─► take_meaning ─► journal PhraseMeant
//!                 (which, how many,       waits for the          books cost, keeps the answer
//!                  tutor if any)          running request
//! ```
//!
//! No tutor set up: nothing is asked. A tutor error (the cost limit is one, for a tutor that
//! costs) ends the round with a note; the next showing asks again. A round left behind
//! ([`Stopper`]) sets no note, and an answer for a profile that is gone (switched, wiped,
//! imported over) is not kept. The recorded tutor of the demo and the simulation answers
//! from fixtures; one without a recording is skipped quietly.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use kaiwa_ai::{AiError, ChatProvider};
use kaiwa_core::{Event, Lang, Moment};

use crate::Backend;
use crate::journal;
use crate::lookup::is_phrase;
use crate::words;

/// Phrases asked at most per showing of the list.
pub const MAX_PER_SHOWING: usize = 20;

/// The one request running in this process (profile file and text): the next one waits.
static RUNNING: Mutex<Option<String>> = Mutex::new(None);
/// Signalled when the running request is over.
static FREE: Condvar = Condvar::new();

fn busy_key(scope: &str, text: &str) -> String {
    format!("{scope}\n{text}")
}

fn running() -> MutexGuard<'static, Option<String>> {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner())
}

/// The right to have a request running; over when dropped, with its answer taken or lost.
struct Turn;

impl Turn {
    /// Waits until no request runs, then takes the turn for `key`.
    fn take(key: String) -> Self {
        let mut held = running();
        while held.is_some() {
            held = FREE.wait(held).unwrap_or_else(|e| e.into_inner());
        }
        *held = Some(key);
        Turn
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        *running() = None;
        FREE.notify_all();
    }
}

/// Leaves a round: it asks no more and sets no note.
#[derive(Clone, Default)]
pub struct Stopper(Arc<AtomicBool>);

impl Stopper {
    pub fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn stopped(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The phrases to ask for one showing of the list, newest first.
pub struct PhraseRound {
    /// `None` without a tutor or without a phrase to ask.
    provider: Option<Arc<dyn ChatProvider>>,
    lang: Lang,
    /// The profile file, to tell its requests from another profile's.
    scope: String,
    /// The profile as it was when the round started ([`Backend::stamp`]).
    stamp: u64,
    queue: VecDeque<String>,
    stopper: Stopper,
}

/// One request, to run without any lock.
pub struct PhraseAsk {
    provider: Arc<dyn ChatProvider>,
    text: String,
    lang: Lang,
    stamp: u64,
    stopper: Stopper,
    turn: Turn,
}

/// The tutor's answer to a [`PhraseAsk`], to hand to [`Backend::take_meaning`].
pub struct PhraseAnswer {
    text: String,
    lang: Lang,
    stamp: u64,
    stopper: Stopper,
    result: Result<String, AiError>,
    /// Held until the answer is taken.
    _turn: Turn,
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
    /// The handle to leave this round with.
    pub fn stopper(&self) -> Stopper {
        self.stopper.clone()
    }

    /// The next request, once no other runs (blocks: not for the GUI thread); `None` when
    /// the round is done or left.
    pub fn ask(&mut self) -> Option<PhraseAsk> {
        let provider = self.provider.clone()?;
        let text = self.queue.pop_front()?;
        let turn = Turn::take(busy_key(&self.scope, &text));

        // The round may have been left while it waited.
        if self.stopper.stopped() {
            return None;
        }
        Some(PhraseAsk {
            provider,
            text,
            lang: self.lang,
            stamp: self.stamp,
            stopper: self.stopper(),
            turn,
        })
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
            text: self.text,
            lang: self.lang,
            stamp: self.stamp,
            stopper: self.stopper,
            result,
            _turn: self.turn,
        }
    }
}

impl Backend {
    /// The round for the tutor of the profile (the recorded one in a demo build without any).
    pub fn phrase_round(&self, now: Moment) -> anyhow::Result<PhraseRound> {
        self.round_with(|| Some(self.ready_tutor("")?.0), now)
    }

    /// [`Backend::phrase_round`] on `tutor`, which is only built when a phrase waits.
    fn round_with(
        &self,
        tutor: impl FnOnce() -> Option<Arc<dyn ChatProvider>>,
        now: Moment,
    ) -> anyhow::Result<PhraseRound> {
        let lang = self.store.profile()?.ui_lang;
        let mut round = PhraseRound {
            provider: None,
            lang,
            scope: self.path.display().to_string(),
            stamp: self.stamp(),
            queue: VecDeque::new(),
            stopper: Stopper::default(),
        };

        let told = self.store.meanings_in(lang.code())?;
        let mut items = self.store.items()?;
        items.sort_by(|a, b| b.added.unix.cmp(&a.added.unix).then(a.text.cmp(&b.text)));
        let busy = running().clone();
        round.queue = items
            .into_iter()
            .map(|i| i.text)
            .filter(|t| {
                !told.contains_key(t)
                    && busy.as_ref() != Some(&busy_key(&round.scope, t))
                    && is_phrase(t)
            })
            .take(MAX_PER_SHOWING)
            .collect();
        if round.queue.is_empty() {
            return Ok(round);
        }

        round.provider = tutor();
        if round.provider.is_none() {
            round.queue.clear();
            return Ok(round);
        }
        // A tutor that costs is braked at the limit, a local one is not (as in a talk).
        let _ = self.arm_brake(now);
        Ok(round)
    }

    /// Books what the request cost and keeps the meaning it gave; a failure to save comes
    /// beside it, in words, and ends the round.
    pub fn take_meaning(&self, now: Moment, got: PhraseAnswer) -> (Taken, Option<String>) {
        let unsaved = |e: String| words::unsaved(&e, got.lang);
        let booked = self.book_costs(now, false);
        let mut failed = booked.err().map(|e| unsaved(format!("{e:#}")));
        if failed.is_some() {
            got.stopper.stop();
        }

        // The profile it was asked for is gone: its meaning does not land in this one. After a
        // wipe or an import the cost above does: it is spent, and the limit should know it.
        if got.stamp != self.stamp() {
            got.stopper.stop();
            return (Taken::Skipped, failed);
        }

        let meaning = match got.result {
            Ok(m) => m.trim().to_string(),
            // The recorded tutor has no answer: no error to the learner.
            Err(AiError::NoFixture) => return (Taken::Skipped, failed),
            // A round left behind sets no note over the new one.
            Err(_) if got.stopper.stopped() => return (Taken::Skipped, failed),
            Err(e) => {
                got.stopper.stop();
                return (Taken::Stopped(note(&e, got.lang)), failed);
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
                got.stopper.stop();
                failed = failed.or_else(|| Some(words::unsaved(&e.to_string(), got.lang)));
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

    use std::time::Duration;

    use kaiwa_ai::cost::Metered;
    use kaiwa_ai::openai::OpenAiCompatible;
    use kaiwa_ai::transport::{FakeTransport, Transport};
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

    /// A round on `tutor`; `ready` says whether one is set up.
    fn round(b: &Backend, tutor: Arc<dyn ChatProvider>, ready: bool) -> PhraseRound {
        b.round_with(move || ready.then_some(tutor), T0).unwrap()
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

        assert!(drain(&b, round(&b, tutor.clone(), true)).is_none());
        assert_eq!(tutor.calls(), 1);
        assert_eq!(
            row(&b, PHRASE)["meaning"],
            format!("Zwei Bier [de] {PHRASE}")
        );

        // The second showing asks nothing.
        let round = round(&b, tutor.clone(), true);
        assert_eq!(round.waiting(), 0);
        drain(&b, round);
        assert_eq!(tutor.calls(), 1);
    }

    #[test]
    fn german_and_english_are_kept_apart() {
        let b = backend("meant-langs");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        drain(&b, round(&b, tutor.clone(), true));

        b.set_setting("uiLang", "en", T0).unwrap();
        assert_eq!(row(&b, PHRASE)["meaning"], "", "not asked in English yet");
        drain(&b, round(&b, tutor.clone(), true));
        assert_eq!(tutor.calls(), 2);
        assert_eq!(row(&b, PHRASE)["meaning"], format!("x [en] {PHRASE}"));
    }

    #[test]
    fn a_single_word_is_never_asked() {
        let b = backend("meant-word");
        put(&b, "天気", ItemKind::Word, 100);
        let tutor = Counting::new(Ok("x"));
        let round = round(&b, tutor.clone(), true);
        assert_eq!(round.waiting(), 0);
        drain(&b, round);
        assert_eq!(tutor.calls(), 0);
    }

    #[test]
    fn without_a_tutor_nothing_is_asked() {
        let b = backend("meant-none");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        let round = round(&b, tutor.clone(), false);
        assert_eq!(round.waiting(), 0);
        assert_eq!(tutor.calls(), 0);
    }

    #[test]
    fn an_error_ends_the_round_and_a_new_showing_asks_again() {
        let b = backend("meant-error");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        put(&b, "おはようございます", ItemKind::Phrase, 200);
        let down = Counting::new(Err(AiError::Network("x".into())));
        let stopped = drain(&b, round(&b, down.clone(), true));
        assert!(stopped.unwrap().contains("down"));
        assert_eq!(
            down.calls(),
            1,
            "the second phrase waits for the next showing"
        );
        assert_eq!(row(&b, PHRASE)["meaning"], "");

        let up = Counting::new(Ok("ok"));
        drain(&b, round(&b, up.clone(), true));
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
        assert!(drain(&b, round(&b, Arc::new(Blank), true)).is_none());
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
        assert!(drain(&b, round(&b, Arc::new(Unrecorded), true)).is_none());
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
        let mut round = round(&b, Counting::new(Ok("x")), true);
        assert_eq!(round.waiting(), MAX_PER_SHOWING);
        let first = round.ask().unwrap();
        assert_eq!(
            first.text,
            format!("ビールを{}つください", MAX_PER_SHOWING + 4)
        );
        drop(first);
    }

    #[test]
    fn a_phrase_being_asked_is_not_asked_twice() {
        let b = backend("meant-busy");
        put(&b, "ビールを七つください", ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        let mut first = round(&b, tutor.clone(), true);
        let ask = first.ask().unwrap();

        assert_eq!(round(&b, tutor.clone(), true).waiting(), 0, "in flight");
        b.take_meaning(T0, ask.run());
        assert_eq!(round(&b, tutor, true).waiting(), 0, "kept");
    }

    #[test]
    fn the_meaning_is_found_by_search_and_survives_a_refold() {
        let b = backend("meant-fold");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        drain(&b, round(&b, Counting::new(Ok("Zwei Bier")), true));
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
        drain(&b, round(&b, Counting::new(Ok("x")), true));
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

    /// A tutor behind the backend's meter whose server counts what reaches it.
    fn metered(b: &Backend, cloud: bool) -> Arc<OpenAiCompatible<Metered<Server>>> {
        let answer = serde_json::json!({ "choices": [{ "message": { "content": "Zwei Bier" } }] });
        Arc::new(OpenAiCompatible {
            base_url: "http://tutor".into(),
            api_key: String::new(),
            reply_model: "m".into(),
            analysis_model: "m".into(),
            transport: Metered::new(Server(FakeTransport::new(answer)), b.meter.clone(), cloud),
        })
    }

    struct Server(FakeTransport);

    impl Transport for Server {
        fn post_json(
            &self,
            url: &str,
            headers: &[(&str, String)],
            body: &Value,
        ) -> Result<Value, AiError> {
            self.0.post_json(url, headers, body)
        }
    }

    fn reached(tutor: &OpenAiCompatible<Metered<Server>>) -> usize {
        tutor.transport.inner.0.requests.lock().unwrap().len()
    }

    #[test]
    fn over_the_limit_a_local_tutor_still_translates() {
        let b = backend("meant-local");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        b.set_cost_limit(Some(0), T0).unwrap();
        let tutor = metered(&b, false);
        assert!(drain(&b, round(&b, tutor.clone(), true)).is_none());
        assert_eq!(reached(&tutor), 1);
        assert_eq!(row(&b, PHRASE)["meaning"], "Zwei Bier");
    }

    #[test]
    fn over_the_limit_a_cloud_tutor_is_not_reached_and_the_note_says_why() {
        let b = backend("meant-cloud");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        b.set_cost_limit(Some(0), T0).unwrap();
        let tutor = metered(&b, true);
        let note = drain(&b, round(&b, tutor.clone(), true));
        assert!(note.expect("a note").contains("Kostenlimit"));
        assert_eq!(reached(&tutor), 0);
    }

    /// One request of a round on `b`, answered but not yet taken.
    fn answered(b: &Backend) -> PhraseAnswer {
        put(b, PHRASE, ItemKind::Pattern, 100);
        let mut round = round(b, Counting::new(Ok("x")), true);
        round.ask().unwrap().run()
    }

    #[test]
    fn an_answer_does_not_land_in_another_profile() {
        let a = backend("meant-from");
        let other = backend("meant-other");
        let answer = answered(&a);
        other.take_meaning(T0, answer);
        assert!(other.store.meanings().unwrap().is_empty());
        assert!(a.store.meanings().unwrap().is_empty());
    }

    #[test]
    fn an_answer_does_not_land_in_a_wiped_profile() {
        let mut b = backend("meant-wiped");
        let answer = answered(&b);
        b.wipe().unwrap();
        b.take_meaning(T0, answer);
        assert!(b.store.meanings().unwrap().is_empty());
    }

    #[test]
    fn an_answer_does_not_land_in_an_imported_profile() {
        let source = backend("meant-source");
        let export = source.dir.join("export.json");
        source.export_to(export.to_str().unwrap(), T0).unwrap();

        // The profile is emptied behind the round, so an import is taken.
        let b = backend("meant-into");
        let answer = answered(&b);
        let db = rusqlite::Connection::open(&b.path).unwrap();
        db.execute("DELETE FROM items", []).unwrap();
        b.import_from(export.to_str().unwrap()).unwrap();
        b.take_meaning(T0, answer);
        assert!(b.store.meanings().unwrap().is_empty());
    }

    #[test]
    fn a_new_round_waits_for_the_running_request() {
        let b = backend("meant-wait");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        let tutor = Counting::new(Ok("x"));
        let mut old = round(&b, tutor.clone(), true);
        let running = old.ask().unwrap();
        put(&b, "おはようございます", ItemKind::Phrase, 200);
        let mut new = round(&b, tutor, true);

        let (tx, rx) = std::sync::mpsc::channel();
        let waiting = std::thread::spawn(move || tx.send(new.ask().map(|a| a.text.clone())));
        let early = rx.recv_timeout(Duration::from_millis(200));
        assert!(
            early.is_err(),
            "asked beside the running request: {early:?}"
        );

        b.take_meaning(T0, running.run());
        let next = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(next.as_deref(), Some("おはようございます"));
        waiting.join().unwrap().unwrap();
    }

    #[test]
    fn a_stopped_round_sets_no_note_and_asks_no_more() {
        let b = backend("meant-stopped");
        put(&b, PHRASE, ItemKind::Pattern, 100);
        put(&b, "おはようございます", ItemKind::Phrase, 200);
        let down = Counting::new(Err(AiError::Network("x".into())));
        let mut round = round(&b, down, true);
        let ask = round.ask().unwrap();
        round.stopper().stop();
        let (taken, _) = b.take_meaning(T0, ask.run());
        assert!(
            !matches!(taken, Taken::Stopped(_)),
            "a note of a left round"
        );
        assert!(round.ask().is_none());
    }

    #[test]
    fn a_meaning_that_cannot_be_saved_says_not_written() {
        let b = backend("meant-unsaved");
        let answer = answered(&b);
        let db = rusqlite::Connection::open(&b.path).unwrap();
        db.execute_batch(
            "CREATE TRIGGER full BEFORE INSERT ON meanings BEGIN SELECT RAISE(ABORT, 'disk full'); END",
        )
        .unwrap();
        let (_, failed) = b.take_meaning(T0, answer);
        let words = failed.expect("a failure").to_string();
        assert!(words.contains("lesen oder schreiben"), "{words}");
    }

    #[test]
    fn the_tutor_is_built_only_for_waiting_phrases_and_once() {
        if std::env::var_os("KAIWA_PROVIDER").is_some() {
            return;
        }
        let b = backend("meant-order");
        b.store
            .update_profile(|p| p.tutor.provider = "anthropic".into())
            .unwrap();
        b.phrase_round(T0).unwrap();
        assert!(b.take_troubles().is_empty(), "built without a phrase");

        put(&b, PHRASE, ItemKind::Pattern, 100);
        b.phrase_round(T0).unwrap();
        assert_eq!(b.take_troubles().len(), 1);
    }
}
