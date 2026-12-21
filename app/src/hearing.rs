//! The listening button of the start page's sentence and character cards (/LF607/): says one
//! line of furigana markup with a character's voice. It loads the voice on the first click
//! and lets it go again with `release` (the conversation has its own).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// A line is being made or played.
        #[qproperty(bool, playing)]
        /// Why nothing was heard, in words; empty when it played.
        #[qproperty(QString, note)]
        type Hearing = super::HearingRust;

        /// Says `markup` (furigana markup) with the voice named `voice`; a click while a line
        /// plays stops it.
        #[qinvokable]
        fn say(self: Pin<&mut Hearing>, markup: &QString, voice: &QString);

        /// Stops and lets the voice go (a talk starts; it loads its own).
        #[qinvokable]
        fn release(self: Pin<&mut Hearing>);
    }

    impl cxx_qt::Threading for Hearing {}
}

use core::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use kaiwa_backend::voice::{self, Enhance, Line, Pace, Said, Speaker};

use crate::state::state;

#[derive(Default)]
pub struct HearingRust {
    playing: bool,
    note: QString,
    speaker: Option<Speaker>,
    /// A voice is loading; the line waits for it.
    loading: bool,
    waiting: Option<Line>,
    /// Counts the lines; a line stops when it is no longer the latest.
    utterance: Arc<AtomicU64>,
    said: Said,
}

impl qobject::Hearing {
    fn say(mut self: Pin<&mut Self>, markup: &QString, voice: &QString) {
        // A second click on a line that plays stops it.
        if *self.playing() {
            self.as_mut().release();
            return;
        }
        let (louder, clear) = state()
            .profile()
            .map_or((false, false), |p| (p.louder, p.clear));
        let line = Line {
            markup: markup.to_string(),
            voice: voice.to_string(),
            speed: voice::pace(None, Pace::Normal),
            enhance: Enhance { louder, clear },
        };
        self.as_mut().set_playing(true);
        self.as_mut().set_note(QString::default());
        if let Some(speaker) = self.speaker.clone() {
            self.play(speaker, line);
            return;
        }
        self.as_mut().rust_mut().waiting = Some(line);
        if self.loading {
            return;
        }
        self.as_mut().rust_mut().loading = true;
        let (name, thread) = (voice.to_string(), self.qt_thread());
        std::thread::spawn(move || load(&thread, &name));
    }

    fn release(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        rust.utterance.fetch_add(1, Ordering::SeqCst);
        if let Some(speaker) = rust.speaker.take() {
            speaker.silence();
        }
        rust.waiting = None;
        rust.said.clear();
        self.as_mut().set_playing(false);
    }

    fn play(self: Pin<&mut Self>, speaker: Speaker, line: Line) {
        let id = self.utterance.fetch_add(1, Ordering::SeqCst) + 1;
        let current = self.utterance.clone();
        let said = self.said.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let still = || current.load(Ordering::SeqCst) == id;
            let failed = speaker.say(&said, &line, &still, &mut || {});
            let _ = thread.queue(move |mut q| {
                if q.utterance.load(Ordering::SeqCst) != id {
                    return;
                }
                let lang = state()
                    .profile()
                    .map_or(kaiwa_backend::Lang::De, |p| p.ui_lang);
                let note = failed.map(|e| voice::voice_text(&e, lang));
                q.as_mut()
                    .set_note(QString::from(&note.unwrap_or_default()));
                q.as_mut().set_playing(false);
            });
        });
    }
}

/// Loads Kokoro off the GUI thread, then plays the line that waits.
fn load(thread: &CxxQtThread<qobject::Hearing>, name: &str) {
    let loaded = Speaker::load(name);
    let _ = thread.queue(move |mut q| {
        q.as_mut().rust_mut().loading = false;
        let speaker = match loaded {
            Ok(speaker) => speaker,
            Err(e) => {
                let lang = state()
                    .profile()
                    .map_or(kaiwa_backend::Lang::De, |p| p.ui_lang);
                q.as_mut()
                    .set_note(QString::from(&voice::voice_text(&e, lang)));
                q.as_mut().rust_mut().waiting = None;
                q.as_mut().set_playing(false);
                return;
            }
        };
        q.as_mut().rust_mut().speaker = Some(speaker.clone());
        match q.as_mut().rust_mut().waiting.take() {
            Some(line) => q.play(speaker, line),
            None => q.as_mut().set_playing(false),
        }
    });
}
