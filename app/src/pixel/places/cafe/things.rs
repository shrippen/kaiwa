//! What is on the tables and the walls of the coffee house.

use super::*;

const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;

// A cup on its saucer at `(x, y)`, `k` large.
fn cup(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2], k: f64) {
    oval(c, [x, y, 3.0 * k, 0.9 * k], Mat::White, 0.95);
    bowl(c, [x, y], 0.5 * k, Mat::White, Mat::Wood);
    steam(c, scene.t + x, [x, y - 3.0 * k], scene.wind, 2);
}

pub(super) fn two_cups(c: &mut Canvas, scene: &Scene, [x, y, k]: [f64; 3]) {
    cup(c, scene, [x - 5.0 * k, y], k);
    cup(c, scene, [x + 5.0 * k, y], k);
}

pub(super) fn cup_and_cake(c: &mut Canvas, scene: &Scene, [x, y, k]: [f64; 3]) {
    cup(c, scene, [x - 6.0 * k, y], k);
    oval(c, [x + 4.0 * k, y, 4.0 * k, 1.2 * k], Mat::Cyan, 0.7);
    #[rustfmt::skip]
    let cake = [
        x + 2.0 * k, y - 0.4 * k, x + 3.0 * k, y - 4.0 * k, x + 6.0 * k, y - 4.0 * k,
        x + 7.0 * k, y - 0.4 * k,
    ];
    area(c, &cake, Mat::Yellow, 0.62);
    let icing = [x + 3.0 * k, y - 4.6 * k, 3.0 * k, 1.2 * k];
    rect(c, icing, Mat::Wood2, 0.4);
}

// The clock with its pendulum, showing the real time.
pub(super) fn clock(c: &mut Canvas, scene: &Scene) {
    let swing = (scene.t * 3.2).sin() * 0.42;
    rect(c, [220.0, 8.0, 13.0, 21.0], Mat::Wood, 0.4);
    oval(c, [226.5, 15.0, 5.0, 5.0], Mat::Cream, 0.82);
    let clock = scene.clock;
    let minutes = f64::from(clock.minute) / 60.0;
    let h = (f64::from(clock.hour % 12) + minutes) / 12.0 * TAU;
    let m = minutes * TAU;
    let hour = [226.5, 15.0, 226.5 + h.sin() * 2.6, 15.0 - h.cos() * 2.6];
    line(c, &hour, 0.8, Mat::Ink, 0.5);
    let minute = [226.5, 15.0, 226.5 + m.sin() * 4.0, 15.0 - m.cos() * 4.0];
    line(c, &minute, 0.5, Mat::Ink, 0.5);

    rect(c, [222.0, 21.4, 9.0, 7.0], Mat::Dark, 0.3);
    let (bx, by) = (226.5 + swing.sin() * 6.0, 21.0 + swing.cos() * 5.0);
    line(c, &[226.5, 21.0, bx, by], 0.5, Mat::Yellow, 0.7);
    oval(c, [bx, by, 1.3, 1.3], Mat::Yellow, 0.85);
}

// The record turns and notes rise; faster after a poke.
pub(super) fn disc(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let loud = scene.since("disc") < 7.0;
    oval(c, [184.0, 59.4, 9.0, 1.8], Mat::Ink, 0.5);
    oval(c, [184.0, 59.2, 3.0, 0.8], Mat::Red, 0.6);
    let a = t * if loud { 9.0 } else { 3.0 };
    let glint = (184.0 + a.cos() * 7.0, 59.4 + a.sin() * 1.3);
    point(c, glint.0, glint.1, Mat::White, 0.8);
    let other = (184.0 + (a + PI).cos() * 5.0, 59.4 + (a + PI).sin() * 1.0);
    point(c, other.0, other.1, Mat::Metal, 0.8);
    let arm = [
        195.0,
        56.0,
        193.0,
        57.4 + a.sin() * 0.3,
        188.6,
        58.4 + a.sin() * 0.4,
    ];
    line(c, &arm, 0.8, Mat::Metal, 0.8);
    rect(c, [194.4, 55.0, 2.0, 4.0], Mat::Metal, 0.6);

    let notes: usize = if loud { 6 } else { 2 };
    for (i, colour) in GOODS.into_iter().enumerate().take(notes) {
        let n = i as f64;
        let p = (t * 0.35 + n / notes as f64) % 1.0;
        let x = 186.0 + n * 3.0 - p * 10.0 + (p * 9.0 + n).sin() * 3.0;
        let y = 54.0 - p * 30.0;
        let mat = if loud { colour } else { Mat::Cream };
        line(c, &[x, y, x, y - 4.0, x + 2.0, y - 3.4], 0.6, mat, 0.8);
        oval(c, [x - 0.8, y, 1.2, 0.9], mat, 0.8);
    }
}

// The pane of the side window: an umbrella passes, or a kappa; rain at night.
pub(super) fn outside(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let passing = scene.event("umbrella") / UMBRELLA_S;
    if passing >= 0.0 {
        umbrella(c, t, -8.0 + passing * 90.0);
    }
    let since = scene.since("win");
    if since < 7.0 {
        kappa(c, -6.0 + since / 7.0 * 86.0);
    }
    if !c.light().sun {
        rain(c, t);
    }
    rect(c, [36.0, 0.0, 1.8, 29.0], Mat::Wood, 0.42);
}

fn umbrella(c: &mut Canvas, t: f64, x: f64) {
    let b = (t * 3.0).sin().abs() * 0.6;
    rect(c, [x - 7.0, 8.0 - b, 14.0, 2.4], Mat::Red, 0.56);
    rect(c, [x - 5.0, 6.0 - b, 10.0, 2.4], Mat::Red, 0.68);
    line(c, &[x, 9.0, x, 20.0], 0.8, Mat::Metal, 0.6);
    oval(c, [x, 16.0 - b, 3.4, 4.0], Mat::Skin, 0.6);
    oval(c, [x, 14.0 - b, 3.8, 2.6], Mat::Ink, 0.5);
    rect(c, [x - 5.0, 20.0 - b, 10.0, 12.0], Mat::Navy, 0.5);
}

fn kappa(c: &mut Canvas, x: f64) {
    oval(c, [x, 16.0, 6.0, 6.0], Mat::Leaf, 0.6);
    rect(c, [x - 6.0, 21.0, 12.0, 9.0], Mat::Leaf, 0.5);
    oval(c, [x, 10.6, 5.0, 1.5], Mat::Cyan, 0.9);
    for s in [-1.0, 1.0] {
        oval(c, [x + s * 2.4, 15.0, 1.2, 1.4], Mat::Ink, 0.5);
    }
    oval(c, [x, 18.4, 2.8, 1.4], Mat::Yellow, 0.7);
}

fn rain(c: &mut Canvas, t: f64) {
    for i in 0..22 {
        let n = f64::from(i);
        let x = hash(n) * 74.0;
        let y = (hash(n + 7.0) * 29.0 + t * (30.0 + f64::from(i % 4) * 5.0)) % 28.0;
        line(c, &[x, y, x - 0.8, y + 2.8], 0.5, Mat::Glass, 0.85);
    }
}
