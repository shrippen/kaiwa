//! Pixel-art places with people in them, drawn in Rust: no Qt, no files, no clock of its
//! own. The look is "Ladenlicht", one drawing in the light of four times of day.
//!
//! ```text
//!   Stage::new(place, who, time)
//!     step(dt, cue)  ->  face rig, swinging things, drifting leaves
//!     draw(clock)    ->  still part + living part + figure + front  ->  RGBA 240 x 120
//! ```
//!
//! Every dot first holds a material, a light and an owner ([`canvas`]); the time of day
//! ([`look`]) gives it its colour at the end.
//!
//! [`canvas`]: self::canvas
//! [`look`]: self::look

mod actor;
mod canvas;
mod cast;
mod dress;
mod face;
mod figure;
mod glyphs;
mod hair;
mod look;
mod math;
mod outfit;
mod path;
mod places;
mod portrait;
mod rig;
mod scene;
mod stage;
#[cfg(test)]
mod tests;

pub(crate) use portrait::portrait;
pub(crate) use stage::Stage;

/// Size of a stage in dots.
pub(crate) const STAGE_W: i32 = 240;
pub(crate) const STAGE_H: i32 = 120;
/// Side of a portrait in dots.
pub(crate) const PORTRAIT: i32 = 96;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PlaceId {
    Konbini,
}

impl PlaceId {
    /// The place a scenario names, `None` where none is drawn yet.
    pub(crate) fn from_name(name: &str) -> Option<PlaceId> {
        match name {
            "konbini" => Some(PlaceId::Konbini),
            _ => None,
        }
    }

    /// The time of day the place is seen at.
    pub(crate) fn time(self) -> TimeOfDay {
        match self {
            PlaceId::Konbini => TimeOfDay::Night,
        }
    }

    fn get(self) -> &'static places::Place {
        match self {
            PlaceId::Konbini => &places::konbini::KONBINI,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TimeOfDay {
    Morning,
    Day,
    Evening,
    Night,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Mood {
    #[default]
    Neutral,
    Thinking,
    Happy,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Motion {
    #[default]
    On,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reveal {
    On,
    Off,
}

/// The sounds a mouth can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Viseme {
    A,
    I,
    U,
    E,
    O,
    N,
    /// A pause within speech.
    Rest,
}

impl Viseme {
    /// The mouth for this sound spoken with `energy` 0..1.
    pub(crate) fn mouth(self, energy: f64) -> Mouth {
        let (open, wide, round) = match self {
            Viseme::A => (1.0, 0.5, 0.0),
            Viseme::I => (0.3, 1.0, 0.0),
            Viseme::U => (0.3, 0.12, 0.95),
            Viseme::E => (0.6, 0.85, 0.0),
            Viseme::O => (0.72, 0.2, 0.8),
            Viseme::N => (0.1, 0.45, 0.0),
            Viseme::Rest => (0.1, 0.5, 0.1),
        };
        Mouth {
            amp: energy,
            open: open * (0.35 + 0.65 * energy),
            wide,
            round,
        }
    }
}

/// What the voice does right now, each 0..1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Mouth {
    /// Loudness; the head nods with it.
    pub(crate) amp: f64,
    pub(crate) open: f64,
    pub(crate) wide: f64,
    pub(crate) round: f64,
}

impl Default for Mouth {
    /// Silent.
    fn default() -> Self {
        Self {
            amp: 0.0,
            open: 0.0,
            wide: 0.5,
            round: 0.0,
        }
    }
}

/// What drives a figure during a step.
#[derive(Clone, Copy, Default)]
pub(crate) struct Cue {
    pub(crate) mood: Mood,
    pub(crate) mouth: Mouth,
    /// A pointer in stage dots that the person and the cat look at.
    pub(crate) gaze: Option<(f64, f64)>,
    pub(crate) motion: Motion,
}

/// The time of day a clock on a wall shows.
#[derive(Clone, Copy, Default)]
pub(crate) struct Clock {
    pub(crate) hour: u8,
    pub(crate) minute: u8,
    pub(crate) second: u8,
}

/// Something hidden in a place.
pub(crate) struct Secret {
    pub(crate) id: &'static str,
    /// `[x, y, width, height]` in stage dots.
    pub(crate) area: [f64; 4],
}

impl Secret {
    const fn new(id: &'static str, area: [f64; 4]) -> Self {
        Self { id, area }
    }
}
