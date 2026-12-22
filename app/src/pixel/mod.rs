//! Pixel-art places with people in them, drawn in Rust: no Qt, no files, no clock of its
//! own. The look is "Ladenlicht", one drawing in the light of four times of day.
//!
//! ```text
//!   Stage::new(place, who, time)
//!     step(dt, cue)  ->  events, face rig, swinging things, drifting leaves, crowd
//!     draw(clock)    ->  still part + living part + figure + front + bubbles
//!                        ->  RGBA 240 x 120
//! ```
//!
//! Every dot first holds a material, a light and an owner ([`canvas`]); the time of day
//! ([`look`]) gives it its colour at the end. Depth comes from a camera ([`space`]), the
//! people around from [`crowd`]. How to write a place: [`places`].
//!
//! [`canvas`]: self::canvas
//! [`look`]: self::look
//! [`space`]: self::space
//! [`crowd`]: self::crowd
//! [`places`]: self::places

mod actor;
mod canvas;
mod cast;
mod crowd;
mod director;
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
mod space;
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
    Zuhause,
    Bahnhof,
    Klinik,
    Buero,
    Klassenzimmer,
    Strasse,
    Laden,
    Cafe,
    Unterkunft,
    Restaurant,
    Matsuri,
    Konbini,
    Kleidung,
    Izakaya,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TimeOfDay {
    Morning,
    Day,
    Evening,
    Night,
}

const PLACE_NAMES: [(&str, PlaceId, TimeOfDay); 14] = [
    ("zuhause", PlaceId::Zuhause, TimeOfDay::Morning),
    ("bahnhof", PlaceId::Bahnhof, TimeOfDay::Morning),
    ("klinik", PlaceId::Klinik, TimeOfDay::Morning),
    ("buero", PlaceId::Buero, TimeOfDay::Day),
    ("klassenzimmer", PlaceId::Klassenzimmer, TimeOfDay::Day),
    ("strasse", PlaceId::Strasse, TimeOfDay::Day),
    ("laden", PlaceId::Laden, TimeOfDay::Day),
    ("cafe", PlaceId::Cafe, TimeOfDay::Day),
    ("unterkunft", PlaceId::Unterkunft, TimeOfDay::Evening),
    ("restaurant", PlaceId::Restaurant, TimeOfDay::Evening),
    ("matsuri", PlaceId::Matsuri, TimeOfDay::Night),
    ("konbini", PlaceId::Konbini, TimeOfDay::Night),
    ("kleidung", PlaceId::Kleidung, TimeOfDay::Evening),
    ("izakaya", PlaceId::Izakaya, TimeOfDay::Night),
];

impl PlaceId {
    /// The place a scenario names, e.g. `"konbini"`.
    pub(crate) fn from_name(name: &str) -> Option<PlaceId> {
        PLACE_NAMES.iter().find(|p| p.0 == name).map(|p| p.1)
    }

    /// The time of day the place belongs to.
    pub(crate) fn time(self) -> TimeOfDay {
        let found = PLACE_NAMES.iter().find(|p| p.1 == self);
        found.map_or(TimeOfDay::Day, |p| p.2)
    }

    fn get(self) -> &'static places::Place {
        match self {
            PlaceId::Klinik => &places::klinik::KLINIK,
            PlaceId::Bahnhof => &places::bahnhof::BAHNHOF,
            PlaceId::Buero => &places::buero::BUERO,
            PlaceId::Klassenzimmer => &places::klassenzimmer::KLASSENZIMMER,
            PlaceId::Laden => &places::laden::LADEN,
            PlaceId::Konbini => &places::konbini::KONBINI,
            PlaceId::Matsuri => &places::matsuri::MATSURI,
            PlaceId::Zuhause => &places::zuhause::ZUHAUSE,
            PlaceId::Cafe => &places::cafe::CAFE,
            PlaceId::Unterkunft => &places::unterkunft::UNTERKUNFT,
            PlaceId::Restaurant => &places::restaurant::RESTAURANT,
            PlaceId::Strasse => &places::strasse::STRASSE,
            PlaceId::Kleidung => &places::kleidung::KLEIDUNG,
            PlaceId::Izakaya => &places::izakaya::IZAKAYA,
        }
    }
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

/// The sounds a mouth can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Viseme {
    A,
    I,
    U,
    E,
    O,
}

impl Viseme {
    /// The mouth of somebody chatting in the background at time `t`, with pauses.
    fn murmur(t: f64) -> Mouth {
        const SOUNDS: [Viseme; 5] = [Viseme::A, Viseme::I, Viseme::U, Viseme::E, Viseme::O];
        let p = t * 5.2;
        let syllable = p.floor();
        let sound = SOUNDS[(math::hash(syllable) * 5.0).floor() as usize];
        let energy = if t % 26.0 > 4.0 {
            0.0
        } else {
            ((p - syllable) * std::f64::consts::PI).sin() * 0.9
        };
        let full = sound.mouth(1.0);
        Mouth {
            amp: energy,
            open: full.open * energy,
            ..full
        }
    }

    /// The mouth for this sound spoken with `energy` 0..1.
    pub(crate) fn mouth(self, energy: f64) -> Mouth {
        let (open, wide, round) = match self {
            Viseme::A => (1.0, 0.5, 0.0),
            Viseme::I => (0.3, 1.0, 0.0),
            Viseme::U => (0.3, 0.12, 0.95),
            Viseme::E => (0.6, 0.85, 0.0),
            Viseme::O => (0.72, 0.2, 0.8),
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
