//! The things one can poke: the melon, the scale and the lot drum.

use crate::pixel::canvas::{Canvas, flat, paint};
use crate::pixel::look::Mat;
use crate::pixel::places::{GOODS, area, line, oval, point, rect};
use crate::pixel::scene::Scene;

const TAU: f64 = std::f64::consts::TAU;

/// Something round of radius `r`, lit from the upper left.
pub(super) fn round(c: &mut Canvas, [x, y]: [f64; 2], r: f64, mat: Mat, light: f64) {
    let lit = move |u: f64, v: f64| light + (y - v) / r * 0.1 - (u - x) / r * 0.06;
    c.oval([x, y, r, r], paint(mat, lit), &flat);
}

/// The melon; poked, it shakes and splits in two.
pub(super) fn melon(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("fruit");
    let (x, y) = (129.0, 75.4);
    if e > 0.5 && e < 6.0 {
        split_melon(c, [x, y], e);
        return;
    }

    let shake = if e < 0.5 { (e * 40.0).sin() } else { 0.0 };
    let x = x + shake;
    oval(c, [x, y, 8.4, 7.8], Mat::Leaf, 0.42);
    for i in -1..=1 {
        let n = f64::from(i);
        #[rustfmt::skip]
        let stripe = [
            x + n * 3.0, y - 7.0, x + n * 5.0, y, x + n * 3.0, y + 7.0,
        ];
        line(c, &stripe, 1.4, Mat::Dark, 0.3);
    }
    oval(c, [x - 3.0, y - 3.6, 1.4, 1.0], Mat::White, 0.9);
    let stalk = [x, y - 7.0, x + 1.6, y - 10.0, x + 3.4, y - 9.4];
    line(c, &stalk, 0.8, Mat::Leaf, 0.6);
}

// Two halves with their seeds, and a few that fly.
fn split_melon(c: &mut Canvas, [x, y]: [f64; 2], e: f64) {
    let apart = ((e - 0.5) * 3.0).clamp(0.0, 1.0) * 5.0;
    for s in [-1.0, 1.0] {
        let half = x + s * (apart + 1.0);
        oval(c, [half, y, 7.0, 7.4], Mat::Leaf, 0.4);
        oval(c, [half - s, y, 5.8, 6.4], Mat::White, 0.8);
        oval(c, [half - s * 1.4, y, 5.2, 5.6], Mat::Red, 0.6);
        for i in 0..4 {
            let seed = half - 2.0 + f64::from(i) * 1.6;
            let down = y - 1.6 + f64::from(i % 2) * 3.0;
            point(c, seed, down, Mat::Ink, 0.5);
        }
    }

    let p = (e - 0.5) * 1.6;
    if p >= 1.0 {
        return;
    }
    for i in 0..6 {
        let across = x + (f64::from(i) - 2.5) * p * 7.0;
        let down = y - 8.0 - (p * std::f64::consts::PI).sin() * 9.0 + p * 8.0;
        point(c, across, down, Mat::Red, 0.7);
    }
}

/// The hanging scale, its pan `pan` out of rest; poked, a fish lands in it.
pub(super) fn scale(c: &mut Canvas, scene: &Scene, pan: f64) {
    let e = scene.since("balance");
    let bounce = if e < 3.0 {
        (e * 14.0).sin() * (-e).exp() * 3.0
    } else {
        0.0
    };
    let h = pan * 0.5 + bounce;
    let x = 156.0;

    line(c, &[x, 9.0, x, 58.0], 0.5, Mat::Ink, 0.5);
    oval(c, [x, 63.0, 5.6, 5.6], Mat::Metal, 0.6);
    oval(c, [x, 63.0, 4.4, 4.4], Mat::White, 0.92);
    let a = -1.2 + h * 0.35 + if e < 3.0 { 1.4 } else { 0.0 };
    let needle = [x, 63.0, x + a.sin() * 3.6, 63.0 - a.cos() * 3.6];
    line(c, &needle, 0.8, Mat::Red, 0.5);
    for s in [-1.0, 1.0] {
        let chain = [x, 68.0, x + s * 8.0, 76.0 + h];
        line(c, &chain, 0.5, Mat::Ink, 0.5);
    }
    #[rustfmt::skip]
    let dish = [
        x - 9.0, 76.0 + h, x + 9.0, 76.0 + h, x + 6.0, 79.0 + h, x - 6.0, 79.0 + h,
    ];
    area(c, &dish, Mat::Metal, 0.7);
    if e >= 6.0 {
        return;
    }

    oval(c, [x, 74.0 + h, 5.6, 2.2], Mat::Cyan, 0.6);
    let flap = 71.0 + h + (e * 20.0).sin();
    let fin = [x + 4.0, 74.0 + h, x + 9.0, flap, x + 9.0, 77.0 + h];
    area(c, &fin, Mat::Cyan, 0.5);
    point(c, x - 3.4, 73.4 + h, Mat::Ink, 0.5);
}

/// The lot drum; poked, it turns and lets a golden ball fall.
pub(super) fn drum(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("wheel");
    let a = if e < 3.0 { e * 9.0 } else { 0.0 };
    let (x, y) = (221.0, 74.0);
    for (r, mat, light) in [(10.0, Mat::Red, 0.52), (7.0, Mat::Yellow, 0.6)] {
        let mut hexagon = [0.0; 12];
        for (i, corner) in hexagon.chunks_exact_mut(2).enumerate() {
            let turn = a + i as f64 / 6.0 * TAU;
            corner.copy_from_slice(&[x + turn.cos() * r, y + turn.sin() * r]);
        }
        area(c, &hexagon, mat, light);
    }
    c.text("福", x - 4.0, y - 4.6, 8.5, paint(Mat::Red, 0.4));
    let crank = [x, y, x + a.cos() * 11.0, y + a.sin() * 11.0];
    line(c, &crank, 1.2, Mat::Metal, 0.8);
    let knob = [x + a.cos() * 12.0, y + a.sin() * 12.0, 1.6, 1.6];
    oval(c, knob, Mat::White, 0.9);
    rect(c, [x - 1.4, y + 9.0, 3.0, 4.0], Mat::Wood, 0.5);

    if e > 2.4 && e < 8.0 {
        prize(c, [x, y], e);
    }
    c.text("くじ", 213.0, 91.0, 7.5, paint(Mat::Red, 0.5));
}

// The ball drops and bounces; a jackpot with confetti.
fn prize(c: &mut Canvas, [x, y]: [f64; 2], e: f64) {
    let k = e - 2.4;
    let p = (k * 2.0).min(1.0);
    let bounce = (k * 7.0).sin().abs() * 5.0 * (-k).exp();
    let ball = y + 10.0 + p * 15.0 - bounce;
    oval(c, [x - 4.0 * p, ball, 2.0, 2.0], Mat::Yellow, 0.95);
    if e >= 6.0 {
        return;
    }

    c.say("大当たり", 188.0, 40.0);
    for i in 0..12 {
        let n = f64::from(i);
        let across = x + (n * 2.1).cos() * k * 14.0;
        let down = y - 12.0 + (n * 1.7).sin() * 9.0 + k * k * 5.0;
        rect(c, [across, down, 1.5, 1.2], GOODS[i as usize % 9], 0.7);
    }
}
