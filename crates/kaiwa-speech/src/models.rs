//! Where the speech models live: `$KAIWA_MODELS`, else `$XDG_DATA_HOME/kaiwa/models`, else
//! `~/.local/share/kaiwa/models`. The models are downloaded once (F-08: source, size and
//! licence shown first); they never go into the repository or the binary.

use std::path::{Path, PathBuf};

/// The ReazonSpeech zipformer from sherpa-onnx's model releases (Apache-2.0).
pub const REAZONSPEECH: &str = "sherpa-onnx-zipformer-ja-reazonspeech-2024-08-01";
pub const REAZONSPEECH_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-zipformer-ja-reazonspeech-2024-08-01.tar.bz2";

pub use kaiwa_lang::models_dir;

/// The mora check's model as downloaded, and the unquantised one it loads in its place.
pub(crate) const MORA_FILES: [&str; 2] = ["model.int8.onnx", "model.onnx"];

/// Whether `dir` has the listed file `name` or the one that stands in for it.
pub(crate) fn has(dir: &Path, name: &str) -> bool {
    let [listed, stand_in] = MORA_FILES;
    dir.join(name).exists() || (name == listed && dir.join(stand_in).exists())
}

pub fn reazonspeech_dir() -> PathBuf {
    models_dir().join(REAZONSPEECH)
}

/// Kokoro-82M v1.0 as ONNX (Apache-2.0), from the kokoro-onnx releases: `kokoro-v1.0.onnx`
/// (310 MB) or `kokoro-v1.0.int8.onnx` (88 MB), and `voices-v1.0.bin` (27 MB).
pub const KOKORO: &str = "kokoro-v1.0";
pub const KOKORO_URL: &str =
    "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/";

/// Kaiwa's own kana CTC model for the mora check (ADR-005, K-04 to K-06; Apache-2.0), on
/// Hugging Face at a fixed revision: `model.int8.onnx` (356 MB), `vocab.json` and
/// `thresholds.json`, into the directory [`crate::mora::MODEL`].
pub const KANA_CTC_URL: &str = "https://huggingface.co/shrippen/kaiwa-kana-ctc/resolve/99dd836ea672ee18abc88c7d6bb54fbbd187835b/";

pub fn kokoro_dir() -> PathBuf {
    models_dir().join(KOKORO)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use crate::download::{MODELS, Model, Source, download};

    /// The unquantised model stands in for the listed one: nothing is left to download.
    #[test]
    fn a_stand_in_is_not_downloaded_again() {
        let dir = std::env::temp_dir().join(format!("kaiwa-stand-in-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for file in ["model.onnx", "vocab.json", "thresholds.json"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        let listed = MODELS.iter().find(|m| m.dir == crate::mora::MODEL).unwrap();
        let Source::Files { files, .. } = listed.source else {
            panic!("the mora model is a list of files");
        };
        let model = Model {
            dir: dir.to_str().unwrap().to_string().leak(),
            source: Source::Files {
                // Nobody answers there: a download fails at once.
                base: "http://127.0.0.1:1/",
                files,
            },
            ..*listed
        };

        let done = download(&model, &|_| {}, &AtomicBool::new(false));

        std::fs::remove_dir_all(&dir).unwrap();
        assert!(done.is_ok(), "{done:?}");
    }
}
