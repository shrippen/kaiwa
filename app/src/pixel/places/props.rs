//! Things more than one place has: animals, clocks, plants, books, steam, lamps,
//! windows.

#![allow(dead_code)]

use super::*;
use crate::pixel::Clock;
use crate::pixel::crowd::Stance;

const HOURS: f64 = 12.0;
const TAU: f64 = std::f64::consts::TAU;

/// A sudden gust, from `at` on for `len`, else barely a breath. It comes back every
/// `every * RARER` seconds.
pub(in crate::pixel) fn gust(t: f64, every: f64, at: f64, len: f64) -> f64 {
    const RARER: f64 = 3.5;
    let p = t % (every * RARER);
    if p > at && p < at + len {
        ((p - at) / len * std::f64::consts::PI).sin() * (1.0 + 0.35 * (t * 9.0).sin())
    } else {
        0.06 * t.sin()
    }
}

/// A wave running along something soft: the `i`-th piece of it at time `t`.
pub(in crate::pixel) fn wave(i: f64, t: f64, w: f64) -> f64 {
    (t * 3.0 - i * 0.9).sin() * w
}

/// A wall clock of radius `r`. `turned` 0..1 spins the hands instead of the time.
pub(in crate::pixel) fn clock_face(
    c: &mut Canvas,
    [cx, cy, r]: [f64; 3],
    clock: Clock,
    turned: Option<f64>,
) {
    oval(c, [cx, cy, r + 1.0, r + 1.0], Mat::Dark, 0.4);
    oval(c, [cx, cy, r, r], Mat::White, 0.85);
    for i in 0..12 {
        let a = f64::from(i) / HOURS * TAU;
        let x = cx + a.sin() * (r - 1.0);
        point(c, x, cy - a.cos() * (r - 1.0), Mat::Ink, 0.5);
    }

    let m = turned.unwrap_or(f64::from(clock.minute) / 60.0);
    let h = turned.map_or_else(|| (f64::from(clock.hour % 12) + m) / HOURS, |now| now / 3.0);
    let hand = |c: &mut Canvas, turn: f64, length: f64, width: f64| {
        let (sin, cos) = (turn * TAU).sin_cos();
        let tip = [cx, cy, cx + sin * r * length, cy - cos * r * length];
        line(c, &tip, width, Mat::Ink, 0.5);
    };
    hand(c, h, 0.5, 0.9);
    hand(c, m, 0.76, 0.5);
}

/// The beckoning shop cat sitting at `(x, y)`. Jumps and says hello when the secret `cat`
/// is poked.
pub(in crate::pixel) fn cat(c: &mut Canvas, scene: &Scene, x: f64, y: f64) {
    cat_of(c, scene, [x, y], Mat::Cat);
}

/// Like [`cat`], with fur of another colour.
pub(in crate::pixel) fn cat_of(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2], mat: Mat) {
    let t = scene.t;
    let e = scene.since("cat");
    let jump = if e < 0.9 {
        (e / 0.9 * std::f64::consts::PI).sin() * 13.0
    } else {
        0.0
    };
    let squash = if e < 0.12 {
        2.0
    } else if e > 0.9 && e < 1.05 {
        1.6
    } else {
        0.0
    };
    let y_now = y - jump + squash;
    let breath = (t * 1.7).sin() * 0.3;
    let blink = t % 4.3 < 0.16 || (e > 1.0 && e < 2.2);
    let look = (scene.gaze_x * 1.4).clamp(-1.0, 1.0);

    cat_tail(c, scene, [x, y_now], mat);
    cat_body(c, [x, y_now], mat, [breath, look, t]);
    cat_face(c, x, y_now, blink, look);
    if e < 1.8 {
        c.say("にゃ！", x + 7.0, y_now - 31.0);
    }
}

fn cat_tail(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2], mat: Mat) {
    let mut p = (x - 5.0, y - 1.0);
    let mut a = 2.7;
    let mut tail = vec![p.0, p.1];
    for link in &scene.springs.cat_tail {
        a += -0.42 + link.x;
        p = (p.0 + f64::cos(a) * 2.6, p.1 + f64::sin(a) * -2.6);
        tail.extend([p.0, p.1]);
    }
    c.stroke(&tail, 1.8, paint(mat, 0.45).on(9), &flat);
}

fn cat_body(c: &mut Canvas, [x, y]: [f64; 2], mat: Mat, [br, look, t]: [f64; 3]) {
    let fur = |light| paint(mat, light).on(9);
    #[rustfmt::skip]
    let body = [[
        x - 6.0, y, x - 5.5, y - 7.0 - br, x - 1.0, y - 11.0 - br, x + 3.4, y - 9.0, x + 4.4, y,
    ]];
    c.fill(&body, fur(0.5), &flat);
    let head = [x + 1.0 + look * 0.7, y - 13.0 - br, 4.6, 3.9];
    c.oval(head, fur(0.56), &flat);

    // One ear twitches.
    let ear = if t % 6.1 < 0.25 { 1.0 } else { 0.0 };
    #[rustfmt::skip]
    let (left, right) = (
        [[
            x - 3.4 + look * 0.5, y - 15.0, x - 3.2 + look * 0.5 - ear, y - 20.0 + ear,
            x + 0.2, y - 16.4,
        ]],
        [[
            x + 2.0, y - 16.4, x + 5.2 + look * 0.5, y - 20.0, x + 5.4 + look * 0.5, y - 15.0,
        ]],
    );
    c.fill(&left, fur(0.5), &flat);
    c.fill(&right, fur(0.5), &flat);
}

fn cat_face(c: &mut Canvas, x: f64, y: f64, blink: bool, look: f64) {
    for s in [-1.0, 1.0] {
        if blink {
            let lid = [
                x + 1.0 + look + s * 2.2 - 0.8,
                y - 13.0,
                x + 1.0 + look + s * 2.2 + 0.6,
                y - 13.0,
            ];
            line(c, &lid, 0.6, Mat::Ink, 0.5);
            continue;
        }
        let eye = [x + 0.4 + look * 1.3 + s * 2.0, y - 14.0, 1.3, 1.7];
        rect(c, eye, Mat::EyeCat, 0.85);
        let pupil = x + 0.9 + look * 1.8 + s * 2.0;
        point(c, pupil, y - 13.4, Mat::Ink, 0.5);
    }
    point(c, x + 1.2 + look * 1.3, y - 11.8, Mat::Purple, 0.7);
    rect(c, [x - 1.4, y - 9.8, 5.0, 1.0], Mat::Red, 0.55);
    point(c, x + 1.2, y - 8.6, Mat::Yellow, 0.9);
}

/// A potted plant with its pot's top at `(x, y)`; `sway` bends the leaves.
pub(in crate::pixel) fn plant(c: &mut Canvas, [x, y]: [f64; 2], sway: f64, s: f64) {
    for i in 0..7 {
        let off = f64::from(i) - 3.0;
        let u = off * 0.42 + sway * (0.5 + off.abs() * 0.12);
        let length = (13.0 - off.abs() * 1.6) * s;
        let side = |turn: f64| {
            let (sin, cos) = (u + turn).sin_cos();
            [x + sin * length * 0.6, y - cos * length * 0.6]
        };
        let ([ax, ay], [bx, by]) = (side(-0.22), side(0.22));
        let (ex, ey) = (x + u.sin() * length, y - u.cos() * length);
        let leaf = [x - 1.0, y, ax, ay, ex, ey, bx, by];
        area(c, &leaf, Mat::Leaf, 0.42 + f64::from(i % 3) * 0.09);
    }
    #[rustfmt::skip]
    let pot = [
        x - 5.0 * s, y - 1.0, x + 5.0 * s, y - 1.0,
        x + 4.0 * s, y + 7.0 * s, x - 4.0 * s, y + 7.0 * s,
    ];
    area(c, &pot, Mat::Orange, 0.46);
    rect(c, [x - 5.6 * s, y - 1.6, 11.2 * s, 2.0], Mat::Orange, 0.6);
}

/// A row of books standing on `y`, `w` wide and about `h` high; `seed` picks them.
pub(in crate::pixel) fn books(c: &mut Canvas, [x, y, w, h]: [f64; 4], seed: f64) {
    let mut at = x;
    let mut i = 0.0;
    while at < x + w - 2.0 {
        let b = 1.8 + hash(i + seed) * 1.6;
        let tall = h * (0.7 + hash(i * 3.0 + seed) * 0.3);
        let cover = GOODS[(hash(i * 7.0 + seed) * 10.0).floor() as usize];
        rect(c, [at, y - tall, b, tall], cover, 0.48);
        if b > 2.6 {
            rect(c, [at + 0.6, y - tall + 1.4, b - 1.2, 0.8], Mat::Cream, 0.8);
        }
        at += b + 0.3;
        i += 1.0;
    }
}

/// `n` wisps rising from `(x, y)`, pushed by the wind `w`.
pub(in crate::pixel) fn steam(c: &mut Canvas, t: f64, [x, y]: [f64; 2], w: f64, n: u32) {
    for i in 0..n {
        let i = f64::from(i);
        let p = (t * 0.32 + i / f64::from(n)) % 1.0;
        let at = x + (p * 7.0 + i * 2.0).sin() * (1.0 + p * 2.0) + w * p * 7.0;
        let wisp = [at, y - p * 13.0, at + 0.7, y - p * 13.0 - 2.4];
        line(c, &wisp, 0.7, Mat::White, 0.95 - p * 0.35);
    }
}

/// A shaded lamp on a cord from `(x, top)`, swung by angle `a`. Returns where its light
/// starts.
pub(in crate::pixel) fn lamp(
    c: &mut Canvas,
    [cx, top]: [f64; 2],
    a: f64,
    cord: f64,
    shade: Mat,
) -> [f64; 2] {
    let (x, y) = (cx + a.sin() * cord, top + a.cos() * cord);
    line(c, &[cx, top, x, y], 0.6, Mat::Ink, 0.5);
    #[rustfmt::skip]
    let cone = [x - 3.0, y, x + 3.0, y, x + 8.0, y + 6.0, x - 8.0, y + 6.0];
    area(c, &cone, shade, 0.55);
    let (bulb, light) = if c.light().night {
        (Mat::White, 1.0)
    } else {
        (Mat::Metal, 0.6)
    };
    rect(c, [x - 7.0, y + 6.0, 14.0, 1.2], bulb, light);
    [x, y + 7.0]
}

/// A paper lantern of radius `r` hanging from `(x, y)`, with a letter of size 8 or `""`.
/// Returns its middle.
pub(in crate::pixel) fn lantern(
    c: &mut Canvas,
    [x, y]: [f64; 2],
    a: f64,
    r: f64,
    paper: Mat,
    letter: &str,
) -> [f64; 2] {
    let (cx, top) = (x + a.sin() * 6.0, y + 4.0 + a.cos() * 2.0);
    line(c, &[x, y, cx, top], 0.6, Mat::Ink, 0.5);
    rect(c, [cx - r * 0.5, top, r, 1.6], Mat::Ink, 0.5);
    let ribs = move |u: f64, v: f64| {
        let rib = if (v - top).floor() % 3.0 != 0.0 {
            0.66
        } else {
            0.5
        };
        rib - (u - cx).abs() / r * 0.12
    };
    let body = [cx, top + 1.5 + r * 1.15, r, r * 1.2];
    c.oval(body, paint(paper, ribs), &flat);
    rect(
        c,
        [cx - r * 0.5, top + 1.4 + r * 2.3, r, 1.4],
        Mat::Ink,
        0.5,
    );
    if !letter.is_empty() {
        let ink = paint(Mat::Ink, 0.5);
        c.text(letter, cx - 4.0, top + r * 0.55, 8.0, ink);
    }
    [cx, top + r]
}

/// A window with a street behind it; `seed` picks the houses.
pub(in crate::pixel) fn pane(c: &mut Canvas, [x, y, w, h]: [f64; 4], seed: f64) {
    rect(c, [x - 2.0, y - 2.0, w + 4.0, h + 4.0], Mat::Wood, 0.55);
    rect(c, [x, y, w, h], Mat::Sky, move |_, v| (v - y) / h);
    let mut i = 0.0;
    while i * 11.0 < w - 4.0 {
        let high = h * (0.24 + hash(i + seed) * 0.32);
        let left = x + i * 11.0;
        let wide = (x + w - left).min(10.0);
        let wall = 0.36 + hash(i * 2.0 + seed) * 0.26;
        rect(c, [left, y + h - high, wide, high], Mat::House, wall);
        let mut k = 0.0;
        while k < high / 6.0 - 1.0 {
            if hash(i * 5.0 + k + seed) > 0.4 && wide > 7.0 {
                let at = [left + 2.0 + (k % 2.0) * 3.0, y + h - high + 2.0 + k * 6.0];
                rect(c, [at[0], at[1], 2.4, 2.8], Mat::Win, 0.6);
            }
            k += 1.0;
        }
        i += 1.0;
    }
}

/// A round thing of radius `r`, lit from the upper left.
pub(in crate::pixel) fn ball(c: &mut Canvas, [x, y, r]: [f64; 3], mat: Mat, light: f64) {
    let lit = move |u: f64, v: f64| light + (y - v) / r * 0.1 - (u - x) / r * 0.06;
    c.oval([x, y, r, r], paint(mat, lit), &flat);
}

/// A rice bowl or cup standing on `(x, y)`, `k` times as large as 8 dots wide.
pub(in crate::pixel) fn bowl(c: &mut Canvas, [x, y]: [f64; 2], k: f64, china: Mat, fill: Mat) {
    #[rustfmt::skip]
    let body = [
        x - 4.0 * k, y - 3.4 * k, x + 4.0 * k, y - 3.4 * k, x + 2.4 * k, y, x - 2.4 * k, y,
    ];
    area(c, &body, china, 0.5);
    oval(c, [x, y - 3.4 * k, 4.0 * k, 1.3 * k], fill, 0.8);
}

/// Sunlight thrown down and aside by the window `[x, y, w, h]`. None at night.
pub(in crate::pixel) fn sun_in(c: &mut Canvas, [x, y, w, h]: [f64; 4]) {
    if c.light().night {
        return;
    }
    let slant = c.light().slant;
    c.glow([x - 10.0, y + h, 240.0, 118.0], |u, v| {
        let down = v - y - h;
        let left = x + down * slant;
        let lit = u > left && u < left + w && (u - left - w / 2.0).abs() > 0.9;
        if lit { 0.85 - down / 110.0 } else { 0.0 }
    });
}

/// The scale of a figure whose eyes are `eyes` above its soles on the back wall, seen
/// from `depth`.
pub(in crate::pixel) fn seat_scale(eyes: f64, depth: f64) -> f64 {
    // Eye line and soles of a figure at scale 1.
    const EYES_TO_SOLES: f64 = 752.0 * 0.3 - 192.0 * 0.3;
    eyes / depth / EYES_TO_SOLES
}

/// Somebody sitting on something a place draws itself: `hips` on the stage, `k` the
/// figure's scale. The legs are the place's to draw.
pub(in crate::pixel) fn seated(folk: Folk, (x, y): (f64, f64), k: f64) -> Folk {
    // From the hips down to the soles the figure would stand on.
    const HIPS_UP: f64 = (752.0 - 500.0) * 0.3;
    Folk {
        stance: Stance::Sitting(0.0),
        screen: Some([x, y + HIPS_UP * k, k]),
        ..folk
    }
}
