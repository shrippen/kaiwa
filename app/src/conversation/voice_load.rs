//! Loading the voice for a talk.

use cxx_qt::{CxxQtThread, CxxQtType};
use cxx_qt_lib::QString;
use kaiwa_backend::Lang;
use kaiwa_backend::voice::{self, Owed, Speaker};

use super::qobject;

/// Loads Kokoro and opens the speaker, then says the opening line.
pub(super) fn load_voice(thread: &CxxQtThread<qobject::Conversation>, name: &str, lang: Lang) {
    let loaded = Speaker::load(name);
    let _ = thread.queue(move |mut q| {
        q.as_mut().set_speech_ready(true);
        let speaker = match loaded {
            Ok(speaker) => speaker,
            Err(e) => {
                let text = voice::voice_text(&e, lang);
                q.as_mut().set_voice_note(QString::from(&text));
                q.as_mut().rust_mut().debt.forgive();
                // Without a voice nothing is spoken: hands-free listens right away, in a new
                // talk, one continued and when the models are back after the idle time.
                q.as_mut().listen_again();
                return;
            }
        };
        q.as_mut().rust_mut().speaker = Some(speaker);
        q.as_mut().set_voice(QString::from("Übergangsstimme"));
        q.as_mut().set_voice_note(QString::default());
        let (lines, busy) = (q.log.len(), *q.busy());
        let on = if *q.voice_on() {
            voice::Voice::Ready
        } else {
            voice::Voice::Off
        };
        match q.as_mut().rust_mut().debt.voice_ready(lines, busy, on) {
            // The reply came before the voice did; no listening aid, no response time.
            Owed::Reply(markup) => q.speak(&markup),
            Owed::Opening => {
                let opening = q.log.opening().to_string();
                q.speak(&opening);
            }
            // A talk continued, or the models back after the idle time: hands-free
            // listens without waiting for a click.
            Owed::Nothing => q.listen_again(),
        }
    });
}
