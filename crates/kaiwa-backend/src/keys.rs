//! The names of the settings, as the front ends pass them. One list: the setting commands,
//! the journal and the per-device rule all read it, so a name exists once.

use kaiwa_store::Profile;

/// Declares [`Key`] with the text each name has at the API.
macro_rules! keys {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// One known setting.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Key {
            $($variant),+
        }

        impl Key {
            /// Every setting, for the tests that go through them all.
            #[cfg(test)]
            pub(crate) const ALL: &[Self] = &[$(Self::$variant),+];

            /// The key for `name`; `None` when no setting has that name.
            pub(crate) fn parse(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant),)+
                    _ => None,
                }
            }

            /// The name the settings and the journal use.
            pub(crate) fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }
        }
    };
}

keys! {
    Goal => "goal",
    Gamification => "gamification",
    Feedback => "feedback",
    Script => "script",
    EndPause => "endPause",
    Style => "style",
    UiLang => "uiLang",
    Reminder => "reminder",
    UnloadAfter => "unloadAfter",
    CostLimit => "costLimit",
    MoraHints => "moraHints",
    HandsFree => "handsFree",
    TextScale => "textScale",
    KeepRecordings => "keepRecordings",
    Name => "name",
    TutorProvider => "tutorProvider",
    TutorModel => "tutorModel",
    TutorBase => "tutorBase",
    Microphone => "microphone",
    SyncFolder => "syncFolder",
    SyncUrl => "syncUrl",
    SyncUser => "syncUser",
    WeekHidden => "weekHidden",
    SurpriseUsed => "surpriseUsed",
}

/// Takes one part of the device's own profile into another.
type Keep = fn(&mut Profile, &Profile);

/// What belongs to this device, not to the profile: the settings that set a part, and how a
/// fold keeps it. These settings are applied live, never journaled, so a second device keeps
/// its own tutor and microphone. The owner decided the list on 17.11.2026 (ADR-010): tutor,
/// microphone, unload time, hands-free, louder and clear. The place to sync with is the
/// device's too: a folder path names a place on one computer.
const DEVICE: &[(&[Key], Keep)] = &[
    (
        &[Key::TutorProvider, Key::TutorModel, Key::TutorBase],
        |p, d| p.tutor = d.tutor.clone(),
    ),
    (&[Key::Microphone], |p, d| {
        p.microphone = d.microphone.clone()
    }),
    (&[Key::UnloadAfter], |p, d| {
        p.unload_after_min = d.unload_after_min
    }),
    (&[Key::HandsFree], |p, d| p.hands_free = d.hands_free),
    (&[Key::SyncFolder, Key::SyncUrl, Key::SyncUser], |p, d| {
        p.sync = d.sync.clone()
    }),
    // Louder and clear: set by `set_sound`, not as a setting, and not journaled either.
    (&[], |p, d| (p.louder, p.clear) = (d.louder, d.clear)),
];

impl Key {
    /// Whether the setting is this device's own.
    pub(crate) fn per_device(self) -> bool {
        DEVICE.iter().any(|(keys, _)| keys.contains(&self))
    }
}

/// Puts this device's own settings from `device` into `profile`: after a fold, which only
/// knows the profile's.
pub(crate) fn keep_device(profile: &mut Profile, device: &Profile) {
    for (_, keep) in DEVICE {
        keep(profile, device);
    }
}
