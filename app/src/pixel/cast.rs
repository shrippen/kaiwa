//! Everybody who can talk: hair, colours, clothes, face and accessories by id.

use super::math::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum HairStyle {
    Bun,
    Short,
    Bob,
    Fringe,
    Long,
    Hime,
    Part,
    Pony,
    Low,
    Pixie,
    Messy,
    Crop,
    Swept,
    Bald,
    Curly,
}

#[derive(Clone, Copy)]
enum HairTone {
    Black,
    Brown,
    Chestnut,
    Tea,
    Silver,
    Slate,
}

impl HairTone {
    fn hex(self) -> Hex {
        match self {
            HairTone::Black => mix(B0, BLUE_F, 0.12),
            HairTone::Brown => mix(B1, ORANGE_F, 0.22),
            HairTone::Chestnut => mix(ORANGE_F, B1, 0.5),
            HairTone::Tea => mix(YELLOW_F, B1, 0.42),
            HairTone::Silver => mix(F3, F1, 0.4),
            HairTone::Slate => mix(B2, F3, 0.4),
        }
    }
}

/// The colour of a person's accessories.
#[derive(Clone, Copy)]
enum Accent {
    Yellow,
    Blue,
    Aqua,
    Cyan,
    Purple,
    Green,
    Orange,
    Red,
}

impl Accent {
    fn hex(self) -> Hex {
        match self {
            Accent::Yellow => YELLOW,
            Accent::Blue => mix(BLUE_N, CYAN, 0.3),
            Accent::Aqua => AQUA,
            Accent::Cyan => CYAN,
            Accent::Purple => mix(PURPLE, PURPLE_N, 0.45),
            Accent::Green => GREEN,
            Accent::Orange => ORANGE,
            Accent::Red => RED,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Wear {
    Round,
    Hood,
    Tie,
    Shirt,
    Bow,
    Polo,
    Coat,
    Kimono,
    Apron,
    Scarf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Extra {
    Earrings,
    Flower,
    Pin,
    Band,
    Headband,
    Cap,
    Headset,
    Moustache,
    Beard,
    /// Glasses with a red frame, or a dark one.
    RedGlasses,
    DarkGlasses,
    Old,
}

/// The shape of a face, in head units.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub(super) w: f64,
    pub(super) top: f64,
    pub(super) chin: f64,
    pub(super) jaw: f64,
    pub(super) man: bool,
}

const fn face(w: f64, top: f64, chin: f64, jaw: f64, man: bool) -> Face {
    Face {
        w,
        top,
        chin,
        jaw,
        man,
    }
}

const SOFT: Face = face(72.0, -92.0, 86.0, 30.0, false);
const ROUND: Face = face(76.0, -88.0, 80.0, 42.0, false);
const OVAL: Face = face(70.0, -94.0, 91.0, 30.0, false);
const BROAD: Face = face(75.0, -92.0, 94.0, 48.0, true);
const SLIM: Face = face(72.0, -94.0, 96.0, 36.0, true);
const HEAVY: Face = face(79.0, -90.0, 92.0, 58.0, true);

struct Row {
    id: &'static str,
    hair: HairStyle,
    tone: HairTone,
    accent: Accent,
    shirt: Hex,
    wear: Wear,
    face: Face,
    extras: &'static [Extra],
}

/// One person, colours worked out.
#[derive(Clone, Copy)]
pub(super) struct Person {
    pub(super) id: &'static str,
    pub(super) style: HairStyle,
    pub(super) hair: Hex,
    pub(super) accent: Hex,
    pub(super) shirt: Hex,
    /// Collar and trim.
    pub(super) trim: Hex,
    pub(super) wear: Wear,
    pub(super) face: Face,
    /// Mirrored hair, so that neighbours in the list differ.
    pub(super) flip: bool,
    extras: &'static [Extra],
}

impl Person {
    pub(super) fn has(&self, extra: Extra) -> bool {
        self.extras.contains(&extra)
    }

    pub(super) fn glasses(&self) -> bool {
        self.has(Extra::RedGlasses) || self.has(Extra::DarkGlasses)
    }

    pub(super) fn find(id: &str) -> Option<Person> {
        let index = FOLK.iter().position(|row| row.id == id)?;
        let row = &FOLK[index];
        Some(Person {
            id: row.id,
            style: row.hair,
            hair: row.tone.hex(),
            accent: row.accent.hex(),
            shirt: row.shirt,
            trim: if row.shirt == F0 { CYAN } else { F0 },
            wear: row.wear,
            face: row.face,
            flip: index % 2 == 1,
            extras: row.extras,
        })
    }

    #[cfg(test)]
    pub(super) fn ids() -> impl Iterator<Item = &'static str> {
        FOLK.iter().map(|row| row.id)
    }
}

use Accent as A;
use Extra as X;
use HairStyle as H;
use HairTone as T;
use Wear as W;

macro_rules! folk {
    ($($id:literal $hair:ident $tone:ident $accent:ident $shirt:ident $wear:ident $face:ident
        [$($extra:ident)*];)*) => {
        &[$(Row {
            id: $id,
            hair: H::$hair,
            tone: T::$tone,
            accent: A::$accent,
            shirt: $shirt,
            wear: W::$wear,
            face: $face,
            extras: &[$(X::$extra),*],
        }),*]
    };
}

// id, hair, hair colour, accent, shirt, clothes, face, accessories
#[rustfmt::skip]
const FOLK: &[Row] = folk![
    "kobayashi-mei" Part Black Yellow YELLOW_N Round SOFT [Earrings];
    "nakamura-aki" Pixie Brown Blue BLUE_N Hood ROUND [];
    "sato-ken" Messy Black Aqua AQUA_F Hood SLIM [];
    "yamada-yui" Bun Brown Cyan ORANGE Round SOFT [];
    "morita-haruka" Pony Chestnut Aqua AQUA_N Hood OVAL [Band];
    "ishikawa" Low Black Cyan F0 Coat OVAL [RedGlasses];
    "misaki" Fringe Chestnut Purple PURPLE_N Round ROUND [Earrings];
    "okada" Short Black Yellow BLUE_F Tie BROAD [DarkGlasses];
    "suzuki-father" Bald Slate Green AQUA_F Polo HEAVY [Moustache Old];
    "yui" Long Tea Yellow YELLOW Round SOFT [Flower];
    "yamamoto" Bob Brown Aqua AQUA_N Shirt ROUND [RedGlasses];
    "endo" Part Chestnut Cyan CYAN_N Shirt ROUND [];
    "fujii" Low Brown Orange RED_F Apron OVAL [RedGlasses];
    "ogawa" Low Silver Purple PURPLE_F Kimono ROUND [Pin Old];
    "daiki" Crop Black Red RED_N Hood BROAD [Headband];
    "nishida" Swept Black Blue B2 Tie SLIM [RedGlasses];
    "suzuki-mother" Curly Slate Yellow YELLOW_N Apron ROUND [Old];
    "aoi" Pony Black Cyan BLUE_F Kimono SOFT [Flower];
    "nakajima" Bun Black Blue BLUE_F Scarf OVAL [];
    "hayashi" Crop Slate Aqua BLUE_N Tie HEAVY [DarkGlasses Cap];
    "matsumoto" Pixie Silver Green AQUA_F Round ROUND [Earrings Old];
    "kobayashi-shop" Fringe Black Red RED_F Scarf OVAL [];
    "takeda" Part Black Purple B2 Shirt OVAL [DarkGlasses Headset];
    "uketsuke" Low Chestnut Blue BLUE_N Scarf SOFT [Earrings];
    "kenta" Messy Tea Orange ORANGE_N Polo BROAD [];
    "yamada-elder" Bald Silver Aqua B2 Polo SLIM [RedGlasses Old Beard];
    "tanaka-yui" Long Black Cyan CYAN_F Round OVAL [Earrings];
    "kasse" Pony Brown Green AQUA_N Apron ROUND [];
    "kellner" Swept Brown Yellow B1 Bow SLIM [Moustache];
    "schalter" Bob Black Blue BLUE_F Scarf SOFT [Cap];
    "passantin" Curly Brown Yellow AQUA_F Coat OVAL [Earrings];
    "ishida" Crop Black Green AQUA_F Kimono SLIM [];
    "kimura" Short Brown Cyan CYAN_F Tie HEAVY [];
    "sakura" Hime Black Purple PURPLE Hood SOFT [];
    "kellnerin" Bun Chestnut Orange ORANGE_N Apron ROUND [Earrings];
    "verkaeufer" Curly Tea Purple PURPLE_N Round SLIM [RedGlasses];
    "sato-colleague" Fringe Brown Cyan YELLOW_N Shirt ROUND [RedGlasses];
    "tanaka-sensei" Short Slate Aqua ORANGE_F Tie HEAVY [RedGlasses Beard];
    "ishii" Crop Slate Green ORANGE_F Apron BROAD [Headband Moustache];
];
