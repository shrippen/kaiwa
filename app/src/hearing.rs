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

        /// Called every minute: lets the voice go after the idle time of the profile.
        #[qinvokable]
        fn idle(self: Pin<&mut Hearing>);
    }

    impl cxx_qt::Threading for Hearing {}
}

use core::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use kaiwa_backend::voice::{self, Enhance, Line, Pace, Said, Speaker};

use crate::state::state;
use crate::util::idle_long;

#[derive(Default)]
pub struct HearingRust {
    playing: bool,
    note: QString,
    voice: Slot<Speaker>,
    /// The last `say`; the voice goes after the idle time of the profile (/LL012/).
    last_use: Option<Instant>,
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
        self.as_mut().rust_mut().last_use = Some(Instant::now());
        if let Some(speaker) = self.voice.held.clone() {
            self.play(speaker, line);
            return;
        }
        self.as_mut().rust_mut().waiting = Some(line);
        self.start_load(&voice.to_string());
    }

    /// Loads the voice unless a load runs already.
    fn start_load(mut self: Pin<&mut Self>, name: &str) {
        if self.voice.loading {
            return;
        }
        let began = self.as_mut().rust_mut().voice.begin();
        let (name, thread) = (name.to_string(), self.qt_thread());
        std::thread::spawn(move || load(&thread, &name, began));
    }

    /// Called every minute: lets the voice go after the idle time of the profile.
    fn idle(self: Pin<&mut Self>) {
        let minutes = state().profile().ok().and_then(|p| p.unload_after_min);
        let quiet = !*self.playing() && !self.voice.loading;
        if quiet && self.voice.held.is_some() && idle_long(self.last_use, minutes) {
            self.release();
        }
    }

    fn release(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        rust.utterance.fetch_add(1, Ordering::SeqCst);
        if let Some(speaker) = rust.voice.release() {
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
fn load(thread: &CxxQtThread<qobject::Hearing>, name: &str, began: u64) {
    let loaded = Speaker::load(name);
    let _ = thread.queue(move |mut q| {
        let speaker = match loaded {
            Ok(speaker) => speaker,
            Err(e) => {
                q.as_mut().rust_mut().voice.loading = false;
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
        // A release (a talk started) during the load: the voice goes, a click since loads again.
        if q.as_mut().rust_mut().voice.land(began, speaker.clone()) == Landed::Stale {
            let name = q
                .as_mut()
                .rust_mut()
                .waiting
                .as_ref()
                .map(|l| l.voice.clone());
            if let Some(name) = name {
                q.as_mut().start_load(&name);
            }
            return;
        }
        match q.as_mut().rust_mut().waiting.take() {
            Some(line) => q.play(speaker, line),
            None => q.as_mut().set_playing(false),
        }
    });
}

/// What the voice slot does with a load that comes back (/LF510/).
#[derive(Debug, PartialEq)]
enum Landed {
    Kept,
    /// `release` came while it loaded: the voice is dropped.
    Stale,
}

/// The voice of the cards: held after a load, never kept past a `release`, also not one that
/// was still loading when it came.
struct Slot<T> {
    held: Option<T>,
    loading: bool,
    /// Counts the releases; a load that began before the latest is stale.
    epoch: u64,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self {
            held: None,
            loading: false,
            epoch: 0,
        }
    }
}

impl<T> Slot<T> {
    /// A load starts; the number goes with it to `land`.
    fn begin(&mut self) -> u64 {
        self.loading = true;
        self.epoch
    }

    fn land(&mut self, began: u64, voice: T) -> Landed {
        self.loading = false;
        if began != self.epoch {
            return Landed::Stale;
        }
        self.held = Some(voice);
        Landed::Kept
    }

    fn release(&mut self) -> Option<T> {
        self.epoch += 1;
        self.held.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{Landed, Slot};

    #[test]
    fn a_load_that_lands_after_release_is_dropped() {
        let mut slot = Slot::default();
        let began = slot.begin();
        slot.release();
        assert_eq!(slot.land(began, 1), Landed::Stale);
        assert!(slot.held.is_none());
        assert!(!slot.loading);
    }

    #[test]
    fn a_load_without_release_is_kept() {
        let mut slot = Slot::default();
        let began = slot.begin();
        assert_eq!(slot.land(began, 1), Landed::Kept);
        assert_eq!(slot.release(), Some(1));
        assert!(slot.held.is_none());
    }
}
