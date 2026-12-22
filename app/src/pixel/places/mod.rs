//! The places. Each is one file that paints its still part once, the living part every
//! frame, and says where its secrets are.

pub(super) mod konbini;

use super::canvas::{Canvas, Shade, flat, paint};
use super::look::Mat;
use super::math::hash;
use super::scene::Scene;
use super::{STAGE_W, Secret};

/// A place as the stage uses it.
pub(super) struct Place {
    /// The person who works here.
    pub(super) host: &'static str,
    pub(super) secrets: &'static [Secret],
    /// Wind at a time, what cloth and hair move with.
    pub(super) wind: fn(f64) -> f64,
    /// Everything that never moves.
    pub(super) still: fn(&mut Canvas),
    /// What moves behind the figure.
    pub(super) live: fn(&mut Canvas, &Scene),
    /// What moves in front of it.
    pub(super) over: Option<fn(&mut Canvas, &Scene)>,
}

pub(super) const GOODS: [Mat; 10] = [
    Mat::Red,
    Mat::Green,
    Mat::Yellow,
    Mat::Cyan,
    Mat::Orange,
    Mat::Purple,
    Mat::White,
    Mat::Blue,
    Mat::Teal,
    Mat::Cream,
];

/// A rectangle in one material and light.
pub(super) fn rect<S: Shade>(c: &mut Canvas, area: [f64; 4], mat: Mat, light: S) {
    c.rect(area, paint(mat, light));
}

/// One outline, filled.
pub(super) fn area(c: &mut Canvas, points: &[f64], mat: Mat, light: f64) {
    c.fill(&[points], paint(mat, light), &flat);
}

/// A line through points.
pub(super) fn line(c: &mut Canvas, points: &[f64], width: f64, mat: Mat, light: f64) {
    c.stroke(points, width, paint(mat, light), &flat);
}

pub(super) fn oval(c: &mut Canvas, round: [f64; 4], mat: Mat, light: f64) {
    c.oval(round, paint(mat, light), &flat);
}

pub(super) fn point(c: &mut Canvas, x: f64, y: f64, mat: Mat, light: f64) {
    c.point(x, y, paint(mat, light));
}

/// Darkens a whole area of a still picture.
pub(super) fn darken(
    c: &mut Canvas,
    to: [f64; 4],
    by: f64,
    keep: impl Fn(&Canvas, usize, f64, f64) -> bool,
) {
    for cell in c.cells(to) {
        if !keep(c, cell.k, cell.x, cell.y) {
            c.brighten(cell.k, -by);
        }
    }
}

/// Sky down to `y1`, with stars at night.
pub(super) fn sky(c: &mut Canvas, y1: f64) {
    let width = f64::from(STAGE_W);
    rect(c, [0.0, 0.0, width, y1], Mat::Sky, |_, y| y / y1);
    if !(c.light().night && c.light().stars) {
        return;
    }
    for i in 0..34 {
        let i = f64::from(i);
        let y = hash(i + 40.0) * y1 * 0.5;
        point(c, hash(i) * width, y, Mat::White, 0.3 + hash(i + 9.0) * 0.4);
    }
}

pub(super) fn clouds(c: &mut Canvas, t: f64) {
    if c.light().night && c.light().stars {
        return;
    }
    // Puffs as offset and radius.
    const PUFFS: [[f64; 3]; 5] = [
        [0.0, 0.0, 6.0],
        [8.0, -3.0, 7.0],
        [16.0, 0.0, 6.0],
        [22.0, 2.0, 4.0],
        [-6.0, 2.0, 4.0],
    ];
    // A time of day without a cloud colour takes white.
    let mat = if c.light().repaints(Mat::Cloud) {
        Mat::Cloud
    } else {
        Mat::White
    };
    let width = f64::from(STAGE_W);
    for [x, y, s] in [[20.0, 12.0, 1.0], [92.0, 7.0, 0.7], [170.0, 10.0, 1.1]] {
        let x = (x + t * 0.7 * s) % (width + 50.0) - 25.0;
        for [a, b, r] in PUFFS {
            let puff = [x + a * s, y + b * s, r * s, r * s * 0.62];
            oval(c, puff, mat, 0.7 - if b > 0.0 { 0.15 } else { 0.0 });
        }
        let base = [x - 9.0 * s, y + 2.6 * s, 34.0 * s, 1.6 * s];
        rect(c, base, mat, 0.5);
    }
}

/// A row of houses with lit and dark windows, different for each `seed`.
pub(super) fn houses(c: &mut Canvas, [x0, x1]: [f64; 2], base: f64, seed: f64) {
    let mut x = x0;
    let mut i = 0;
    while x < x1 {
        let n = f64::from(i);
        let w = 17.0 + hash(n + seed) * 12.0;
        let h = 18.0 + hash(n * 3.0 + seed) * 20.0;
        let l = 0.34 + hash(n + seed * 2.0) * 0.3;
        house(c, [x, base - h, w, h], l, i, seed);
        roof_things(c, [x, base - h, w, h], i);
        x += w + 2.0;
        i += 1;
    }
}

fn house(c: &mut Canvas, [x, y, w, h]: [f64; 4], l: f64, i: u32, seed: f64) {
    let n = Mat::House;
    rect(c, [x, y, w, h], n, l);
    rect(c, [x - 1.0, y - 2.0, w + 2.0, 2.2], n, l - 0.16);
    if i % 3 == 1 {
        let gable = [x - 2.0, y - 1.0, x + w / 2.0, y - 8.0, x + w + 2.0, y - 1.0];
        area(c, &gable, n, l - 0.1);
    }

    let mut r = 0.0;
    while r < h / 9.0 - 1.0 {
        let mut column = 0.0;
        while column < w / 8.0 - 0.6 {
            let on = hash(f64::from(i) * 9.0 + r * 5.0 + column + seed) > 0.5;
            let wx = x + 2.5 + column * 7.4;
            let window = [wx, y + 4.0 + r * 9.0, 4.0, 4.4];
            if on {
                rect(c, window, Mat::Win, 0.5);
                let bar = [x + 4.3 + column * 7.4, y + 4.0 + r * 9.0, 0.6, 4.4];
                rect(c, bar, n, l);
            } else {
                rect(c, window, n, l - 0.2);
            }
            column += 1.0;
        }
        r += 1.0;
    }
}

// Antennas and tanks on every few roofs.
fn roof_things(c: &mut Canvas, [x, y, w, _]: [f64; 4], i: u32) {
    if i % 3 == 0 {
        for pole in [
            [x + w - 4.0, y - 2.0, x + w - 4.0, y - 9.0],
            [x + w - 7.0, y - 7.0, x + w - 1.0, y - 7.0],
            [x + w - 6.0, y - 5.0, x + w - 2.0, y - 5.0],
        ] {
            line(c, &pole, 0.6, Mat::Metal, 0.3);
        }
    }
    if i % 4 == 2 {
        rect(c, [x + 3.0, y - 6.0, 6.0, 4.0], Mat::Metal, 0.35);
        line(c, &[x + 4.0, y - 2.0, x + 4.0, y], 0.6, Mat::Metal, 0.3);
    }
}

/// Leaves, petals or embers on the wind.
pub(super) fn leaves(c: &mut Canvas, scene: &Scene, mat: Mat, n: usize) {
    for (i, p) in scene.drift.iter().flatten().take(n).enumerate() {
        let f = (scene.t * 5.0 + i as f64 * 2.0).sin();
        point(c, p[0], p[1], mat, 0.5 + f * 0.25);
        let (dx, dy) = if f > 0.0 { (1.0, 0.0) } else { (0.0, 1.0) };
        point(c, p[0] + dx, p[1] + dy, mat, 0.4);
    }
}

/// A speech bubble.
pub(super) fn say(c: &mut Canvas, text: &str, x: f64, y: f64) {
    const SIZE: f64 = 9.0;
    let w = SIZE * text.chars().count() as f64 + 5.0;
    for bubble in [
        [x + 1.0, y, w - 2.0, SIZE + 6.0],
        [x, y + 1.0, w, SIZE + 4.0],
        [x + 2.0, y + SIZE + 6.0, 3.0, 1.5],
    ] {
        c.rect(bubble, paint(Mat::White, 0.9).on(30));
    }
    c.text(text, x + 3.0, y + 2.4, SIZE, paint(Mat::Ink, 0.5));
}
