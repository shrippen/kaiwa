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
    }
}

use core::pin::Pin;

use cxx_qt_lib::QString;
use kaiwa_backend::{now, wordlist, words};

use crate::state::state;

#[derive(Default)]
pub struct WordbookRust {
    list: QString,
    error: QString,
}

impl qobject::Wordbook {
    fn find(mut self: Pin<&mut Self>, filter: &QString, query: &QString) {
        let rows = wordlist::words(&state(), now(), &filter.to_string(), &query.to_string());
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

    fn say(mut self: Pin<&mut Self>, e: &anyhow::Error) {
        // Own statement: the state guard must not live through the call.
        let lang = state().profile().map(|p| p.ui_lang).unwrap_or_default();
        self.as_mut()
            .set_error(QString::from(&words::unloaded(e, lang)));
    }
}
