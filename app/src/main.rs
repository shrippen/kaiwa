//! Kaiwa (会話): practise speaking Japanese in conversations. The start page, the learning path,
//! conversations with help and corrections, review, profile, statistics and settings, with the
//! GUI from Kante (System, Kante, Kante Light). The profile is a file (`kaiwa-store`).
//!
//!   cargo run -p kaiwa-app                      # recorded tutor answers (demo mode)
//!   KAIWA_PROVIDER=ollama KAIWA_MODEL=qwen3:14b cargo run -p kaiwa-app   # presets: app/README.md
//!   cargo run -p kaiwa-app -- --shot out.png --kind 1 --say "コーヒーを好きです。"

mod app;
mod conversation;
mod hearing;
mod memory;
mod mic;
// The engine offers more than the pages use yet (reveal, visemes).
#[allow(dead_code, unused_imports)]
mod pixel;
mod pixelview;
mod state;
mod util;
mod wordbook;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    // The text size of the profile scales the whole interface, readings included (/LL202/),
    // on top of the system's own scaling.
    let scale = state::state().text_scale();
    if scale > 1.0 {
        let base: f32 = std::env::var("QT_SCALE_FACTOR")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        // SAFETY: still single-threaded, before Qt or any worker thread starts.
        unsafe { std::env::set_var("QT_SCALE_FACTOR", (base * scale).to_string()) };
    }
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/shrippen/kaiwa/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
    // The demo's profile lived in the temp directory for this run only.
    #[cfg(feature = "demo")]
    state::state().discard_demo();
    kaiwa_backend::ears::shutdown();
}
