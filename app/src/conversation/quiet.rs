//! The end of the character's speaking: cut short, or followed by what waited for it.

use core::pin::Pin;
use std::sync::atomic::Ordering;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use super::{READY, SPEAKING, qobject};

impl qobject::Conversation {
    pub(super) fn interrupt(mut self: Pin<&mut Self>) {
        let id = self.utterance.fetch_add(1, Ordering::SeqCst) + 1;
        self.quiet.store(id, Ordering::SeqCst);
        self.as_mut().rust_mut().farewell = None;
        if let Some(speaker) = &self.speaker {
            speaker.silence();
        }
        self.as_mut().poll_mouth();
        if *self.talk_state() == SPEAKING {
            self.as_mut().set_talk_state(READY);
        }
    }

    /// Whether the character is speaking or about to (a sentence being made).
    pub(super) fn speaking(&self) -> bool {
        self.utterance.load(Ordering::SeqCst) != self.quiet.load(Ordering::SeqCst)
    }

    /// The goodbye never cuts the last reply off: while the character speaks it waits.
    pub(super) fn say_farewell(mut self: Pin<&mut Self>, markup: &QString) {
        let markup = markup.to_string();
        if self.speaking() {
            self.as_mut().rust_mut().farewell = Some(markup);
            return;
        }
        self.speak(&markup);
    }

    /// The character is done: the goodbye if it waits, else the microphone again.
    pub(super) fn after_speaking(mut self: Pin<&mut Self>) {
        let waiting = self.as_mut().rust_mut().farewell.take();
        match waiting {
            Some(markup) => self.speak(&markup),
            None => self.listen_again(),
        }
    }
}
