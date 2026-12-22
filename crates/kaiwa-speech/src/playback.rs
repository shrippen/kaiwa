//! The speaker: a queue of mono samples that the output stream drains. Like the microphone,
//! the stream lives on its own thread. Sentences are queued as they are made, so the first
//! one plays while the next is synthesized; [`Player::silence`] cuts the character off when
//! the learner interrupts. It knows which clip is heard, so a mouth can follow it
//! ([`Player::mouth`]).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::SpeechError;
use crate::mouth::{Mouth, Timeline, Track};

type Queue = Arc<Mutex<VecDeque<f32>>>;

/// How far the output stream is, in samples at the device's rate. Dropped samples count as
/// taken, so the positions only grow.
#[derive(Default)]
struct Position {
    /// All that was ever queued.
    queued: AtomicU64,
    /// What the stream has taken.
    taken: AtomicU64,
    /// Where the buffer the stream took last begins: what is heard now.
    heard: AtomicU64,
}

pub struct Player {
    queue: Queue,
    position: Arc<Position>,
    mouths: Mutex<Timeline>,
    rate: u32,
    stop: mpsc::Sender<()>,
    thread: Option<JoinHandle<()>>,
}

/// Linear resampling, enough for speech.
pub fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let n = (samples.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let step = f64::from(from) / f64::from(to);
    (0..n)
        .map(|i| {
            let pos = i as f64 * step;
            let j = pos as usize;
            let frac = (pos - j as f64) as f32;
            let a = samples[j.min(samples.len() - 1)];
            let b = samples[(j + 1).min(samples.len() - 1)];
            a + (b - a) * frac
        })
        .collect()
}

/// Hands the stream its next buffer, silence where nothing is queued, and counts what it took.
fn fill<T>(data: &mut [T], channels: usize, queue: &Queue, position: &Position)
where
    T: SizedSample + FromSample<f32>,
{
    let mut q = queue.lock().ok();
    let taken = position.taken.load(Ordering::SeqCst);
    position.heard.store(taken, Ordering::SeqCst);
    let before = q.as_ref().map_or(0, |q| q.len());

    for frame in data.chunks_mut(channels) {
        let s = q.as_mut().and_then(|q| q.pop_front()).unwrap_or(0.0);
        for out in frame {
            *out = T::from_sample(s);
        }
    }

    let after = q.as_ref().map_or(0, |q| q.len());
    position
        .taken
        .fetch_add((before - after) as u64, Ordering::SeqCst);
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    queue: Queue,
    position: Arc<Position>,
) -> Result<cpal::Stream, SpeechError>
where
    T: SizedSample + FromSample<f32> + Send + 'static,
{
    let channels = usize::from(config.channels).max(1);
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _| fill(data, channels, &queue, &position),
            |_| {},
            None,
        )
        .map_err(|e| SpeechError::Speaker(e.to_string()))
}

impl Player {
    /// Opens the default speaker; it plays silence until something is queued.
    pub fn start() -> Result<Self, SpeechError> {
        let queue: Queue = Arc::new(Mutex::new(VecDeque::new()));
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, SpeechError>>();
        let thread_queue = queue.clone();
        let position = Arc::new(Position::default());
        let thread_position = position.clone();
        let thread = std::thread::spawn(move || {
            let opened = (|| {
                let device = cpal::default_host()
                    .default_output_device()
                    .ok_or(SpeechError::NoSpeaker)?;
                let supported = crate::usable_config(
                    device
                        .default_output_config()
                        .map_err(|e| SpeechError::Speaker(e.to_string()))?,
                    || device.supported_output_configs().into_iter().flatten(),
                );
                let rate = supported.sample_rate();
                let mut config = supported.config();
                config.buffer_size = crate::buffer_for(&device, &supported, 40);
                let q = thread_queue.clone();
                let p = thread_position.clone();
                let stream = match supported.sample_format() {
                    SampleFormat::F32 => build::<f32>(&device, config, q, p),
                    SampleFormat::I16 => build::<i16>(&device, config, q, p),
                    SampleFormat::U16 => build::<u16>(&device, config, q, p),
                    SampleFormat::I32 => build::<i32>(&device, config, q, p),
                    other => Err(SpeechError::Speaker(format!(
                        "sample format {other} not supported"
                    ))),
                }?;
                stream
                    .play()
                    .map_err(|e| SpeechError::Speaker(e.to_string()))?;
                Ok((stream, rate))
            })();
            match opened {
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
                Ok((stream, rate)) => {
                    let _ = ready_tx.send(Ok(rate));
                    let _ = stop_rx.recv();
                    drop(stream);
                }
            }
        });
        match ready_rx.recv() {
            Ok(Ok(rate)) => Ok(Self {
                queue,
                position,
                mouths: Mutex::default(),
                rate,
                stop: stop_tx,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => Err(SpeechError::NoSpeaker),
        }
    }

    /// Queues mono samples at `rate` behind what is already playing.
    pub fn play(&self, samples: &[f32], rate: u32) {
        self.enqueue(samples, rate);
    }

    /// Like [`Player::play`], for a clip the mouth follows.
    pub fn play_voiced(&self, samples: &[f32], rate: u32, track: Arc<Track>) {
        let Some((from, to)) = self.enqueue(samples, rate) else {
            return;
        };
        if let Ok(mut m) = self.mouths.lock() {
            m.push(from, to, track);
        }
    }

    /// Queues the samples and says where they lie.
    fn enqueue(&self, samples: &[f32], rate: u32) -> Option<(u64, u64)> {
        let resampled = resample(samples, rate, self.rate);
        let mut q = self.queue.lock().ok()?;
        let n = resampled.len() as u64;
        let from = self.position.queued.fetch_add(n, Ordering::SeqCst);
        q.extend(resampled);
        Some((from, from + n))
    }

    /// The mouth of the voice heard now; `None` when no voiced clip sounds.
    pub fn mouth(&self) -> Option<Mouth> {
        let heard = self.position.heard.load(Ordering::SeqCst);
        self.mouths.lock().ok()?.at(heard, self.rate)
    }

    /// Whether anything is still to be heard.
    pub fn playing(&self) -> bool {
        self.queue.lock().map(|q| !q.is_empty()).unwrap_or(false)
    }

    /// Stops at once and drops what was queued.
    pub fn silence(&self) {
        if let Ok(mut q) = self.queue.lock() {
            let dropped = q.len() as u64;
            let taken = self.position.taken.fetch_add(dropped, Ordering::SeqCst);
            self.position.heard.store(taken + dropped, Ordering::SeqCst);
            q.clear();
        }
        if let Ok(mut m) = self.mouths.lock() {
            m.clear();
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Sample rate of the chime.
pub const CHIME_RATE: u32 = 24_000;
/// The chime's two notes in Hz (a rising fifth) and how long each sounds.
const CHIME_NOTES: [f32; 2] = [660.0, 990.0];
const CHIME_NOTE_SECS: f32 = 0.09;
const CHIME_LEVEL: f32 = 0.25;

/// A short rising two-note tone at [`CHIME_RATE`] for a goal reached (/LF124/), made here so no
/// audio file ships. Each note fades in and out so it does not click.
pub fn chime() -> Vec<f32> {
    let n = (CHIME_NOTE_SECS * CHIME_RATE as f32) as usize;
    CHIME_NOTES
        .iter()
        .flat_map(|hz| {
            (0..n).map(move |i| {
                let t = i as f32 / CHIME_RATE as f32;
                let fade = (std::f32::consts::PI * i as f32 / n as f32).sin();
                CHIME_LEVEL * fade * (2.0 * std::f32::consts::PI * hz * t).sin()
            })
        })
        .collect()
}

/// Easier listening (/LL204/): `clear` lifts the consonants with a high shelf (about +6 dB
/// above 1.5 kHz), `louder` doubles the level and limits softly instead of clipping.
pub fn enhance(samples: &mut [f32], rate: u32, louder: bool, clear: bool) {
    if clear {
        // One-pole low-pass at 1.5 kHz; adding what lies above it once more doubles the highs.
        let a = (-2.0 * std::f32::consts::PI * 1500.0 / rate as f32).exp();
        let mut low = 0.0f32;
        for x in samples.iter_mut() {
            low = (1.0 - a) * *x + a * low;
            *x += *x - low;
        }
    }
    if louder || clear {
        let gain = if louder { 2.0 } else { 1.0 };
        for x in samples.iter_mut() {
            *x = (*x * gain).tanh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chime_is_short_quiet_and_starts_and_ends_silent() {
        let c = chime();
        let secs = c.len() as f32 / CHIME_RATE as f32;
        assert!((0.15..0.3).contains(&secs), "{secs} s");
        assert!(c.iter().all(|s| s.abs() <= CHIME_LEVEL));
        assert!(c.iter().any(|s| s.abs() > CHIME_LEVEL / 2.0));
        assert!(c[0].abs() < 1e-3 && c[c.len() - 1].abs() < 0.01);
    }

    #[test]
    fn resampling_keeps_the_duration() {
        let one_second = vec![0.25; 24_000];
        let out = resample(&one_second, 24_000, 48_000);
        assert_eq!(out.len(), 48_000);
        assert!(out.iter().all(|s| (s - 0.25).abs() < 1e-6));
        assert_eq!(resample(&one_second, 24_000, 16_000).len(), 16_000);
    }

    fn tone(hz: f32, amp: f32) -> Vec<f32> {
        (0..24_000)
            .map(|i| amp * (2.0 * std::f32::consts::PI * hz * i as f32 / 24_000.0).sin())
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x[1000..].iter().map(|v| v * v).sum::<f32>() / (x.len() - 1000) as f32).sqrt()
    }

    #[test]
    fn louder_doubles_quiet_speech_and_never_clips() {
        let mut quiet = tone(300.0, 0.1);
        enhance(&mut quiet, 24_000, true, false);
        let ratio = rms(&quiet) / rms(&tone(300.0, 0.1));
        assert!((1.9..2.01).contains(&ratio), "{ratio}");
        let mut loud = tone(300.0, 0.9);
        enhance(&mut loud, 24_000, true, true);
        assert!(loud.iter().all(|v| v.abs() < 1.0));
    }

    #[test]
    fn clear_lifts_the_highs_not_the_lows() {
        let (mut low, mut high) = (tone(200.0, 0.1), tone(4000.0, 0.1));
        enhance(&mut low, 24_000, false, true);
        enhance(&mut high, 24_000, false, true);
        let gain = |x: &[f32]| rms(x) / rms(&tone(200.0, 0.1));
        assert!(gain(&low) < 1.2, "{}", gain(&low));
        assert!(gain(&high) > 1.6, "{}", gain(&high));
    }

    #[test]
    fn heard_is_where_the_stream_took_its_last_buffer_from() {
        let queue: Queue = Arc::new(Mutex::new(VecDeque::from(vec![0.5; 6])));
        let position = Position::default();
        // Stereo: four frames a buffer.
        let mut buffer = [0.0f32; 8];
        let mut take = || {
            fill(&mut buffer, 2, &queue, &position);
            let heard = position.heard.load(Ordering::SeqCst);
            (heard, position.taken.load(Ordering::SeqCst))
        };
        assert_eq!(take(), (0, 4));
        assert_eq!(take(), (4, 6));
        assert_eq!(take(), (6, 6), "silence counts nothing");
    }

    #[test]
    fn resampling_interpolates() {
        assert_eq!(resample(&[0.0, 1.0], 1, 2), vec![0.0, 0.5, 1.0, 1.0]);
    }
}
