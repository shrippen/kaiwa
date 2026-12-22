//! Fireworks, masks and the goldfish basin.

use super::*;

// Seconds a rocket climbs, and until its burst is over.
const CLIMB_S: f64 = 0.9;
const BURST_S: f64 = 2.8;
const SPARKS: u32 = 20;

// Two rockets of the event, then a cat of light if poked.
pub(super) fn fireworks(c: &mut Canvas, scene: &Scene) {
    if c.light().night {
        for k in 0..2 {
            rocket(c, scene, k);
        }
    }
    let since = scene.since("boom");
    if since < 4.0 {
        sky_cat(c, scene.t, since);
    }
}

// The `k`-th rocket, a new place and colour with every show.
fn rocket(c: &mut Canvas, scene: &Scene, k: u32) {
    let fire = scene.event("fire");
    if fire < 0.0 {
        return;
    }
    let age = fire - f64::from(k) * 2.4;
    if age < 0.0 {
        return;
    }
    let (turn, k) = (scene.turn(), k as usize);
    let cx = 104.0 + hash((turn * 3 + k) as f64) * 100.0;
    let cy = 12.0 + hash((turn + k * 5) as f64) * 14.0;
    if age < CLIMB_S {
        let way = age / CLIMB_S * (60.0 - cy);
        line(c, &[cx, 60.0 - way, cx, 63.0 - way], 0.7, Mat::Yellow, 0.95);
        return;
    }
    if age >= BURST_S {
        return;
    }
    let colour = GOODS[(turn * 3 + k * 2) % 7];
    burst(
        c,
        scene.t,
        [cx, cy],
        (age - CLIMB_S) / (BURST_S - CLIMB_S),
        colour,
    );
}

// Two rings of sparks, `p` 0..1 on their way out, falling and flickering at the end.
fn burst(c: &mut Canvas, t: f64, [cx, cy]: [f64; 2], p: f64, colour: Mat) {
    for i in 0..SPARKS {
        for share in [1.0, 0.6] {
            let a = f64::from(i) / f64::from(SPARKS) * TAU;
            let r = (1.0 - (1.0 - p).powf(3.0)) * 17.0 * share;
            if p > 0.7 && (f64::from(i) + (t * 12.0).floor()) % 2.0 != 0.0 {
                continue;
            }
            let mat = if share < 1.0 { Mat::Yellow } else { colour };
            let x = cx + a.cos() * r;
            let y = cy + a.sin() * r + p * p * 6.0;
            point(c, x, y, mat, 0.95 - p * 0.25);
        }
    }
}

// The head of a cat drawn in the sky; it sinks and flickers out.
fn sky_cat(c: &mut Canvas, t: f64, since: f64) {
    let p = (since * 1.5).clamp(0.0, 1.0);
    let z = (1.0 - (1.0 - p).powf(3.0)) * 1.25;
    let sink = (since - 2.0).max(0.0) * 2.0;
    if since >= 2.8 && (t * 14.0).floor() % 2.0 == 0.0 {
        return;
    }
    let mut draw = |points: &[f64], mat: Mat| {
        let placed: Vec<f64> = points
            .chunks_exact(2)
            .flat_map(|p| [130.0 + p[0] * z, 19.0 + p[1] * z + sink])
            .collect();
        line(c, &placed, 0.8, mat, 0.95);
    };

    #[rustfmt::skip]
    let head = [
        -10.0, -3.0, -9.0, -13.0, -4.0, -8.0, 4.0, -8.0, 9.0, -13.0, 10.0, -3.0, 8.0, 4.0,
        3.0, 8.0, -3.0, 8.0, -8.0, 4.0, -10.0, -3.0,
    ];
    draw(&head, Mat::Yellow);
    for m in [-1.0, 1.0] {
        draw(&[m * 5.4, -2.0, m * 3.8, -3.6, m * 2.2, -2.0], Mat::Orange);
        draw(&[m * 8.0, 2.0, m * 15.0, 0.6], Mat::Orange);
        draw(&[m * 8.0, 4.0, m * 15.0, 5.0], Mat::Orange);
        draw(&[0.0, 2.0, m * 1.8, 4.0], Mat::Red);
    }
}

// Four masks in a row above the apples; poked, they hop and wink in turn.
pub(super) fn masks(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("mask");
    let colours = [Mat::White, Mat::Red, Mat::Yellow, Mat::White];
    for (i, mat) in colours.into_iter().enumerate() {
        let n = i as f64;
        let hop = if since < 4.0 {
            (since * 6.0 + n).sin().abs() * -2.4
        } else {
            0.0
        };
        let (x, y) = (202.0 + n * 9.4, 60.0 + (n % 2.0) * 6.0 + hop);
        let winks = since < 4.0 && (since * 3.0).floor() % 4.0 == n;
        mask(c, [x, y], mat, winks);
        if i % 3 == 0 {
            for [u, v] in [[-3.0, 0.8], [3.0, 0.8], [0.0, -3.4]] {
                point(c, x + u, y + v, Mat::Red, 0.5);
            }
        }
    }

    rect(c, [194.0, 84.0, 46.0, 14.0], Mat::Wood, 0.55);
    rect(c, [194.0, 83.0, 46.0, 2.0], Mat::Wood, 0.76);
    for i in 0..5 {
        let x = 198.0 + f64::from(i) * 8.6;
        line(c, &[x, 83.0, x, 77.0], 0.8, Mat::Wood, 0.8);
        oval(c, [x, 75.6, 2.4, 2.4], Mat::Red, 0.56);
        point(c, x - 0.8, 74.8, Mat::White, 1.0);
    }
}

fn mask(c: &mut Canvas, [x, y]: [f64; 2], mat: Mat, winks: bool) {
    #[rustfmt::skip]
    let face = [
        x - 4.0, y - 3.0, x - 3.6, y - 7.0, x - 1.0, y - 4.4, x + 1.0, y - 4.4, x + 3.6, y - 7.0,
        x + 4.0, y - 3.0, x + 3.0, y + 3.0, x, y + 5.4, x - 3.0, y + 3.0,
    ];
    area(c, &face, mat, 0.7);
    for s in [-1.0, 1.0] {
        if winks && s > 0.0 {
            let lid = [x + 0.8, y - 0.6, x + 2.8, y - 0.6];
            line(c, &lid, 0.8, Mat::Ink, 0.5);
            continue;
        }
        rect(c, [x + s * 1.9 - 0.7, y - 1.6, 1.5, 1.7], Mat::Ink, 0.5);
    }
    point(c, x, y + 1.6, Mat::Red, 0.5);
}

// Goldfish in the water, glass floats above; poked, the fish leap one after another.
pub(super) fn basin(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let since = scene.since("fish");
    let ripple = move |x: f64, _| 0.72 + (x + t * 3.0).sin() * 0.06;
    rect(c, [98.4, 88.4, 33.0, 4.6], Mat::Cyan, ripple);
    for i in 0..6 {
        fish(c, t, since, i);
    }
    for i in 0..4 {
        let n = f64::from(i);
        let x = 101.0 + n * 8.0;
        let a = (t * 1.6 + n).sin() * 0.4 + scene.springs.cloth.x * 0.6;
        line(c, &[x, 53.0, x + a, 58.0], 0.4, Mat::Ink, 0.5);
        oval(c, [x + a, 61.4, 2.9, 3.2], Mat::Glass, 0.92);
        let inner = [x + a + (t * 2.0 + n).sin() * 0.8, 62.0, 1.2, 0.8];
        oval(c, inner, Mat::Orange, 0.55);
    }

    // The scoop dipping in.
    rect(c, [92.0, 84.0, 46.0, 1.6], Mat::Wood, 0.76);
    let dip = (t * 2.0).sin();
    let pole = [117.0, 78.0, 112.0, 84.0, 111.0, 88.0 + dip];
    line(c, &pole, 1.4, Mat::White, 0.85);
    oval(c, [110.0, 89.0 + dip, 2.6, 1.0], Mat::Red, 0.6);
}

fn fish(c: &mut Canvas, t: f64, since: f64, i: u32) {
    let n = f64::from(i);
    let p = t * (0.6 + n * 0.1) + n * 1.3;
    let x = 114.6 + p.sin() * 14.0;
    let mut y = 90.4 + (t * 2.0 + n).sin();
    let d = if p.cos() > 0.0 { 1.0 } else { -1.0 };
    if since < 3.0 {
        let q = (since * 1.1 - n * 0.25).clamp(0.0, 1.0);
        y -= (q * PI).sin() * 20.0;
    }
    let mat = if i == 3 { Mat::Ink } else { Mat::Orange };
    oval(c, [x, y, 1.9, 1.1], mat, 0.6);
    #[rustfmt::skip]
    let tail = [x - d * 1.4, y, x - d * 3.8, y - 1.4, x - d * 3.8, y + 1.4];
    area(c, &tail, mat, 0.7);
}
