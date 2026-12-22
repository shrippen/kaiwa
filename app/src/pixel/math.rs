//! Numbers and colours that behave as in the JavaScript reference (f64, `Math.round`).

/// An `0xRRGGBB` colour.
pub(super) type Hex = u32;

// Kante's tokens, as far as the figures use them.
pub(super) const VOID: Hex = 0x141312;
pub(super) const B0: Hex = 0x282828;
pub(super) const B1: Hex = 0x3c3836;
pub(super) const B2: Hex = 0x504945;
pub(super) const F0: Hex = 0xfbf1c7;
pub(super) const F1: Hex = 0xebdbb2;
pub(super) const F3: Hex = 0xa89984;
pub(super) const BLUE: Hex = 0x83a598;
pub(super) const BLUE_N: Hex = 0x458588;
pub(super) const BLUE_F: Hex = 0x076678;
pub(super) const AQUA: Hex = 0x8ec07c;
pub(super) const AQUA_N: Hex = 0x689d6a;
pub(super) const AQUA_F: Hex = 0x427b58;
pub(super) const GREEN: Hex = 0xb8bb26;
pub(super) const YELLOW: Hex = 0xfabd2f;
pub(super) const YELLOW_N: Hex = 0xd79921;
pub(super) const YELLOW_F: Hex = 0xb57614;
pub(super) const ORANGE: Hex = 0xfe8019;
pub(super) const ORANGE_N: Hex = 0xd65d0e;
pub(super) const ORANGE_F: Hex = 0xaf3a03;
pub(super) const RED: Hex = 0xfb4934;
pub(super) const RED_N: Hex = 0xcc241d;
pub(super) const RED_F: Hex = 0x9d0006;
pub(super) const PURPLE: Hex = 0xd3869b;
pub(super) const PURPLE_N: Hex = 0xb16286;
pub(super) const PURPLE_F: Hex = 0x8f3f71;
pub(super) const CYAN: Hex = 0x5ccfc4;
pub(super) const CYAN_N: Hex = 0x3f9a94;
pub(super) const CYAN_F: Hex = 0x0f6b66;

/// A colour as three channels, 0 to 255, unrounded.
pub(super) type Rgb = [f64; 3];

pub(super) fn rgb(hex: Hex) -> Rgb {
    [16, 8, 0].map(|shift| f64::from((hex >> shift) & 0xff))
}

/// The colour between two, channel by channel.
pub(super) fn blend(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// [`blend`] rounded to a colour of its own.
pub(super) fn mix(a: Hex, b: Hex, t: f64) -> Hex {
    blend(rgb(a), rgb(b), t)
        .iter()
        .fold(0, |out, &v| (out << 8) | round(v) as u32)
}

/// JavaScript's `Math.round`: halves go up, also below zero.
pub(super) fn round(v: f64) -> f64 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// [`round`] as a dot index.
pub(super) fn dots(v: f64) -> i32 {
    round(v) as i32
}

/// JavaScript's `Math.hypot`, which sums compensated and differs from libm in the last bit.
pub(super) fn hypot(a: f64, b: f64) -> f64 {
    let max = a.abs().max(b.abs());
    if max == 0.0 {
        return 0.0;
    }

    let (mut sum, mut lost) = (0.0_f64, 0.0_f64);
    for v in [a, b] {
        let n = v.abs() / max;
        let add = n * n - lost;
        let next = sum + add;
        lost = (next - sum) - add;
        sum = next;
    }
    sum.sqrt() * max
}

/// A repeatable random number in 0..1 for a place in a pattern. Example: the n-th star.
pub(super) fn hash(n: f64) -> f64 {
    let s = (n * 127.1 + 3.7).sin() * 43758.5453;
    s - s.floor()
}

/// The reference's seeded generator (Park-Miller).
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(super) fn next(&mut self) -> f64 {
        const FACTOR: u64 = 16807;
        const MODULUS: u64 = 2_147_483_647;
        self.0 = self.0 * FACTOR % MODULUS;
        self.0 as f64 / MODULUS as f64
    }
}

/// A damped spring: what swings, bounces and lags behind.
#[derive(Clone, Copy, Default)]
pub(super) struct Spring {
    pub(super) x: f64,
    pub(super) v: f64,
}

impl Spring {
    /// Pull towards `target` for `dt` seconds with stiffness `k` and damping `damp`.
    pub(super) fn to(&mut self, target: f64, dt: f64, k: f64, damp: f64) {
        self.v += ((target - self.x) * k - self.v * damp) * dt;
        self.x += self.v * dt;
    }
}
