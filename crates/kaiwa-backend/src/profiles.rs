//! Several profiles on one device (Lastenheft /LF720/), e.g. a family: one file each in the
//! profiles directory, fully separate (progress, review, settings, costs). The file `current`
//! names the one in use; the app follows it (and `kaiwad` with M4).

use std::path::{Path, PathBuf};

use kaiwa_ai::secrets::KeyError;
use kaiwa_core::Lang;
use kaiwa_store::{Store, profiles_in};
use serde_json::{Value, json};

use crate::{Backend, Trouble};

const CURRENT: &str = "current";
const DEFAULT: &str = "default.kaiwa";
/// Its presence: the keys of before V-01 have moved.
const KEYS_MIGRATED: &str = "keys-migrated";

/// The profile in use in `dir` (`default.kaiwa` until another is chosen).
pub fn current_in(dir: &Path) -> PathBuf {
    std::fs::read_to_string(dir.join(CURRENT))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.contains('/') && s.ends_with(".kaiwa"))
        .map(|f| dir.join(f))
        .filter(|p| p.exists())
        .unwrap_or_else(|| dir.join(DEFAULT))
}

/// Why a profile could not be chosen, created or opened.
#[derive(Debug)]
pub enum ProfileError {
    /// The name is no profile file of the directory.
    NotAProfile(String),
    /// There is no profile of that name.
    Missing(String),
    /// Writing the choice or opening the file failed.
    Failed(anyhow::Error),
    /// Creating the new profile failed.
    CreateFailed(anyhow::Error),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAProfile(file) => write!(f, "not a profile file: {file}"),
            Self::Missing(file) => write!(f, "no profile {file}"),
            Self::Failed(e) | Self::CreateFailed(e) => write!(f, "{e:#}"),
        }
    }
}

impl std::error::Error for ProfileError {}

impl From<anyhow::Error> for ProfileError {
    fn from(e: anyhow::Error) -> Self {
        Self::Failed(e)
    }
}

/// Makes `file` (a name in `dir`) the profile in use.
pub fn set_current(dir: &Path, file: &str) -> Result<PathBuf, ProfileError> {
    if file.contains('/') || !file.ends_with(".kaiwa") {
        return Err(ProfileError::NotAProfile(file.to_string()));
    }
    let path = dir.join(file);
    if !path.exists() {
        return Err(ProfileError::Missing(file.to_string()));
    }
    std::fs::write(dir.join(CURRENT), file).map_err(|e| ProfileError::Failed(e.into()))?;
    Ok(path)
}

/// A file name for a new profile called `name`: letters and digits, unique in `dir`.
fn file_for(dir: &Path, name: &str) -> String {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if base.is_empty() {
        "profil".to_string()
    } else {
        base
    };
    let mut n = 1;
    loop {
        let f = if n == 1 {
            format!("{base}.kaiwa")
        } else {
            format!("{base}-{n}.kaiwa")
        };
        if !dir.join(&f).exists() {
            return f;
        }
        n += 1;
    }
}

/// Creates a profile called `name` (UI language taken over from `lang`) and makes it current.
pub fn create(dir: &Path, name: &str, lang: Lang) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let file = file_for(dir, name);
    let store = Store::open(&dir.join(&file))?;
    let mut p = store.profile()?;
    p.name = name.trim().to_string();
    p.ui_lang = lang;
    store.set_profile(&p)?;
    drop(store);
    Ok(set_current(dir, &file)?)
}

impl Backend {
    /// Deletes every piece of data of this profile (/LF710/): recordings, then the database
    /// files; an empty profile with the same language takes its place.
    pub fn wipe(&mut self) -> anyhow::Result<()> {
        // Answers still on their way belong to what is deleted here.
        self.restamp();

        // The emptied profile keeps the language the page is in.
        let lang = self.store.profile().map(|p| p.ui_lang).ok();
        if let Err(e) = self.delete_recordings() {
            self.trouble(Trouble::RecordingsKept(e));
        }

        // Close the file before removing it. Whether removing works or not, the file is opened
        // again: on a failure what follows must not go to memory, lost at the next start.
        // Only when opening itself fails (a full disk) does the store stay in memory, and the
        // error says so.
        self.store = Store::in_memory()?;
        let deleted = kaiwa_store::delete_profile(&self.path);

        // The profile's keys go with it (V-01). A keyring that refuses does not stop the
        // deletion.
        if let Err(e) = self.keys.remove_all() {
            self.trouble(Trouble::KeysKept(e));
        }
        self.store = Store::open(&self.path)?;
        self.spare = false;
        deleted?;

        // The language stays, as the new journal's first setting.
        if let Some(lang) = lang {
            let event = kaiwa_core::Event::Setting {
                key: crate::keys::Key::UiLang.name().into(),
                value: lang.code().into(),
            };
            crate::journal::record(self, &event, crate::now())?;
        }
        Ok(())
    }

    /// Makes `file` (a name in this profile's directory) the profile in use and opens it.
    pub fn open_profile(&self, file: &str) -> Result<Backend, ProfileError> {
        let path = set_current(&self.dir(), file)?;
        Ok(Backend::open_at(path, false)?)
    }

    /// Creates a profile called `name`, with this one's UI language, makes it current and
    /// opens it; `None` for a blank name.
    pub fn add_profile(&self, name: &str) -> Result<Option<Backend>, ProfileError> {
        if name.trim().is_empty() {
            return Ok(None);
        }
        let lang = self.store.profile().map(|p| p.ui_lang).unwrap_or_default();
        let path = create(&self.dir(), name, lang).map_err(ProfileError::CreateFailed)?;
        Ok(Some(Backend::open_at(path, false)?))
    }

    /// The provider whose key the settings show: the tutor's, when it takes a key.
    fn key_provider(&self) -> Option<&'static str> {
        let id = self.tutor_env()("KAIWA_PROVIDER")?;
        kaiwa_ai::presets::preset(&id)
            .filter(|p| p.key_env.is_some())
            .map(|p| p.id)
    }

    /// Stores the key of the tutor's provider for this profile; `None` for a provider
    /// without a key.
    pub fn store_key(&self, key: &str) -> Option<Result<(), KeyError>> {
        let provider = self.key_provider()?;
        if self.spare {
            return Some(Err(KeyError::Spare));
        }
        Some(self.keys.store(provider, key))
    }

    /// Removes this profile's key of the tutor's provider; other profiles keep theirs.
    pub fn remove_key(&self) -> Option<Result<(), KeyError>> {
        let provider = self.key_provider()?;
        if self.spare {
            return Some(Err(KeyError::Spare));
        }
        Some(self.keys.remove(provider).map_err(KeyError::Keyring))
    }

    /// Moves the keys of before V-01 (one per provider) to this profile, once: a marker in
    /// the profiles directory says it is done, and from then on the keyring is not read at
    /// start. A failure leaves the marker out, so the next start tries again.
    pub(crate) fn migrate_keys(&self) {
        if !self.keys.keyring_home() {
            return;
        }
        let marker = self.dir().join(KEYS_MIGRATED);
        if marker.exists() {
            return;
        }
        if let Err(e) = self.keys.migrate() {
            self.trouble(Trouble::KeysUnmoved(e));
            return;
        }
        if let Err(e) = std::fs::write(&marker, b"") {
            self.trouble(Trouble::KeysMarkerLost(e.to_string()));
        }
    }

    /// The directory of this profile and its siblings.
    pub fn dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    /// Every profile in the directory: file, name, whether it is this one.
    pub fn profiles(&self) -> Vec<Value> {
        let mut files = profiles_in(&self.dir());
        if !files.contains(&self.path) {
            files.push(self.path.clone());
        }
        files
            .iter()
            .map(|f| {
                let name = if *f == self.path {
                    self.store.profile().map(|p| p.name).unwrap_or_default()
                } else {
                    Store::open(f)
                        .and_then(|s| s.profile())
                        .map(|p| p.name)
                        .unwrap_or_default()
                };
                let file = f
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                json!({
                    "file": file,
                    "name": if name.is_empty() { file.trim_end_matches(".kaiwa").to_string() } else { name },
                    "current": *f == self.path,
                })
            })
            .collect()
    }
}

/// Why a key was not stored, in words.
pub fn key_error(e: &kaiwa_ai::secrets::KeyError, lang: Lang) -> String {
    use kaiwa_ai::secrets::KeyError;
    let de = lang == Lang::De;
    match (e, de) {
        (KeyError::Empty, true) => "Kein Schlüssel eingegeben.".to_string(),
        (KeyError::Empty, false) => "No key entered.".to_string(),
        (KeyError::EnvOnly, true) => {
            "Für dieses Profil speichert Kaiwa keinen Schlüssel im Schlüsselbund; er kommt nur aus der Umgebung.".to_string()
        }
        (KeyError::EnvOnly, false) => {
            "For this profile Kaiwa keeps no key in the keyring; it comes only from the environment.".to_string()
        }
        (KeyError::Spare, true) => {
            "Das Profil ließ sich nicht öffnen; seine Schlüssel bleiben, wie sie sind.".to_string()
        }
        (KeyError::Spare, false) => {
            "The profile could not be opened; its keys stay as they are.".to_string()
        }
        (KeyError::Keyring(e), true) => format!("Der Schlüsselbund hat abgelehnt: {e}"),
        (KeyError::Keyring(e), false) => format!("The keyring refused: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words;
    use std::sync::Arc;

    #[cfg(unix)]
    #[test]
    fn a_failed_delete_keeps_the_profile_on_disk() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("kaiwa-wipe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(DEFAULT);
        let mut b = Backend::open_at(path.clone(), false).unwrap();

        // A directory the files cannot be removed from. Root may write there anyway: then
        // there is nothing to show.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(dir.join("probe"), b"").is_ok() {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            drop(b);
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
        assert!(b.wipe().is_err());
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();

        // What happens next still lands in the file, not in memory lost at the next start.
        let mut p = b.store.profile().unwrap();
        p.name = "Lena".into();
        b.store.set_profile(&p).unwrap();
        assert_eq!(Store::open(&path).unwrap().profile().unwrap().name, "Lena");

        drop(b);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn profiles_are_separate_and_one_is_current() {
        let dir = std::env::temp_dir().join(format!("kaiwa-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(current_in(&dir), dir.join(DEFAULT));
        let mara = Backend::open_at(current_in(&dir), false).unwrap();
        let mut p = mara.store.profile().unwrap();
        p.name = "Mara".into();
        p.daily_goal = kaiwa_core::progress::DailyGoal::Minutes(10);
        mara.store.set_profile(&p).unwrap();

        let tom = create(&dir, "Tom Müller", Lang::En).unwrap();
        assert_eq!(tom, dir.join("tom-m-ller.kaiwa"));
        assert_eq!(current_in(&dir), tom);
        let tom = Backend::open_at(tom, false).unwrap();
        let tp = tom.store.profile().unwrap();
        assert_eq!((tp.name.as_str(), tp.ui_lang), ("Tom Müller", Lang::En));
        assert_ne!(tp.daily_goal, p.daily_goal, "settings stay per profile");
        assert!(!tp.placed, "a new profile starts with the placement");

        let list = tom.profiles();
        assert_eq!(list.len(), 2);
        assert!(
            list.iter()
                .any(|v| v["name"] == "Mara" && v["current"] == false)
        );
        assert_eq!(
            create(&dir, "Tom Müller", Lang::De).unwrap(),
            dir.join("tom-m-ller-2.kaiwa")
        );
        set_current(&dir, "default.kaiwa").unwrap();
        assert_eq!(current_in(&dir), dir.join(DEFAULT));
        assert!(set_current(&dir, "../x.kaiwa").is_err());
        drop((mara, tom));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use kaiwa_ai::secrets::{KeyError, KeyStore, MemoryKeys};

    /// A directory with profiles whose keys are in `store`.
    struct Keyed {
        dir: PathBuf,
        store: Arc<MemoryKeys>,
    }

    impl Keyed {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("kaiwa-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self {
                dir,
                store: Arc::default(),
            }
        }

        /// A profile in the directory whose tutor is Anthropic.
        fn open(&self, file: &str) -> Backend {
            self.open_in(&self.dir, file)
        }

        fn open_in(&self, dir: &Path, file: &str) -> Backend {
            let b = Backend::open_with(dir.join(file), false, self.store.clone(), Some(&self.dir))
                .unwrap();
            let mut p = b.store.profile().unwrap();
            p.tutor.provider = "anthropic".into();
            b.store.set_profile(&p).unwrap();
            b
        }
    }

    impl Drop for Keyed {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn a_profile_has_its_own_key_and_takes_it_along() {
        let k = Keyed::new("keys");
        let mut a = k.open("keya.kaiwa");
        let b = k.open("keyb.kaiwa");
        let ready = |b: &Backend| crate::views::tutor_view(b, Lang::En)["ready"] == true;

        // The key of A makes A ready, not B.
        a.store_key("sk-a").unwrap().unwrap();
        if std::env::var_os("ANTHROPIC_API_KEY").is_none() {
            assert!(ready(&a));
            assert!(!ready(&b));
        }

        // Removing in B leaves A's key.
        b.remove_key().unwrap().unwrap();
        assert_eq!(k.store.get("anthropic/keya"), Ok(Some("sk-a".into())));

        // Deleting the profile deletes its keys, for every provider.
        k.store.set("openai/keya", "sk-o").unwrap();
        a.wipe().unwrap();
        assert_eq!(k.store.get("anthropic/keya"), Ok(None));
        assert_eq!(k.store.get("openai/keya"), Ok(None));
    }

    #[test]
    fn a_profile_outside_the_profiles_dir_has_no_keyring() {
        let k = Keyed::new("keys-out");
        let elsewhere = k.dir.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        k.store.set("anthropic/default", "sk-real").unwrap();

        // Same file name as the real profile, in another directory (KAIWA_PROFILE, demo).
        let mut b = k.open_in(&elsewhere, "default.kaiwa");
        assert_eq!(b.store_key("sk-x"), Some(Err(KeyError::EnvOnly)));
        assert_eq!(b.keys().key("anthropic", |_| None), None);
        b.remove_key().unwrap().unwrap();
        b.wipe().unwrap();
        b.migrate_keys();
        assert_eq!(k.store.get("anthropic/default"), Ok(Some("sk-real".into())));
    }

    #[test]
    fn the_old_keys_move_once() {
        let k = Keyed::new("keys-migrate");
        k.store.set("anthropic", "sk-old").unwrap();
        let b = k.open("first.kaiwa");

        b.migrate_keys();
        assert_eq!(k.store.get("anthropic/first"), Ok(Some("sk-old".into())));
        assert_eq!(k.store.get("anthropic"), Ok(None));
        assert!(k.dir.join(KEYS_MIGRATED).exists());

        // From then on the old entries are not even read: one that turns up again stays.
        k.store.set("anthropic", "sk-later").unwrap();
        k.open("second.kaiwa").migrate_keys();
        assert_eq!(k.store.get("anthropic"), Ok(Some("sk-later".into())));
        assert_eq!(k.store.get("anthropic/second"), Ok(None));
    }

    #[test]
    fn a_keyring_that_refuses_does_not_stop_the_deletion() {
        struct Refusing;
        impl KeyStore for Refusing {
            fn get(&self, _: &str) -> Result<Option<String>, String> {
                Err("locked".into())
            }
            fn set(&self, _: &str, _: &str) -> Result<(), String> {
                Err("locked".into())
            }
            fn delete(&self, _: &str) -> Result<(), String> {
                Err("locked".into())
            }
        }
        let dir = std::env::temp_dir().join(format!("kaiwa-keys-refuse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("refuse.kaiwa");
        let mut b = Backend::open_with(path, false, Arc::new(Refusing), Some(&dir)).unwrap();
        let mut p = b.store.profile().unwrap();
        p.name = "Lena".into();
        b.store.set_profile(&p).unwrap();

        b.wipe().unwrap();
        assert_eq!(b.store.profile().unwrap().name, "");

        drop(b);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_blank_name_makes_no_profile() {
        let b = crate::TempBackend::new("blank-profile", false).unwrap();
        assert!(b.add_profile("  ").unwrap().is_none());
        assert_eq!(profiles_in(&b.dir()).len(), 1);
    }

    #[test]
    fn a_new_profile_takes_the_language_and_becomes_current() {
        let b = crate::TempBackend::new("new-profile", false).unwrap();
        b.set_setting("uiLang", "en", crate::now()).unwrap();
        let lena = b.add_profile(" Lena ").unwrap().unwrap();
        let p = lena.store.profile().unwrap();
        assert_eq!((p.name.as_str(), p.ui_lang), ("Lena", Lang::En));
        assert_eq!(current_in(&b.dir()), lena.path);
    }

    #[test]
    fn a_refused_switch_says_why_in_the_ui_language() {
        let b = crate::TempBackend::new("refuse-profile", false).unwrap();
        let gone = b.open_profile("gone.kaiwa").err().unwrap();
        let outside = b.open_profile("../x.kaiwa").err().unwrap();
        assert_eq!(
            words::profile_failed(&gone, Lang::De),
            "Es gibt kein Profil gone.kaiwa."
        );
        assert_eq!(
            words::profile_failed(&gone, Lang::En),
            "There is no profile gone.kaiwa."
        );
        assert_eq!(
            words::profile_failed(&outside, Lang::De),
            "../x.kaiwa ist keine Profildatei."
        );
        assert_eq!(
            words::profile_failed(&outside, Lang::En),
            "../x.kaiwa is not a profile file."
        );
    }

    #[test]
    fn a_failed_creation_says_it_could_not_be_created() {
        // A regular file where the profiles directory belongs: no directory can be made there,
        // not even for root.
        let b = crate::TempBackend::new("create-fails", false).unwrap();
        let blocker = b.dir().join("blocker");
        std::fs::write(&blocker, "").unwrap();
        let inside = Backend::or_spare(blocker.join("x.kaiwa"), Err(anyhow::anyhow!("broken")));
        let result = inside.add_profile("Lena");
        let e = result.err().unwrap();
        assert!(matches!(e, ProfileError::CreateFailed(_)));
        assert!(
            words::profile_failed(&e, Lang::De).starts_with("Das Profil ließ sich nicht anlegen: ")
        );
        assert!(
            words::profile_failed(&e, Lang::En).starts_with("The profile could not be created: ")
        );
    }

    #[test]
    fn switching_opens_the_named_profile_and_refuses_a_missing_one() {
        let b = crate::TempBackend::new("switch-profile", false).unwrap();
        let lena = b.add_profile("Lena").unwrap().unwrap();
        let back = lena.open_profile("profile.kaiwa").unwrap();
        assert_eq!(back.path, b.path);
        assert!(back.open_profile("gone.kaiwa").is_err());
    }
}
