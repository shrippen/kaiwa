//! "Deine Wörter" (/LF611/) as a QObject for QML: the rows of a search and the round of exactly
//! those words. What is firm, what matches and what the round holds is the backend's
//! (`kaiwa_backend::wordlist`); this object passes the filter and the search on.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// The last `find`: {"filters": [...], "rows": [{"text", "markup", "meaning", "sure",
        /// "lastSure"}]}.
        #[qproperty(QString, list)]
        /// Why the words could not be read, in words; empty when they could.
        #[qproperty(QString, error)]
        /// Why the tutor translates no more phrases this showing, in words; empty when it does.
        #[qproperty(QString, note)]
        type Wordbook = super::WordbookRust;

        /// Searches the learner's words: `filter` is "all", "unsure" or "sure"; the rows land
        /// in `list`.
        #[qinvokable]
        fn find(self: Pin<&mut Wordbook>, filter: &QString, query: &QString);

        /// A review round of exactly the words that filter and search show; returns how many,
        /// none starts nothing.
        #[qinvokable]
        #[cxx_name = "reviewThese"]
        fn review_these(self: Pin<&mut Wordbook>, filter: &QString, query: &QString) -> i32;

        /// Has the tutor translate the phrases the list shows without a meaning, one at a
        /// time; each one refreshes `list` (/LF611/).
        #[qinvokable]
        #[cxx_name = "explainPhrases"]
        fn explain_phrases(self: Pin<&mut Wordbook>);

        /// Leaving the tab: no further request.
        #[qinvokable]
        fn stop(self: Pin<&mut Wordbook>);
    }

    impl cxx_qt::Threading for Wordbook {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use kaiwa_backend::meanings::{PhraseAnswer, Stopper, Taken};
use kaiwa_backend::{now, wordlist, words};

use crate::state::state;

#[derive(Default)]
pub struct WordbookRust {
    list: QString,
    error: QString,
    note: QString,
    /// The last `find`, to show the list again when a meaning arrives.
    shown: (String, String),
    /// The round of phrases under way.
    round: Stopper,
}

impl qobject::Wordbook {
    fn find(mut self: Pin<&mut Self>, filter: &QString, query: &QString) {
        self.as_mut().rust_mut().shown = (filter.to_string(), query.to_string());
        self.show();
    }

    /// Reads the list for the last filter and search.
    fn show(mut self: Pin<&mut Self>) {
        let (filter, query) = self.shown.clone();
        let rows = wordlist::words(&state(), now(), &filter, &query);
        match rows {
            Ok(v) => {
                self.as_mut().set_list(QString::from(&v.to_string()));
                self.as_mut().set_error(QString::default());
            }
            Err(e) => {
                self.as_mut().set_list(QString::default());
                self.say(&e);
            }
        }
    }

    fn review_these(mut self: Pin<&mut Self>, filter: &QString, query: &QString) -> i32 {
        let started = state().review_these(now(), &filter.to_string(), &query.to_string());
        match started {
            Ok(n) => n as i32,
            Err(e) => {
                self.as_mut().say(&e);
                0
            }
        }
    }

    fn explain_phrases(mut self: Pin<&mut Self>) {
        self.as_mut().stop();
        self.as_mut().set_note(QString::default());
        let round = state().phrase_round(now());
        let mut round = match round {
            Ok(r) => r,
            Err(e) => {
                self.say(&e);
                return;
            }
        };
        if round.waiting() == 0 {
            return;
        }

        self.as_mut().rust_mut().round = round.stopper();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            // Asked without any lock; `ask` waits until the last answer is taken.
            while let Some(ask) = round.ask() {
                let answer = ask.run();
                if thread.queue(move |q| q.took(answer)).is_err() {
                    return;
                }
            }
        });
    }

    /// Keeps an answer and shows it.
    fn took(mut self: Pin<&mut Self>, answer: PhraseAnswer) {
        // Own statement: the state guard must not live through the calls below.
        let (taken, failed) = state().take_meaning(now(), answer);
        match taken {
            Taken::Kept => self.as_mut().show(),
            Taken::Skipped => {}
            Taken::Stopped(note) => self.as_mut().set_note(QString::from(&note)),
        }

        // After `show`, which clears the callout.
        if let Some(e) = failed {
            self.set_error(QString::from(&e));
        }
    }

    fn stop(self: Pin<&mut Self>) {
        self.round.stop();
    }

    fn say(mut self: Pin<&mut Self>, e: &anyhow::Error) {
        // Own statement: the state guard must not live through the call.
        let lang = state().profile().map(|p| p.ui_lang).unwrap_or_default();
        self.as_mut()
            .set_error(QString::from(&words::unloaded(e, lang)));
    }
}
