//! How a character's mouth moves with its voice (/LF118/): 50 positions a second for a clip,
//! from how loud the clip is and which sounds the voice was given.
//!
//! ```text
//!  phonemes  "sambʲakɯ eɴ."  ─► phrases of morae (a, N, closed a, ɯ, …) ──┐
//!  samples   ▁▅▇▆▁▁▁▃▇▅▁     ─► loudness per 20 ms ─► voiced stretches ───┴─► Track
//! ```
//!
//! The longest pauses in the sound part the phrases; within a stretch every mora gets the
//! same time.

use std::collections::VecDeque;
use std::sync::Arc;

/// Positions a second.
const FRAME_RATE: u32 = 50;
/// The loudness that counts as the clip's full one: this share of its frames is quieter.
const LOUD_PERCENTILE: f32 = 0.95;
/// Below this share of the full loudness a frame is a pause.
const VOICED: f32 = 0.06;
/// How long m, b, p and w keep the lips closed: 60 ms.
const SHUT_FRAMES: usize = 3;
/// The mouth opens this far of its vowel however quiet, and the rest with the loudness.
const OPEN_FLOOR: f32 = 0.35;

/// The mouth at one moment, each 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    /// How loud the voice is.
    pub amp: f32,
    pub open: f32,
    pub wide: f32,
    pub round: f32,
}

impl Mouth {
    /// Closed and quiet.
    pub const SILENT: Mouth = Mouth {
        amp: 0.0,
        open: 0.0,
        wide: 0.5,
        round: 0.0,
    };
}

/// The shape a mora gives the mouth.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    A,
    I,
    U,
    E,
    O,
    /// The moraic ん.
    N,
    /// The stop of っ.
    Stop,
}

impl Shape {
    /// (open, wide, round).
    fn look(self) -> (f32, f32, f32) {
        match self {
            Shape::A => (1.0, 0.5, 0.0),
            Shape::I => (0.3, 1.0, 0.0),
            Shape::U => (0.3, 0.12, 0.95),
            Shape::E => (0.6, 0.85, 0.0),
            Shape::O => (0.72, 0.2, 0.8),
            Shape::N => (0.1, 0.45, 0.0),
            Shape::Stop => (0.1, 0.5, 0.1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mora {
    shape: Shape,
    /// It begins with closed lips.
    shut: bool,
}

fn vowel(c: char) -> Option<Shape> {
    match c {
        'a' => Some(Shape::A),
        'i' => Some(Shape::I),
        'ɯ' | 'ɨ' => Some(Shape::U),
        'e' => Some(Shape::E),
        'o' => Some(Shape::O),
        _ => None,
    }
}

/// A nasal is a mora of its own (ん) unless a vowel follows: "omoɯ" against "sambʲakɯ".
fn moraic(next: Option<char>) -> bool {
    next.is_none_or(|c| vowel(c).is_none() && !matches!(c, 'ʲ' | 'j'))
}

/// The morae of each phrase in Kokoro's phonemes (see [`crate::g2p`]).
fn phrases(phonemes: &str) -> Vec<Vec<Mora>> {
    let mut phrases = Vec::new();
    let mut phrase: Vec<Mora> = Vec::new();
    let mut shut = false;
    let mut chars = phonemes.chars().peekable();

    while let Some(c) = chars.next() {
        if ".,?!:;—…".contains(c) {
            if !phrase.is_empty() {
                phrases.push(std::mem::take(&mut phrase));
            }
            continue;
        }

        // Lips that close before the next vowel.
        shut |= matches!(c, 'm' | 'b' | 'p' | 'β');
        let shape = match c {
            'ː' => phrase.last().map(|m| m.shape),
            'ʔ' => Some(Shape::Stop),
            'ɴ' => Some(Shape::N),
            'm' | 'n' | 'ŋ' | 'ɲ' if moraic(chars.peek().copied()) => Some(Shape::N),
            _ => vowel(c),
        };
        if let Some(shape) = shape {
            phrase.push(Mora { shape, shut });
            shut = false;
        }
    }

    if !phrase.is_empty() {
        phrases.push(phrase);
    }
    phrases
}

/// The loudness of each frame, 0..1 of the clip's own full loudness.
fn loudness(samples: &[f32], rate: u32) -> Vec<f32> {
    let frame = (rate / FRAME_RATE).max(1) as usize;
    let rms: Vec<f32> = samples
        .chunks(frame)
        .map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt())
        .collect();
    let mut sorted = rms.clone();
    sorted.sort_by(f32::total_cmp);
    let index = (sorted.len() as f32 * LOUD_PERCENTILE) as usize;
    let full = sorted.get(index).copied().unwrap_or_default();
    if full <= 0.0 {
        return vec![0.0; rms.len()];
    }
    rms.iter().map(|r| (r / full).min(1.0)).collect()
}

/// The pauses between the first and the last voiced frame, as (start, end).
fn pauses(loud: &[f32], first: usize, last: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, l) in loud.iter().enumerate().take(last).skip(first) {
        match (start, *l > VOICED) {
            (None, false) => start = Some(i),
            (Some(from), true) => {
                out.push((from, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        out.push((from, last));
    }
    out
}

/// Which frames (start, end) each phrase takes: the longest pauses part them. A clip with
/// fewer pauses than that is one stretch with all morae.
fn stretches(loud: &[f32], mut phrases: Vec<Vec<Mora>>) -> Vec<((usize, usize), Vec<Mora>)> {
    let voiced = |l: &f32| *l > VOICED;
    let Some(first) = loud.iter().position(voiced) else {
        return Vec::new();
    };
    let last = loud.iter().rposition(voiced).map_or(first, |i| i + 1);
    let mut cuts = pauses(loud, first, last);
    cuts.sort_by_key(|(from, to)| std::cmp::Reverse(to - from));
    cuts.truncate(phrases.len().saturating_sub(1));
    cuts.sort_unstable();
    if cuts.len() + 1 < phrases.len() {
        cuts.clear();
        phrases = vec![phrases.concat()];
    }

    let starts = std::iter::once(first).chain(cuts.iter().map(|c| c.1));
    let ends = cuts.iter().map(|c| c.0).chain(std::iter::once(last));
    starts.zip(ends).zip(phrases).collect()
}

/// The mouth over one clip.
#[derive(Debug, Default, PartialEq)]
pub struct Track(Vec<Mouth>);

impl Track {
    /// For `samples` at `rate`, spoken from `phonemes`.
    pub fn new(samples: &[f32], rate: u32, phonemes: &str) -> Self {
        let loud = loudness(samples, rate);
        let mut frames: Vec<Mouth> = loud
            .iter()
            .map(|&amp| Mouth {
                amp,
                ..Mouth::SILENT
            })
            .collect();

        for ((from, to), morae) in stretches(&loud, phrases(phonemes)) {
            let n = morae.len();
            for (i, mora) in morae.iter().enumerate() {
                let start = from + i * (to - from) / n;
                let end = from + (i + 1) * (to - from) / n;
                let (open, wide, round) = mora.shape.look();
                for (at, frame) in frames[start..end].iter_mut().enumerate() {
                    let closed = mora.shut && at < SHUT_FRAMES;
                    let share = OPEN_FLOOR + (1.0 - OPEN_FLOOR) * frame.amp;
                    frame.open = if closed { 0.0 } else { open * share };
                    frame.wide = wide;
                    frame.round = round;
                }
            }
        }
        Self(frames)
    }

    /// The mouth `secs` into the clip; `None` past its end.
    pub fn at(&self, secs: f64) -> Option<Mouth> {
        self.0.get((secs * f64::from(FRAME_RATE)) as usize).copied()
    }
}

/// Which track lies where in what a speaker was given, counted in its samples.
#[derive(Debug, Default)]
pub struct Timeline(VecDeque<(u64, u64, Arc<Track>)>);

impl Timeline {
    /// The samples `from..to` are this track's clip.
    pub fn push(&mut self, from: u64, to: u64, track: Arc<Track>) {
        self.0.push_back((from, to, track));
    }

    /// The mouth at sample `position` of a speaker at `rate`; `None` where no clip with a
    /// track sounds. Clips heard to their end are forgotten.
    pub fn at(&mut self, position: u64, rate: u32) -> Option<Mouth> {
        while self.0.front().is_some_and(|(_, to, _)| *to <= position) {
            self.0.pop_front();
        }
        let (from, _, track) = self.0.front()?;
        let into = position.checked_sub(*from)?;
        track.at(into as f64 / f64::from(rate))
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 24_000;

    /// `ms` of a tone at `level`; 0 is silence.
    fn sound(ms: u32, level: f32) -> Vec<f32> {
        (0..RATE * ms / 1000)
            .map(|i| level * (i as f32 * 0.3).sin())
            .collect()
    }

    fn shapes(phonemes: &str) -> Vec<Vec<(Shape, bool)>> {
        phrases(phonemes)
            .iter()
            .map(|p| p.iter().map(|m| (m.shape, m.shut)).collect())
            .collect()
    }

    #[test]
    fn phonemes_become_morae_by_phrase() {
        use Shape::{A, E, I, N, O, Stop, U};
        assert_eq!(
            shapes("sambʲakɯ eɴ."),
            [[
                (A, false),
                (N, true),
                (A, true),
                (U, false),
                (E, false),
                (N, false)
            ]]
        );
        // Onset nasals are no mora; ː holds the vowel; ʔ stops.
        assert_eq!(
            shapes("omoː, ʨoʔto ɲi."),
            [
                vec![(O, false), (O, true), (O, false)],
                vec![(O, false), (Stop, false), (O, false), (I, false)]
            ]
        );
    }

    #[test]
    fn loudness_is_a_share_of_the_clips_own_full_one() {
        let clip = [sound(200, 0.0), sound(200, 0.1), sound(200, 0.05)].concat();
        let loud = loudness(&clip, RATE);
        assert_eq!(loud.len(), 30);
        assert_eq!(loud[0], 0.0);
        assert!(loud[15] > 0.95 && (loud[25] - 0.5).abs() < 0.05, "{loud:?}");
        assert!(loudness(&sound(100, 0.0), RATE).iter().all(|l| *l == 0.0));
    }

    #[test]
    fn each_phrase_gets_its_stretch_between_the_pauses() {
        // "a, i": sound, a long pause, sound.
        let clip = [sound(200, 0.2), sound(300, 0.0), sound(200, 0.2)].concat();
        let track = Track::new(&clip, RATE, "a, i.");
        let a = track.at(0.1).unwrap();
        assert!(a.open > 0.9 && a.wide == 0.5, "{a:?}");
        assert_eq!(track.at(0.35).unwrap().open, 0.0, "closed in the pause");
        let i = track.at(0.6).unwrap();
        assert!(i.wide == 1.0 && i.open > 0.0, "{i:?}");
        assert!(track.at(0.71).is_none());
    }

    #[test]
    fn morae_share_the_time_and_lips_close_for_60_ms() {
        let track = Track::new(&sound(400, 0.2), RATE, "oma");
        assert_eq!(track.at(0.1).unwrap().round, 0.8, "o first");
        assert_eq!(track.at(0.21).unwrap().open, 0.0, "m: closed");
        assert_eq!(track.at(0.25).unwrap().open, 0.0);
        assert!(track.at(0.27).unwrap().open > 0.9, "then a");
    }

    #[test]
    fn fewer_pauses_than_phrases_spread_over_the_whole_sound() {
        let track = Track::new(&sound(400, 0.2), RATE, "a, i.");
        assert_eq!(track.at(0.1).unwrap().wide, 0.5);
        assert_eq!(track.at(0.3).unwrap().wide, 1.0);
    }

    #[test]
    fn the_timeline_answers_for_the_clip_now_heard() {
        let track = |level| Arc::new(Track::new(&sound(100, level), RATE, "a"));
        let mut line = Timeline::default();
        // Two clips at a speaker of 48 kHz, a chime without track between them.
        line.push(0, 4_800, track(0.2));
        line.push(9_600, 14_400, track(0.2));
        assert!(line.at(0, 48_000).is_some());
        assert!(line.at(4_800, 48_000).is_none(), "the chime");
        assert!(line.at(9_600, 48_000).is_some());
        assert!(line.at(14_400, 48_000).is_none(), "over");
        line.push(14_400, 19_200, track(0.2));
        line.clear();
        assert!(line.at(14_400, 48_000).is_none());
    }
}
