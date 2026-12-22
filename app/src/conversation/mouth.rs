//! The character's mouth as the page gets it (/LF118/).

use core::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use kaiwa_backend::voice::{Mouth, Speaker};
use serde_json::json;

use super::qobject;

impl qobject::Conversation {
    /// The mouth now; closed between the sentences, "" once the character is done.
    pub(super) fn poll_mouth(mut self: Pin<&mut Self>) {
        if !self.speaking() {
            self.as_mut().set_mouth(QString::default());
            return;
        }
        let heard = self.rust().speaker.as_ref().and_then(Speaker::mouth);
        let m = heard.unwrap_or(Mouth::SILENT);
        let view = json!({ "amp": m.amp, "open": m.open, "wide": m.wide, "round": m.round });
        self.as_mut().set_mouth(QString::from(&view.to_string()));
    }
}
