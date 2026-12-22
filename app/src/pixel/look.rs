//! "Ladenlicht" at four times of day: which colour a dot of a material gets at a light.
//!
//! ```text
//!   material + light 0..1 + warmth 0..3 + position (4x4 dither) -> RGBA
//! ```

use super::TimeOfDay;
use super::math::{self, Hex, Rgb, blend, rgb};

/// What a dot is made of. `Own` is a colour of its own (a shirt, somebody's hair).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mat {
    Ink,
    Skin,
    White,
    Eye,
    Lip,
    Mouth,
    Tongue,
    Blush,
    Wall,
    Wood,
    Wood2,
    Lit,
    Glass,
    Metal,
    Dark,
    Road,
    House,
    Win,
    Green,
    Leaf,
    Yellow,
    Orange,
    Red,
    RedD,
    Cyan,
    Teal,
    Blue,
    Navy,
    Purple,
    Cream,
    Paper,
    EyeCat,
    Cloud,
    Cat,
    Sky,
    Moon,
    /// The white of a train.
    Body,
    /// The glass of a display.
    Screen,
    Own(Hex),
}

// The colour of every material without one of its own.
const BASES: &[(Mat, Hex)] = &[
    (Mat::Ink, 0x141312),
    (Mat::Skin, 0xf3d3a2),
    (Mat::White, 0xfbf1c7),
    (Mat::Paper, 0xfbf1c7),
    (Mat::EyeCat, 0xfbf1c7),
    (Mat::Cloud, 0xfbf1c7),
    (Mat::Moon, 0xfbf1c7),
    (Mat::Sky, 0xfbf1c7),
    (Mat::Eye, 0x5a3a22),
    (Mat::Lip, 0xc8453a),
    (Mat::Mouth, 0x8c2a26),
    (Mat::Tongue, 0xe8806e),
    (Mat::Blush, 0xf08a6a),
    (Mat::Wall, 0x5a504a),
    (Mat::Wood, 0x8a5a2c),
    (Mat::Wood2, 0x5c3a20),
    (Mat::Lit, 0xfbe3a0),
    (Mat::Glass, 0x7fb0a4),
    (Mat::Metal, 0xa89984),
    (Mat::Dark, 0x32302f),
    (Mat::Road, 0x4a4b4c),
    (Mat::House, 0x22363c),
    (Mat::Win, 0xfabd2f),
    (Mat::Yellow, 0xfabd2f),
    (Mat::Green, 0xb8bb26),
    (Mat::Leaf, 0x689d6a),
    (Mat::Orange, 0xfe8019),
    (Mat::Red, 0xfb4934),
    (Mat::RedD, 0x9d0006),
    (Mat::Cyan, 0x5ccfc4),
    (Mat::Teal, 0x3f9a94),
    (Mat::Blue, 0x458588),
    (Mat::Navy, 0x1c4f63),
    (Mat::Purple, 0xd3869b),
    (Mat::Cream, 0xebdbb2),
    (Mat::Cat, 0xd9893a),
    (Mat::Body, 0xebdbb2),
    (Mat::Screen, 0x142a24),
];

impl Mat {
    fn base(self) -> Hex {
        if let Mat::Own(hex) = self {
            return hex;
        }
        let found = BASES.iter().find(|(m, _)| *m == self);
        found.map_or(0, |(_, hex)| *hex)
    }
}

/// The light of one time of day.
pub(super) struct Light {
    /// Lamps are on, windows throw light onto the ground.
    pub(super) night: bool,
    /// Daylight comes in; without it, at night, the moon shows its craters.
    pub(super) sun: bool,
    pub(super) stars: bool,
    /// How much a place is darkened behind the figure.
    pub(super) dim: f64,
    /// Light on the figure's edge.
    pub(super) rim: f64,
    shadow: Hex,
    highlight: Hex,
    glow: Hex,
    depth: f64,
    tint: f64,
    dither: f64,
    sky: &'static [Hex],
    over: &'static [(Mat, Hex)],
}

impl Light {
    /// Whether this time of day has a colour of its own for a material.
    pub(super) fn repaints(&self, mat: Mat) -> bool {
        self.over.iter().any(|(m, _)| *m == mat)
    }

    pub(super) fn of(time: TimeOfDay) -> &'static Light {
        match time {
            TimeOfDay::Morning => &MORNING,
            TimeOfDay::Day => &DAY,
            TimeOfDay::Evening => &EVENING,
            TimeOfDay::Night => &NIGHT,
        }
    }

    // A material at light 0..1; `warmth` 0..3 pulls it towards the glow.
    fn colour(&self, mat: Mat, light: f64, warmth: usize) -> Rgb {
        let mut c = match mat {
            Mat::Sky => self.sky_at(light),
            _ => self.shaded(mat, light),
        };
        if warmth > 0 && mat != Mat::Ink {
            let glow = rgb(self.glow);
            let amount = 0.2 * warmth as f64 * self.tint;
            c = blend(c, blend(glow, c, 0.35), amount);
        }
        c
    }

    fn sky_at(&self, light: f64) -> Rgb {
        let p = light.clamp(0.0, 0.999) * (self.sky.len() - 1) as f64;
        let i = p.floor() as usize;
        blend(rgb(self.sky[i]), rgb(self.sky[i + 1]), p - i as f64)
    }

    // Below half light towards the shadow, above it towards the highlight.
    fn shaded(&self, mat: Mat, light: f64) -> Rgb {
        const SKIN_SHADOW: Hex = 0x7a2f2a;
        const LIFT: f64 = 0.5;
        let over = self.over.iter().find(|(m, _)| *m == mat);
        let base = rgb(over.map_or_else(|| mat.base(), |(_, hex)| *hex));
        if mat == Mat::Ink {
            return base;
        }

        if light < 0.5 {
            let shadow = match mat {
                Mat::Skin | Mat::Blush => SKIN_SHADOW,
                _ => self.shadow,
            };
            return blend(blend(base, rgb(shadow), self.depth), base, light * 2.0);
        }
        let lifted = blend(base, rgb(self.highlight), LIFT);
        blend(base, lifted, light * 2.0 - 1.0)
    }

    /// Every colour a material can take, ready to look up.
    pub(super) fn table(&self, mat: Mat) -> Table {
        let steps = if mat == Mat::Sky { SKY_STEPS } else { STEPS };
        let mut table = vec![[0; 4]; WARMTHS * LIGHTS * CELLS];
        for (n, cell) in table.iter_mut().enumerate() {
            let (warmth, level) = (n / (LIGHTS * CELLS), n / CELLS % LIGHTS);
            let light = level as f64 / (LIGHTS - 1) as f64;
            let dither = (f64::from(BAYER[n % CELLS]) + 0.5) / CELLS as f64 - 0.5;
            let step = (light * f64::from(steps) + dither * self.dither).floor();
            let step = step.clamp(0.0, f64::from(steps - 1)) / f64::from(steps - 1);
            let c = self.colour(mat, step, warmth);
            let byte = |v: f64| math::round(v.clamp(0.0, 255.0)) as u8;
            *cell = [byte(c[0]), byte(c[1]), byte(c[2]), u8::MAX];
        }
        table
    }
}

/// Indexed by `(warmth * LIGHTS + level) * CELLS + cell of the 4x4 dither`.
pub(super) type Table = Vec<[u8; 4]>;

const WARMTHS: usize = 4;
pub(super) const LIGHTS: usize = 32;
pub(super) const CELLS: usize = 16;
const STEPS: u32 = 7;
const SKY_STEPS: u32 = 14;
const BAYER: [u8; CELLS] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// How early a dot of a picture `width` wide shows while something fades in, 0..1.
pub(super) fn fade_order(k: usize, width: usize) -> f64 {
    let (x, y) = (k % width, k / width);
    f64::from(BAYER[(y % 4) * 4 + x % 4]) / CELLS as f64
}

static MORNING: Light = Light {
    night: false,
    sun: true,
    stars: false,
    dim: 0.0,
    rim: 0.34,
    shadow: 0x3a3358,
    highlight: 0xfff1cf,
    glow: 0xffb45a,
    depth: 0.58,
    tint: 1.1,
    dither: 0.85,
    sky: &[0x5f8f9c, 0x8fb0a4, 0xd8c49a, 0xf2b27a, 0xe98a5c],
    over: &[
        (Mat::House, 0x7f8a88),
        (Mat::Win, 0xffd98a),
        (Mat::Road, 0x8c867c),
        (Mat::Moon, 0xffe2a0),
        (Mat::Wall, 0xa39482),
        (Mat::Lit, 0xfbe9c0),
        (Mat::Cloud, 0xffe6c8),
        (Mat::Dark, 0x4a4240),
        (Mat::Wood2, 0x7a4c2a),
    ],
};

static DAY: Light = Light {
    night: false,
    sun: true,
    stars: false,
    dim: 0.0,
    rim: 0.2,
    shadow: 0x2c4a5c,
    highlight: 0xfffbe6,
    glow: 0xfff0b8,
    depth: 0.56,
    tint: 0.7,
    dither: 0.85,
    sky: &[0x3f8a94, 0x5fa8a8, 0x8ec4b4, 0xcfe0c0],
    over: &[
        (Mat::House, 0xc2ae8a),
        (Mat::Win, 0x5f8f96),
        (Mat::Road, 0xa89c86),
        (Mat::Moon, 0xfff0a8),
        (Mat::Wall, 0xb8a68c),
        (Mat::Lit, 0xf8ecc8),
        (Mat::Cloud, 0xfbf6e0),
        (Mat::Dark, 0x4c4844),
        (Mat::Wood2, 0x8a5a34),
    ],
};

static EVENING: Light = Light {
    night: true,
    sun: true,
    stars: false,
    dim: 0.06,
    rim: 0.46,
    shadow: 0x0c1420,
    highlight: 0xffeeb0,
    glow: 0xfe9a2f,
    depth: 0.7,
    tint: 1.5,
    dither: 1.0,
    sky: &[0x2b3f5c, 0x5a4a6e, 0xa8506a, 0xe8743c, 0xfbb04a],
    over: &[
        (Mat::House, 0x3a3348),
        (Mat::Road, 0x4c4850),
        (Mat::Moon, 0xff9a4a),
        (Mat::Cloud, 0xd8708a),
    ],
};

static NIGHT: Light = Light {
    night: true,
    sun: false,
    stars: true,
    dim: 0.17,
    rim: 0.5,
    shadow: 0x0c1420,
    highlight: 0xffeeb0,
    glow: 0xfe9a2f,
    depth: 0.8,
    tint: 1.5,
    dither: 1.0,
    sky: &[0x0b1016, 0x0f2230, 0x1c3a4c, 0x63405a, 0xb0563a],
    over: &[(Mat::House, 0x15252d), (Mat::Road, 0x33383c)],
};
