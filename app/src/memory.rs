//! What the characters remember (/LF123/) for the settings tile: the list as JSON and the
//! deletions. Its own object, so the page asks for it when the tile shows; what it holds is
//! the backend's (`kaiwa_backend::memory`), the profile's journal keeps every deletion.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// {"total", "characters": [{"character", "name", "keywords": [{"keyword", "reading",
        /// "date"}]}]}; empty until `reload`.
        #[qproperty(QString, view)]
        /// Why the list or a deletion failed, in words; empty when it went well.
        #[qproperty(QString, error)]
        type CharacterMemory = super::CharacterMemoryRust;

        /// Reads the list again from the profile.
        #[qinvokable]
        fn reload(self: Pin<&mut CharacterMemory>);

        /// Deletes one keyword of a character.
        #[qinvokable]
        fn forget(self: Pin<&mut CharacterMemory>, character: &QString, keyword: &QString);

        /// Deletes everything the characters remember.
        #[qinvokable]
        #[cxx_name = "forgetAll"]
        fn forget_all(self: Pin<&mut CharacterMemory>);
    }
}

use core::pin::Pin;

use cxx_qt_lib::QString;
use kaiwa_backend::Lang;
use kaiwa_backend::journal::JournalError;
use kaiwa_backend::{memory, words};

use crate::state::{now, state};

#[derive(Default)]
pub struct CharacterMemoryRust {
    view: QString,
    error: QString,
}

fn lang() -> Lang {
    state().profile().map(|p| p.ui_lang).unwrap_or_default()
}

impl qobject::CharacterMemory {
    fn reload(mut self: Pin<&mut Self>) {
        let lang = lang();
        let view = memory::view(&state(), lang);
        match view {
            Ok(v) => {
                self.as_mut().set_view(QString::from(&v.to_string()));
                self.as_mut().set_error(QString::default());
            }
            Err(e) => {
                let msg = words::unloaded(&e, lang);
                self.as_mut().set_error(QString::from(&msg));
            }
        }
    }

    fn forget(self: Pin<&mut Self>, character: &QString, keyword: &QString) {
        let (character, keyword) = (character.to_string(), keyword.to_string());
        let done = state().forget(&character, Some(&keyword), now());
        self.forgotten(done);
    }

    fn forget_all(self: Pin<&mut Self>) {
        let done = state().forget_all(now());
        self.forgotten(done);
    }

    /// What a deletion came to: said when it failed; the tile shows what is left.
    fn forgotten(mut self: Pin<&mut Self>, done: Result<(), JournalError>) {
        let lang = lang();
        let msg = match done {
            Ok(()) => String::new(),
            Err(JournalError::NotSaved(e)) => words::unreadable(&e, lang),
            Err(JournalError::NotApplied(e)) => words::unapplied(&e, lang),
            Err(JournalError::Spare) => words::spare(lang).to_string(),
        };
        self.as_mut().reload();
        if !msg.is_empty() {
            self.as_mut().set_error(QString::from(&msg));
        }
    }
}
