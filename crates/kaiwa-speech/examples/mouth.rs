//! The mouth over one sentence made with the voice model, printed every 100 ms; no speaker
//! needed: `cargo run --release -p kaiwa-speech --example mouth -- "こんにちは。"`

use kaiwa_speech::Synthesizer;
use kaiwa_speech::models::kokoro_dir;
use kaiwa_speech::mouth::Track;
use kaiwa_speech::tts::{self, Voice};

const VOICE: &str = "jf_tebukuro";
const STEP_SECS: f64 = 0.1;

fn main() -> Result<(), kaiwa_speech::SpeechError> {
    let text = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "はじめまして、田中です。どうぞよろしく。".into());
    let mut voice = Voice::from_dir(&kokoro_dir(), VOICE, 2)?;
    let samples = Synthesizer::speak(&mut voice, &text, 0.9)?;
    let phonemes = voice.phonemes(&text);
    let track = Track::new(&samples, tts::SAMPLE_RATE, &phonemes);

    println!("{text}\n{phonemes}\n  secs  sound (rms)          amp   open  wide  round");
    let window = (f64::from(tts::SAMPLE_RATE) * STEP_SECS) as usize;
    for (i, chunk) in samples.chunks(window).enumerate() {
        let rms = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
        let secs = i as f64 * STEP_SECS;
        // The middle of the window: what the mouth shows while that sound plays.
        let Some(m) = track.at(secs + STEP_SECS / 2.0) else {
            continue;
        };
        let bar = "#".repeat((rms * 100.0) as usize);
        println!(
            "  {secs:4.1}  {bar:<20} {:4.2}  {:4.2}  {:4.2}  {:4.2}",
            m.amp, m.open, m.wide, m.round
        );
    }
    Ok(())
}
