//! Which tutor the profile talks to: the one set up, the recorded one of a demo build, or
//! none.

use std::sync::Arc;

use kaiwa_ai::ChatProvider;

#[cfg(any(test, feature = "demo"))]
use crate::recorded_tutor;
use crate::{Backend, Trouble};

impl Backend {
    /// The tutor of the profile (Q-15).
    pub fn tutor(&self) -> kaiwa_ai::Tutor {
        self.store.profile().map(|p| p.tutor).unwrap_or_default()
    }

    /// The tutor's settings as the providers read them, the environment on top (local test).
    pub fn tutor_env(&self) -> impl Fn(&str) -> Option<String> + use<> {
        let tutor = self.tutor();
        move |k: &str| tutor.lookup(|k| std::env::var(k).ok())(k)
    }

    /// Whether the settings or the environment name a tutor that can be built.
    pub(crate) fn tutor_set_up(&self) -> bool {
        kaiwa_ai::provider_from(&self.keys, self.meter.clone(), self.tutor_env())
            .is_ok_and(|p| p.is_some())
    }

    /// The tutor for a conversation in `scenario`: the one set up in the settings (or the
    /// environment). Without one, a demo build replays the recorded answers (`true`); any other
    /// build says that no tutor is set up.
    pub fn provider(&self, scenario: &str) -> (Arc<dyn ChatProvider>, bool) {
        self.ready_tutor(scenario)
            .unwrap_or_else(|| (Arc::new(kaiwa_ai::NoTutor), false))
    }

    /// [`Backend::provider`], or `None` when there is nothing to ask.
    pub(crate) fn ready_tutor(&self, scenario: &str) -> Option<(Arc<dyn ChatProvider>, bool)> {
        match kaiwa_ai::provider_from(&self.keys, self.meter.clone(), self.tutor_env()) {
            Ok(Some(p)) => return Some((p, false)),
            Ok(None) => {}
            Err(e) => {
                eprintln!("kaiwa: {e}");
                self.trouble(Trouble::TutorUnready(e));
            }
        }
        #[cfg(any(test, feature = "demo"))]
        {
            Some((Arc::new(recorded_tutor(scenario)), true))
        }
        #[cfg(not(any(test, feature = "demo")))]
        {
            let _ = scenario;
            None
        }
    }
}
