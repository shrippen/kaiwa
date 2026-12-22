//! What the app and, with M4 before 1.0, the service `kaiwad` share (ADR-008): the profile (store), the curriculum,
//! the scenarios, the tutor and the content of every view as JSON.
//!
//! - The profile file is the current one in `$KAIWA_DATA` (see `kaiwa_store::profiles_dir` and
//!   [`profiles`]), or `KAIWA_PROFILE`.
//! - With the build feature `demo` (off by default, never in a package): `KAIWA_DEMO=1` uses a
//!   fresh profile in a temporary directory, filled with two weeks of history, for screenshots
//!   (`KAIWA_LANG=en` for the English UI), and without a tutor the recorded answers stand in.
//!   Without the feature there is neither, and a missing tutor says so ([`kaiwa_ai::NoTutor`]).
//! - `KAIWA_NOW=<unix>:<offset minutes>` fixes the clock (screenshots); otherwise it is the
//!   system time in the local time zone.

pub mod cost;
pub mod daily;
#[cfg(any(test, feature = "demo"))]
mod demo;
#[cfg(feature = "speech")]
pub mod ears;
pub mod face;
pub mod flow;
pub mod journal;
mod keys;
mod lastweek;
pub mod latency;
pub mod log;
pub mod lookup;
pub mod meanings;
pub mod memory;
pub mod merge;
mod mistakes;
#[cfg(feature = "speech")]
pub mod models;
mod path;
pub mod pause;
pub mod placing;
pub mod profiles;
pub mod recordings;
pub mod reminder;
mod review;
mod round;
#[cfg(feature = "sim")]
pub mod seed;
pub mod settings;
pub mod short;
pub mod skips;
pub mod summary;
mod surprise;
pub mod sync;
pub mod sync_view;
pub mod transfer;
mod trouble;
pub use trouble::Trouble;
pub mod views;
pub mod voice;
mod week;
pub mod wordlist;
pub mod words;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kaiwa_ai::ChatProvider;
#[cfg(any(test, feature = "demo"))]
use kaiwa_ai::mock::MockProvider;

pub use kaiwa_core::Lang;
use kaiwa_core::Scenario;
use kaiwa_core::clock::Moment;
use kaiwa_core::curriculum::Curriculum;
use kaiwa_store::Store;
pub use kaiwa_store::{Profile, Recorded};

/// The level files of the curriculum (ADR-009), joined by [`Curriculum::from_files`].
const CURRICULUM: &[&str] = &[
    include_str!("../../../data/curriculum/n5.json"),
    include_str!("../../../data/curriculum/n4.json"),
];
/// The grammar catalogue (ADR-009): explanations for the grammar view of a conversation.
const GRAMMAR: &[&str] = &[
    include_str!("../../../data/grammar/n5.json"),
    include_str!("../../../data/grammar/n4.json"),
];
const SCENARIOS: &[&str] = &[
    include_str!("../../../data/scenarios/n5-01-aisatsu.json"),
    include_str!("../../../data/scenarios/n5-02-jikoshoukai.json"),
    include_str!("../../../data/scenarios/n5-04-konbini.json"),
    include_str!("../../../data/scenarios/n5-05-kafe.json"),
    include_str!("../../../data/scenarios/n5-06-eki.json"),
    include_str!("../../../data/scenarios/n5-07-michi.json"),
    include_str!("../../../data/scenarios/n5-09-tomodachi.json"),
    include_str!("../../../data/scenarios/n5-10-yotei.json"),
    include_str!("../../../data/scenarios/n5-12-resutoran.json"),
    include_str!("../../../data/scenarios/n5-13-kaimono.json"),
    include_str!("../../../data/scenarios/n5-14-kazoku.json"),
    include_str!("../../../data/scenarios/n5-16-kinou.json"),
    include_str!("../../../data/scenarios/n5-03-jugyou.json"),
    include_str!("../../../data/scenarios/n5-11-ichinichi.json"),
    include_str!("../../../data/scenarios/n5-15-sumai.json"),
    include_str!("../../../data/scenarios/n5-08-onsen.json"),
    include_str!("../../../data/scenarios/n4-01-keiken.json"),
    include_str!("../../../data/scenarios/n4-02-byouin.json"),
    include_str!("../../../data/scenarios/n4-02-kaze.json"),
    include_str!("../../../data/scenarios/n4-03-fudousan.json"),
    include_str!("../../../data/scenarios/n4-04-omiyage.json"),
    include_str!("../../../data/scenarios/n4-04-tanjoubi.json"),
    include_str!("../../../data/scenarios/n4-05-mokuhyou.json"),
    include_str!("../../../data/scenarios/n4-05-natsuyasumi.json"),
    include_str!("../../../data/scenarios/n4-07-ryokan.json"),
    include_str!("../../../data/scenarios/n4-07-soudan.json"),
    include_str!("../../../data/scenarios/n4-06-baito.json"),
    include_str!("../../../data/scenarios/n4-08-tenki.json"),
    include_str!("../../../data/scenarios/n4-08-uwasa.json"),
    include_str!("../../../data/scenarios/n4-10-hoteru.json"),
    include_str!("../../../data/scenarios/n4-10-wasuremono.json"),
    include_str!("../../../data/scenarios/n4-11-tonari.json"),
    include_str!("../../../data/scenarios/n4-13-denwa.json"),
    include_str!("../../../data/scenarios/n4-13-uketsuke.json"),
    include_str!("../../../data/scenarios/n4-14-guchi.json"),
    include_str!("../../../data/scenarios/n4-09-kisetsu.json"),
    include_str!("../../../data/scenarios/n4-09-matsuri.json"),
    include_str!("../../../data/scenarios/n4-12-henpin.json"),
    // Free talk on a topic, outside the path (/LF116/).
    include_str!("../../../data/scenarios/frei-shumi.json"),
    include_str!("../../../data/scenarios/frei-tabemono.json"),
    include_str!("../../../data/scenarios/frei-ryokou.json"),
    include_str!("../../../data/scenarios/frei-mainichi.json"),
];

/// What the recorded tutor says to a sentence it has no answer for.
#[cfg(any(test, feature = "demo"))]
const RECORDED_FALLBACK: &str = "すみません、もう一度お願いします。";

/// The recorded translations of the word list's phrases (/LF611/), by phrase and language.
#[cfg(any(test, feature = "demo"))]
const PHRASES: &str = include_str!("../../../qa/fixtures/phrases.json");

#[cfg(any(test, feature = "demo"))]
const FIXTURES: &[(&str, &str)] = &[
    (
        "n5-01-aisatsu",
        include_str!("../../../qa/fixtures/n5-01-aisatsu.json"),
    ),
    (
        "n5-02-jikoshoukai",
        include_str!("../../../qa/fixtures/n5-02-jikoshoukai.json"),
    ),
    (
        "n5-04-konbini",
        include_str!("../../../qa/fixtures/n5-04-konbini.json"),
    ),
    (
        "n5-05-kafe",
        include_str!("../../../qa/fixtures/n5-05-kafe.json"),
    ),
    (
        "n5-06-eki",
        include_str!("../../../qa/fixtures/n5-06-eki.json"),
    ),
    (
        "n5-07-michi",
        include_str!("../../../qa/fixtures/n5-07-michi.json"),
    ),
    (
        "n5-09-tomodachi",
        include_str!("../../../qa/fixtures/n5-09-tomodachi.json"),
    ),
    (
        "n5-10-yotei",
        include_str!("../../../qa/fixtures/n5-10-yotei.json"),
    ),
    (
        "n5-12-resutoran",
        include_str!("../../../qa/fixtures/n5-12-resutoran.json"),
    ),
    (
        "n5-13-kaimono",
        include_str!("../../../qa/fixtures/n5-13-kaimono.json"),
    ),
    (
        "n5-14-kazoku",
        include_str!("../../../qa/fixtures/n5-14-kazoku.json"),
    ),
    (
        "n5-16-kinou",
        include_str!("../../../qa/fixtures/n5-16-kinou.json"),
    ),
    (
        "n5-03-jugyou",
        include_str!("../../../qa/fixtures/n5-03-jugyou.json"),
    ),
    (
        "n5-11-ichinichi",
        include_str!("../../../qa/fixtures/n5-11-ichinichi.json"),
    ),
    (
        "n5-15-sumai",
        include_str!("../../../qa/fixtures/n5-15-sumai.json"),
    ),
    (
        "n5-08-onsen",
        include_str!("../../../qa/fixtures/n5-08-onsen.json"),
    ),
    (
        "n4-01-keiken",
        include_str!("../../../qa/fixtures/n4-01-keiken.json"),
    ),
    (
        "n4-02-byouin",
        include_str!("../../../qa/fixtures/n4-02-byouin.json"),
    ),
    (
        "n4-02-kaze",
        include_str!("../../../qa/fixtures/n4-02-kaze.json"),
    ),
    (
        "n4-03-fudousan",
        include_str!("../../../qa/fixtures/n4-03-fudousan.json"),
    ),
    (
        "n4-04-omiyage",
        include_str!("../../../qa/fixtures/n4-04-omiyage.json"),
    ),
    (
        "n4-04-tanjoubi",
        include_str!("../../../qa/fixtures/n4-04-tanjoubi.json"),
    ),
    (
        "n4-05-mokuhyou",
        include_str!("../../../qa/fixtures/n4-05-mokuhyou.json"),
    ),
    (
        "n4-05-natsuyasumi",
        include_str!("../../../qa/fixtures/n4-05-natsuyasumi.json"),
    ),
    (
        "n4-07-ryokan",
        include_str!("../../../qa/fixtures/n4-07-ryokan.json"),
    ),
    (
        "n4-07-soudan",
        include_str!("../../../qa/fixtures/n4-07-soudan.json"),
    ),
    (
        "n4-06-baito",
        include_str!("../../../qa/fixtures/n4-06-baito.json"),
    ),
    (
        "n4-08-tenki",
        include_str!("../../../qa/fixtures/n4-08-tenki.json"),
    ),
    (
        "n4-08-uwasa",
        include_str!("../../../qa/fixtures/n4-08-uwasa.json"),
    ),
    (
        "n4-10-hoteru",
        include_str!("../../../qa/fixtures/n4-10-hoteru.json"),
    ),
    (
        "n4-10-wasuremono",
        include_str!("../../../qa/fixtures/n4-10-wasuremono.json"),
    ),
    (
        "n4-11-tonari",
        include_str!("../../../qa/fixtures/n4-11-tonari.json"),
    ),
    (
        "n4-13-denwa",
        include_str!("../../../qa/fixtures/n4-13-denwa.json"),
    ),
    (
        "n4-13-uketsuke",
        include_str!("../../../qa/fixtures/n4-13-uketsuke.json"),
    ),
    (
        "n4-14-guchi",
        include_str!("../../../qa/fixtures/n4-14-guchi.json"),
    ),
    (
        "n4-09-kisetsu",
        include_str!("../../../qa/fixtures/n4-09-kisetsu.json"),
    ),
    (
        "n4-09-matsuri",
        include_str!("../../../qa/fixtures/n4-09-matsuri.json"),
    ),
    (
        "n4-12-henpin",
        include_str!("../../../qa/fixtures/n4-12-henpin.json"),
    ),
];

/// The recorded answers of a scenario (demo mode without a provider).
#[cfg(any(test, feature = "demo"))]
pub fn fixtures(scenario: &str) -> Option<&'static str> {
    FIXTURES
        .iter()
        .find(|(id, _)| *id == scenario)
        .map(|(_, f)| *f)
}

/// The tutor that replays the recorded answers of `scenario`, with the fallback reply; one
/// without recordings answers the fallback only. The demo's tutor and `kaiwa-sim` both use it.
#[cfg(any(test, feature = "demo"))]
pub fn recorded_tutor(scenario: &str) -> MockProvider {
    fixtures(scenario)
        .and_then(|f| MockProvider::from_json(f).ok())
        .unwrap_or_default()
        .with_phrases(PHRASES)
        .expect("qa/fixtures/phrases.json is valid")
        .with_fallback(RECORDED_FALLBACK)
}

/// The scenario `id` as the backend ships it, without a profile.
#[cfg(any(test, feature = "demo"))]
pub fn bundled_scenario(id: &str) -> Option<Scenario> {
    SCENARIOS
        .iter()
        .filter_map(|j| Scenario::from_json(j).ok())
        .find(|s| s.id == id)
}

/// The JLPT level of the unit of scenario `id` as the backend ships it, without a profile.
#[cfg(any(test, feature = "demo"))]
pub fn bundled_unit_jlpt(id: &str) -> Option<String> {
    let curriculum = Curriculum::from_files(CURRICULUM).ok()?;
    curriculum.unit_of(id)?.jlpt().map(str::to_string)
}

/// The profile with the curriculum and the scenarios: what the app and `kaiwad` work on.
pub struct Backend {
    pub(crate) store: Store,
    path: PathBuf,
    curriculum: Curriculum,
    pub grammar: kaiwa_core::grammar::Catalogue,
    /// The catalogue's patterns, compiled once (grammar points in the learner model).
    pub grammar_matcher: kaiwa_core::grammar::Matcher,
    scenarios: BTreeMap<String, Scenario>,
    pub demo_data: bool,
    /// The keys of this profile ([`kaiwa_ai::secrets::KeyHome`]).
    keys: kaiwa_ai::secrets::Keys,
    /// What the cloud tutor costs: shared with the providers this backend builds.
    meter: Arc<kaiwa_ai::cost::Meter>,
    /// What went wrong in the background; [`Backend::take_troubles`].
    troubles: Mutex<Vec<Trouble>>,
    /// Running on the stand-in for a profile that could not be opened ([`Backend::is_spare`]).
    spare: bool,
    /// Sync secrets of a profile without a keyring home, for this run only (`sync.rs`).
    sync_secrets: Mutex<BTreeMap<&'static str, String>>,
    /// Today's review round (`round.rs`).
    round: Mutex<round::Round>,
}

impl Backend {
    /// The profile's file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The curriculum the profile works on.
    pub fn curriculum(&self) -> &Curriculum {
        &self.curriculum
    }

    /// All scenarios by id.
    pub fn scenarios(&self) -> &BTreeMap<String, Scenario> {
        &self.scenarios
    }

    /// Whether a scenario with this id exists.
    pub fn has_scenario(&self, id: &str) -> bool {
        self.scenarios.contains_key(id)
    }

    /// The scenario with this id.
    pub fn scenario(&self, id: &str) -> Option<Scenario> {
        self.scenarios.get(id).cloned()
    }

    /// The curriculum's unit that holds the scenario, as the review counts it.
    pub fn unit_id_of(&self, scenario: &str) -> Option<String> {
        self.curriculum.unit_of(scenario).map(|u| u.id.clone())
    }

    /// Opens the default profile, or the demo profile with `KAIWA_DEMO` set.
    pub fn open() -> anyhow::Result<Self> {
        Self::open_start(&Start::read())
    }

    fn open_start(start: &Start) -> anyhow::Result<Self> {
        let st = Self::open_at(start.path.clone(), start.demo)?;

        // The keys of before V-01 go to the profile open at the first start: one from the
        // profiles directory, not one named by KAIWA_PROFILE or the demo.
        if start.own_dir {
            st.migrate_keys();
        }
        Ok(st)
    }

    /// Removes the demo profile [`Backend::open`] made in the temp directory, when the app
    /// ends; a profile named by `KAIWA_PROFILE` stays.
    #[cfg(any(test, feature = "demo"))]
    pub fn discard_demo(&self) {
        let made_here = self.demo_data
            && std::env::var_os("KAIWA_PROFILE").is_none()
            && self.dir().parent() == Some(std::env::temp_dir().as_path());
        if made_here {
            let _ = std::fs::remove_dir_all(self.dir());
        }
    }

    /// Opens the profile at `path`; `demo` fills a new one with two weeks of history.
    pub fn open_at(path: PathBuf, demo: bool) -> anyhow::Result<Self> {
        Self::open_with(
            path,
            demo,
            key_store(),
            kaiwa_store::keyring_dir().as_deref(),
        )
    }

    /// Like [`Backend::open_at`], with the keys in `store` for the profiles in `keyring_dir`
    /// (tests and `kaiwa-sim` pass a [`kaiwa_ai::secrets::MemoryKeys`]).
    pub fn open_with(
        path: PathBuf,
        demo: bool,
        store: Arc<dyn kaiwa_ai::secrets::KeyStore>,
        keyring_dir: Option<&Path>,
    ) -> anyhow::Result<Self> {
        let keys =
            kaiwa_ai::secrets::Keys::new(store, kaiwa_ai::secrets::KeyHome::of(&path, keyring_dir));
        #[cfg_attr(not(any(test, feature = "demo")), allow(unused_variables))]
        let fresh = !path.exists();
        let db = Store::open(&path)?;
        let st = Self::assemble(db, keys, path, demo)?;
        #[cfg(any(test, feature = "demo"))]
        if demo && fresh {
            demo::seed(&st)?;
        }
        // Recordings past their days go when the profile opens (/LF712/).
        if let Err(e) = st.purge_recordings(now()) {
            st.trouble(Trouble::Unpurged(e));
        }
        Ok(st)
    }

    /// The backend around an opened store.
    fn assemble(
        db: Store,
        keys: kaiwa_ai::secrets::Keys,
        path: PathBuf,
        demo: bool,
    ) -> anyhow::Result<Self> {
        let curriculum = Curriculum::from_files(CURRICULUM)?;
        let grammar = kaiwa_core::grammar::Catalogue::from_files(GRAMMAR)?;
        let scenarios = SCENARIOS
            .iter()
            .map(|j| Scenario::from_json(j).map(|s| (s.id.clone(), s)))
            .collect::<Result<_, _>>()?;
        Ok(Backend {
            store: db,
            keys,
            meter: Arc::default(),
            path,
            curriculum,
            grammar_matcher: grammar.matcher(),
            grammar,
            scenarios,
            demo_data: demo,
            troubles: Mutex::new(Vec::new()),
            spare: false,
            sync_secrets: Mutex::default(),
            round: Mutex::default(),
        })
    }
}

/// Where the keys live; tests never touch the real keyring.
fn key_store() -> Arc<dyn kaiwa_ai::secrets::KeyStore> {
    #[cfg(test)]
    return Arc::new(kaiwa_ai::secrets::MemoryKeys::default());
    #[cfg(not(test))]
    return Arc::new(kaiwa_ai::secrets::Keyring);
}

/// Which profile the process starts on.
struct Start {
    path: PathBuf,
    demo: bool,
    /// A profile of the profiles directory, not one named by `KAIWA_PROFILE` or the demo.
    own_dir: bool,
}

impl Start {
    fn read() -> Self {
        #[cfg(any(test, feature = "demo"))]
        let demo = std::env::var_os("KAIWA_DEMO").is_some();
        #[cfg(not(any(test, feature = "demo")))]
        let demo = false;
        let own_dir = std::env::var_os("KAIWA_PROFILE").is_none() && !demo;
        let path = if let Some(p) = std::env::var_os("KAIWA_PROFILE") {
            PathBuf::from(p)
        } else if demo {
            let dir = std::env::temp_dir().join(format!("kaiwa-demo-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            dir.join("demo.kaiwa")
        } else {
            profiles::current_in(&kaiwa_store::profiles_dir())
        };
        Start {
            path,
            demo,
            own_dir,
        }
    }
}

/// Whether this build has the demo (the build feature `demo`, for screenshots; never in a
/// package, `packaging/check-release.sh` checks the binary).
pub const DEMO: bool = cfg!(any(test, feature = "demo"));

/// What only a demo build contains; the package check looks for it.
#[cfg(any(test, feature = "demo"))]
#[used]
static DEMO_MARKER: [u8; 16] = *b"kaiwa:demo-build";

impl Backend {
    /// After a recorded session: each grammar point the learner used or got corrected on
    /// (/LF201/), into the learner model of the profile.
    pub fn track_grammar(&self, session: &kaiwa_core::Session, now: Moment) -> anyhow::Result<()> {
        let mut l = self.store.learning()?;
        self.grammar_matcher
            .track(&mut l.grammar, session.turns(), now.day());
        self.store.set_learning(&l)?;
        Ok(())
    }

    /// The learner marked turns of the recorded talk `id` on the summary (V-05): its record,
    /// the learner model with the grammar points, and the review items are redone from the
    /// session as it is now, in one transaction. The newest talk only.
    pub fn correct_talk(
        &self,
        id: &str,
        session: &kaiwa_core::Session,
    ) -> anyhow::Result<kaiwa_store::Recorded> {
        let recorded = self.store.correct(id, session, |learning, ended| {
            self.grammar_matcher
                .track(&mut learning.grammar, session.turns(), ended.day());
        })?;
        Ok(recorded)
    }

    /// A new talk on `scenario` as this profile has it: its tutor, its amount of feedback, the
    /// difficulty the regulator set, the unit's grammar and the learner's own speaking level,
    /// which a free talk names to the character (/LF116/). With it: whether the answers are
    /// the recorded ones. The app and the main path of `kaiwa-sim` both start a talk here.
    pub fn new_talk(&self, scenario: Scenario) -> anyhow::Result<(kaiwa_core::Session, bool)> {
        let (provider, demo) = self.provider(&scenario.id);
        Ok((self.talk_with(scenario, provider)?, demo))
    }

    /// A new talk on `scenario` with `provider`, the rest as the profile has it.
    fn talk_with(
        &self,
        scenario: Scenario,
        provider: Arc<dyn ChatProvider>,
    ) -> anyhow::Result<kaiwa_core::Session> {
        let profile = self.store.profile()?;
        let learning = self.store.learning()?;
        let grammar = self.unit_grammar(&scenario.id);
        let unit_jlpt = self.unit_jlpt(&scenario.id);
        let session =
            kaiwa_core::Session::new(scenario, provider, profile.feedback, profile.ui_lang)
                .with_difficulty(learning.regulator.difficulty.clone())
                .with_grammar(grammar)
                .with_unit_jlpt(unit_jlpt)
                .with_learner_level(learning.model.level(kaiwa_core::learner::Skill::Speaking));
        let memories = self.memories_of(&session.scenario)?;
        Ok(session.with_memories(memories))
    }

    /// A talk continued from its kept `state` (/LF121/), with what the state does not keep:
    /// the tutor, the unit's grammar and the learner's level as it is now.
    pub fn continued_talk(
        &self,
        scenario: Scenario,
        state: kaiwa_core::session::SessionState,
    ) -> anyhow::Result<(kaiwa_core::Session, bool)> {
        let level = self
            .store
            .learning()?
            .model
            .level(kaiwa_core::learner::Skill::Speaking);
        let (provider, demo) = self.provider(&scenario.id);
        let grammar = self.unit_grammar(&scenario.id);
        let unit_jlpt = self.unit_jlpt(&scenario.id);
        let memories = self.memories_of(&scenario)?;
        let session = kaiwa_core::Session::restore(scenario, provider, state)
            .with_grammar(grammar)
            .with_unit_jlpt(unit_jlpt)
            .with_learner_level(level)
            .with_memories(memories);
        Ok((session, demo))
    }

    /// The grammar labels of a scenario's unit, for the tutor's instructions; none for free
    /// talk.
    pub fn unit_grammar(&self, scenario: &str) -> Vec<String> {
        self.curriculum
            .unit_of(scenario)
            .map(|u| u.grammar.clone())
            .unwrap_or_default()
    }

    /// The JLPT level of a scenario's unit, for the tutor's instructions; none for free talk.
    fn unit_jlpt(&self, scenario: &str) -> Option<String> {
        let unit = self.curriculum.unit_of(scenario)?;
        unit.jlpt().map(str::to_string)
    }

    /// What this profile's cloud tutor has cost since the last booking; only tests and the
    /// simulation read it, a front end sees costs through the views.
    #[cfg(any(test, feature = "sim"))]
    pub fn meter(&self) -> &Arc<kaiwa_ai::cost::Meter> {
        &self.meter
    }

    /// The keys of this profile.
    pub(crate) fn keys(&self) -> &kaiwa_ai::secrets::Keys {
        &self.keys
    }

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
        match kaiwa_ai::provider_from(&self.keys, self.meter.clone(), self.tutor_env()) {
            Ok(Some(p)) => return (p, false),
            Ok(None) => {}
            Err(e) => {
                eprintln!("kaiwa: {e}");
                self.trouble(Trouble::TutorUnready(e));
            }
        }
        #[cfg(any(test, feature = "demo"))]
        {
            (Arc::new(recorded_tutor(scenario)), true)
        }
        #[cfg(not(any(test, feature = "demo")))]
        {
            let _ = scenario;
            (Arc::new(kaiwa_ai::NoTutor), false)
        }
    }
}

/// A backend on a profile in a directory of its own under the temp directory, for tests and
/// `kaiwa-sim`; the directory goes when this is dropped.
#[cfg(any(test, feature = "demo"))]
pub struct TempBackend {
    backend: Option<Backend>,
    pub dir: PathBuf,
}

#[cfg(any(test, feature = "demo"))]
impl TempBackend {
    /// `name` tells the directories apart in the temp directory; `demo` fills the profile with
    /// the demo data.
    pub fn new(name: &str, demo: bool) -> anyhow::Result<Self> {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("kaiwa-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let backend = Backend::open_at(dir.join("profile.kaiwa"), demo)?;
        Ok(Self {
            backend: Some(backend),
            dir,
        })
    }
}

#[cfg(any(test, feature = "demo"))]
impl std::ops::Deref for TempBackend {
    type Target = Backend;
    fn deref(&self) -> &Backend {
        self.backend.as_ref().expect("open until dropped")
    }
}

#[cfg(any(test, feature = "demo"))]
impl std::ops::DerefMut for TempBackend {
    fn deref_mut(&mut self) -> &mut Backend {
        self.backend.as_mut().expect("open until dropped")
    }
}

#[cfg(any(test, feature = "demo"))]
impl Drop for TempBackend {
    fn drop(&mut self) {
        // The profile closes first, then its directory goes.
        self.backend = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Now, in the local time zone (or `KAIWA_NOW`).
pub fn now() -> Moment {
    if let Some(v) = std::env::var_os("KAIWA_NOW")
        && let Some((u, o)) = v.to_string_lossy().split_once(':')
        && let (Ok(u), Ok(o)) = (u.parse(), o.parse())
    {
        return Moment::new(u, o);
    }
    let local = chrono::Local::now();
    Moment::new(local.timestamp(), local.offset().local_minus_utc() / 60)
}

#[cfg(test)]
mod tests {
    use kaiwa_core::{Amount, Input};

    use super::*;

    /// `recorded_tutor` falls back quietly; a broken recording must fail here instead of
    /// letting a persona check run against the fallback only.
    #[test]
    fn every_recording_reads_as_a_tutor() {
        for (id, json) in FIXTURES {
            assert!(MockProvider::from_json(json).is_ok(), "{id}");
        }
    }

    /// V-05: the last turn ends the talk with a mistake; marking it afterwards takes the
    /// mistake out of the learner model, the grammar points and the review.
    #[test]
    fn marking_the_last_turn_after_the_end_corrects_the_record() {
        let b = TempBackend::new("correct-talk", false).unwrap();
        let scenario = b.scenarios.get("n5-02-jikoshoukai").cloned().unwrap();
        let (provider, _) = b.provider(&scenario.id);
        let mut s =
            kaiwa_core::Session::new(scenario, provider, Amount::Little, kaiwa_core::Lang::De);
        let begun = now();
        let id = b.store.begin_local(&s.snapshot(), begun).unwrap();
        for line in [
            "マラです。よろしくおねがいします。",
            "ドイツのハンブルクから来ました。",
            "仕事はプロデューサーです。",
            "コーヒーを好きです。",
        ] {
            s.turn(line, Input::Spoken).unwrap();
        }
        assert!(s.done());
        let end = begun.plus_secs(300);
        b.store
            .record(&id, &s, begun, end, Some(&b.curriculum))
            .unwrap();
        b.track_grammar(&s, end).unwrap();
        let wrong = |b: &Backend| {
            b.store
                .learning()
                .unwrap()
                .grammar
                .get("ga-suki")
                .map(|p| p.wrong)
        };
        assert_eq!(wrong(&b), Some(1));
        assert!(b.store.item("コーヒーが好きです").unwrap().is_some());

        assert!(s.mark_misrecognized(3));
        let r = b.correct_talk(&id, &s).unwrap();

        let learning = b.store.learning().unwrap();
        assert!(!learning.model.errors.contains_key("particle"));
        assert!(
            wrong(&b).is_none_or(|w| w == 0),
            "no mistake on 〜が好きです"
        );
        assert!(b.store.item("コーヒーが好きです").unwrap().is_none());
        assert_eq!(r.new_items, b.store.items().unwrap().len());
    }
}
