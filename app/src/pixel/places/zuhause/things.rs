//! The wind chime, the television and the daruma.

use super::*;

// Seconds the sumo match runs after switching on.
const MATCH_S: f64 = 7.0;

// The chime under the eaves; poked, it rings.
pub(super) fn chime(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("bell");
    let shake = if since < 3.0 {
        (since * 16.0).sin() * (-since).exp() * 0.9
    } else {
        0.0
    };
    let a = scene.springs.sign.x * 0.25 + shake;
    let (x, y) = (136.0, 15.0);
    line(c, &[x, 11.0, x, y + 2.0], 0.5, Mat::Ink, 0.5);
    oval(c, [x, y + 5.0, 4.6, 3.8], Mat::Glass, 0.85);
    rect(c, [x - 4.0, y + 7.0, 8.0, 0.9], Mat::Cyan, 0.6);
    point(c, x - 1.0, y + 4.4, Mat::Red, 0.5);
    point(c, x + 2.0, y + 5.0, Mat::Red, 0.5);

    // The clapper and its paper strip.
    let end = x + a.sin() * 6.0;
    line(c, &[x, y + 7.0, end, y + 13.0], 0.5, Mat::Ink, 0.5);
    #[rustfmt::skip]
    let strip = [
        end - 1.7, y + 13.0, end + 1.7, y + 13.0, end + 1.7 + a * 5.0, y + 23.0,
        end - 1.7 + a * 5.0, y + 23.0,
    ];
    area(c, &strip, Mat::Red, 0.62);
    if since < 2.6 {
        ringing(c, [x, y], since);
    }
}

// Notes leaving the chime one after another.
fn ringing(c: &mut Canvas, [x, y]: [f64; 2], since: f64) {
    for i in 0..3 {
        let i = f64::from(i);
        let p = (since * 0.7 - i * 0.2).clamp(0.0, 1.0);
        if !(p > 0.0 && p < 1.0) {
            continue;
        }
        let left = x + 6.0 + i * 5.0 + p * 6.0;
        let up = p * 9.0;
        #[rustfmt::skip]
        let note = [left, y + 8.0 - up, left, y + 4.0 - up, left + 2.0, y + 5.0 - up];
        line(c, &note, 0.7, Mat::Blue, 0.5);
    }
}

// The weather report; poked, a sumo match.
pub(super) fn tv(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("tv");
    let screen = [198.0, 52.0, 30.0, 21.0];
    rect(c, screen, Mat::Cyan, 0.66);
    if since < MATCH_S {
        rect(c, screen, Mat::Yellow, 0.55);
        sumo(c, since);
    } else {
        weather(c, scene.t);
    }
    rect(c, [199.0, 53.0, 9.0, 0.8], Mat::White, 0.95);

    // Its flicker on what is around.
    let flicker = 0.12 + (scene.t * 7.0).sin() * 0.03;
    c.glow([188.0, 76.0, 240.0, 98.0], |_, _| flicker);
}

// Two wrestlers push; in the end one is shoved out.
fn sumo(c: &mut Canvas, since: f64) {
    oval(c, [213.0, 71.0, 13.0, 3.0], Mat::Cream, 0.75);
    let push = (since * 5.0).sin() * 1.6;
    let out = if since > 4.0 {
        (since - 4.0) * 5.0
    } else {
        0.0
    };
    for s in [-1.0, 1.0] {
        let right = s > 0.0;
        let x = 213.0 + s * 4.6 + push + if right { out.min(8.0) } else { 0.0 };
        let y = 66.0 + if right { out.min(3.0) } else { 0.0 };
        oval(c, [x, y, 4.2, 4.4], Mat::Skin, 0.6);
        oval(c, [x, y - 5.6, 2.2, 2.3], Mat::Skin, 0.7);
        oval(c, [x, y - 7.6, 1.4, 1.0], Mat::Ink, 0.5);
        let belt = if right { Mat::Red } else { Mat::Blue };
        rect(c, [x - 4.0, y + 1.4, 8.0, 1.8], belt, 0.5);
    }
}

fn weather(c: &mut Canvas, t: f64) {
    oval(c, [205.0, 60.0, 4.0, 4.0], Mat::Yellow, 0.8);
    let drift = t.sin() * 0.5;
    oval(c, [217.0, 63.0 + drift, 5.0, 3.0], Mat::White, 0.9);
    oval(c, [221.0, 64.0 + drift, 4.0, 2.4], Mat::White, 0.85);
    for i in 0..3 {
        let i = f64::from(i);
        let fall = (t * 5.0 + i) % 3.0;
        #[rustfmt::skip]
        let drop = [214.0 + i * 4.0, 67.4 + fall, 213.4 + i * 4.0, 69.0 + fall];
        line(c, &drop, 0.6, Mat::Blue, 0.5);
    }
}

// The doll rocks when poked, and for a while has both eyes.
pub(super) fn daruma(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("daruma");
    let a = if since < 3.0 {
        (since * 9.0).sin() * (-since * 1.1).exp() * 0.6
    } else {
        0.0
    };
    let (sin, cos) = a.sin_cos();
    let rock = move |x: f64, y: f64| {
        let (dx, dy) = (x - 214.0, y - 97.0);
        (214.0 + dx * cos - dy * sin, 97.0 + dx * sin + dy * cos)
    };
    let mut disc = |round: [f64; 4], mat: Mat, light: f64| {
        c.oval(round, paint(mat, light).on(0), &rock);
    };
    disc([214.0, 89.6, 7.4, 7.6], Mat::Red, 0.5);
    disc([214.0, 88.0, 4.8, 4.0], Mat::Cream, 0.82);
    disc([212.0, 87.6, 1.4, 1.5], Mat::White, 1.0);
    disc([216.0, 87.6, 1.4, 1.5], Mat::White, 1.0);
    disc([212.0, 87.6, 0.8, 0.9], Mat::Ink, 0.5);
    if since < 12.0 {
        disc([216.0, 87.6, 0.8, 0.9], Mat::Ink, 0.5);
    }

    let brows = [[210.0, 85.0, 213.0, 85.8], [218.0, 85.0, 215.0, 85.8]];
    for brow in brows {
        c.stroke(&brow, 0.9, paint(Mat::Ink, 0.5).on(0), &rock);
    }
    let mouth = [211.0, 93.0, 214.0, 95.0, 217.0, 93.0];
    c.stroke(&mouth, 0.8, paint(Mat::Yellow, 0.7).on(0), &rock);
}
