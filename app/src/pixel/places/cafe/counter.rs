//! The counter in front of the person: siphon, melon soda, pudding, the old register,
//! the beckoning cat and a spoon.

use super::*;
use crate::pixel::canvas::{Shade, flat};

// Parts of the counter, lit at the edge like the figure.
const BOARD: u8 = 29;
const ON_IT: u8 = 30;
const PI: f64 = std::f64::consts::PI;

pub(super) fn over(c: &mut Canvas, scene: &Scene) {
    board(c);
    siphon(c, scene);
    soda(c, scene);
    pudding(c, scene.springs.own[0].x);
    register(c, scene);
    beckoning_cat(c, scene);
    line_on(c, &[92.0, 100.0, 100.0, 99.4], 0.9, Mat::Metal, 0.85);
    oval_on(c, [102.0, 99.4, 1.8, 0.9], Mat::Metal, 0.8);
}

// The shapes of what stands on the counter.
fn rect_on(c: &mut Canvas, area: [f64; 4], mat: Mat, light: f64) {
    c.rect(area, paint(mat, light).on(ON_IT));
}

fn area_on(c: &mut Canvas, points: &[f64], mat: Mat, light: f64) {
    c.fill(&[points], paint(mat, light).on(ON_IT), &flat);
}

fn oval_on(c: &mut Canvas, round: [f64; 4], mat: Mat, light: f64) {
    c.oval(round, paint(mat, light).on(ON_IT), &flat);
}

fn line_on(c: &mut Canvas, points: &[f64], width: f64, mat: Mat, light: f64) {
    c.stroke(points, width, paint(mat, light).on(ON_IT), &flat);
}

fn plank<S: Shade>(c: &mut Canvas, area: [f64; 4], mat: Mat, light: S) {
    c.rect(area, paint(mat, light).on(BOARD));
}

fn board(c: &mut Canvas) {
    let grain = |x: f64, y: f64| {
        let ring = if (y * 2.6 + (x * 0.05).sin() * 3.0).sin() > 0.8 {
            -0.08
        } else {
            0.0
        };
        0.52 - (y - 102.0) * 0.012 + ring
    };
    plank(c, [0.0, 102.0, 240.0, 18.0], Mat::Wood, grain);
    plank(c, [0.0, 101.0, 240.0, 2.0], Mat::Wood, 0.84);
    plank(c, [0.0, 103.0, 240.0, 0.8], Mat::Wood2, 0.3);
}

// The siphon: water climbs, coffee falls back.
fn siphon(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let step = t % 16.0;
    let up = if step < 5.0 {
        step / 5.0
    } else if step < 10.0 {
        1.0
    } else if step < 13.0 {
        1.0 - (step - 10.0) / 3.0
    } else {
        0.0
    };
    let x = 116.0;
    rect_on(c, [x - 9.0, 98.0, 18.0, 3.0], Mat::Wood2, 0.5);
    rect_on(c, [x + 7.0, 66.0, 1.4, 33.0], Mat::Metal, 0.6);
    rect_on(c, [x + 1.0, 79.0, 7.0, 1.4], Mat::Metal, 0.6);
    lower_flask(c, x, up, step > 10.0);
    rect_on(c, [x - 1.0, 79.0, 2.0, 7.0], Mat::Glass, 0.8);
    upper_flask(c, t, x, up);
    for (gx, gy, light) in [(3.4, 88.0, 1.0), (3.6, 69.0, 1.0), (3.6, 71.0, 0.9)] {
        point(c, x - gx, gy, Mat::White, light);
    }
    if step < 10.0 {
        burner(c, t, x);
    }

    if up <= 0.5 {
        return;
    }
    for i in 0..5 {
        let n = f64::from(i);
        let p = (t * 0.4 + n / 5.0) % 1.0;
        let at = x + (p * 7.0 + n).sin() * 2.4 + scene.wind * p * 10.0;
        point(c, at, 64.0 - p * 14.0, Mat::White, 0.95 - p * 0.5);
    }
}

// The round flask with what has not climbed yet.
fn lower_flask(c: &mut Canvas, x: f64, up: f64, brewed: bool) {
    oval_on(c, [x, 91.0, 6.0, 6.0], Mat::Glass, 0.7);
    let (mat, light) = if brewed {
        (Mat::Wood2, 0.4)
    } else {
        (Mat::Cyan, 0.7)
    };
    for cell in c.cells([x - 5.0, 91.0 - 5.0 + up * 9.0, x + 5.0, 96.4]) {
        if hypot(cell.x - x, cell.y - 91.0) < 5.0 {
            c.recast(cell.k, mat, light);
        }
    }
}

fn upper_flask(c: &mut Canvas, t: f64, x: f64, up: f64) {
    #[rustfmt::skip]
    let funnel = [
        x - 6.0, 66.0, x + 6.0, 66.0, x + 5.0, 76.0, x + 1.4, 80.0, x - 1.4, 80.0, x - 5.0,
        76.0,
    ];
    area_on(c, &funnel, Mat::Glass, 0.74);
    if up <= 0.1 {
        return;
    }
    let top = 78.0 - up * 9.0;
    for cell in c.cells([x - 4.6, top, x + 4.6, 79.0]) {
        if (cell.x - x).abs() < 4.6 - (cell.y - 75.0).max(0.0) {
            let foam = if cell.y < top + 1.2 { 0.3 } else { 0.0 };
            c.recast(cell.k, Mat::Wood2, 0.42 + foam);
        }
    }
    for i in 0..4 {
        let n = f64::from(i);
        let across = x - 3.0 + n * 2.0 + (t * 9.0 + n).sin();
        let down = top + 1.0 + (t * 6.0 + n * 2.0) % 6.0;
        point(c, across, down, Mat::Cream, 0.7);
    }
}

fn burner(c: &mut Canvas, t: f64, x: f64) {
    let f = (t * 17.0).sin() * 0.8;
    #[rustfmt::skip]
    let flame = [x - 1.6, 101.0, x + f * 0.5, 96.6, x + 1.6, 101.0];
    area_on(c, &flame, Mat::Orange, 0.7);
    rect_on(c, [x - 0.5, 99.6, 1.0, 1.4], Mat::Cyan, 0.7);
}

// Melon soda with ice cream and cherry; poked, the straw stirs it.
fn soda(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let since = scene.since("soda");
    let dip = if since < 1.4 {
        (since / 1.4 * PI).sin() * 6.0
    } else {
        0.0
    };
    let x = 149.0;
    let still_stirred = if since < 2.4 {
        (since * 16.0).sin() * (2.4 - since) * 0.8
    } else {
        0.0
    };
    let slosh = (t * 2.2).sin() * 0.3 + still_stirred;

    #[rustfmt::skip]
    let glass = [x - 6.0, 78.0, x + 6.0, 78.0, x + 4.6, 96.0, x - 4.6, 96.0];
    area_on(c, &glass, Mat::Glass, 0.82);
    #[rustfmt::skip]
    let drink = [x - 5.2, 81.0 + slosh, x + 5.2, 81.0 - slosh, x + 4.0, 95.0, x - 4.0, 95.0];
    area_on(c, &drink, Mat::Green, 0.62);
    bubbles(c, t, x, if since < 3.0 { 14 } else { 7 });
    rect_on(c, [x - 3.6, 84.0, 3.0, 3.0], Mat::White, 0.8);
    rect_on(c, [x + 0.6, 86.6, 3.0, 3.0], Mat::White, 0.74);
    oval_on(c, [x, 77.4 + dip * 0.4, 5.0, 3.8], Mat::White, 0.86);
    oval(c, [x - 1.4, 76.0 + dip * 0.4, 2.0, 1.2], Mat::White, 1.0);
    cherry(c, scene.wind, [x + 2.6, 72.6 + dip]);

    let straw = [x - 4.0, 80.0, x - 6.6, 69.0, x - 9.0, 68.0];
    line(c, &straw, 0.9, Mat::Red, 0.7);
    rect_on(c, [x - 1.0, 96.0, 2.0, 3.0], Mat::Glass, 0.7);
    rect_on(c, [x - 5.0, 99.0, 10.0, 1.6], Mat::Glass, 0.8);
}

fn bubbles(c: &mut Canvas, t: f64, x: f64, count: i32) {
    for i in 0..count {
        let n = f64::from(i);
        let p = (t * (0.5 + f64::from(i % 3) * 0.2) + n * 0.31) % 1.0;
        let across = x - 3.4 + (n * 2.3) % 7.0;
        point(c, across, 95.0 - p * 13.0, Mat::White, 0.95);
    }
}

fn cherry(c: &mut Canvas, wind: f64, [x, y]: [f64; 2]) {
    let stalk = [x, y - 1.4, x + 1.4, y - 5.6, x + 3.0 + wind, y - 6.6];
    line(c, &stalk, 0.6, Mat::Leaf, 0.4);
    oval_on(c, [x, y, 1.9, 1.9], Mat::Red, 0.56);
    point(c, x - 0.7, y - 0.7, Mat::White, 1.0);
}

// The pudding wobbles `j` to the side.
fn pudding(c: &mut Canvas, j: f64) {
    let x = 170.0;
    #[rustfmt::skip]
    let body = [x - 5.0 + j, 91.0, x + 5.0 + j, 91.0, x + 6.4, 99.0, x - 6.4, 99.0];
    area_on(c, &body, Mat::Yellow, 0.6);
    #[rustfmt::skip]
    let caramel = [
        x - 5.0 + j, 90.0, x + 5.0 + j, 90.0, x + 5.4 + j * 0.7, 93.0, x + 2.0 + j * 0.6,
        95.0, x - 1.0, 93.0, x - 4.0, 95.4, x - 5.6 + j * 0.7, 93.0,
    ];
    area_on(c, &caramel, Mat::Wood2, 0.5);
    oval_on(c, [x + j * 1.3, 89.0, 2.0, 1.4], Mat::White, 0.9);
    rect_on(c, [x - 10.0, 99.0, 20.0, 1.6], Mat::White, 0.7);
    line_on(c, &[x + 9.0, 99.0, x + 14.0, 97.0], 0.9, Mat::Metal, 0.8);
}

// The old cash register; its digits turn when the cat is poked.
fn register(c: &mut Canvas, scene: &Scene) {
    let x = 190.0;
    rect_on(c, [x - 1.0, 90.0, 20.0, 11.0], Mat::RedD, 0.6);
    #[rustfmt::skip]
    let keys = [x, 90.0, x + 3.0, 82.0, x + 15.0, 82.0, x + 18.0, 90.0];
    area_on(c, &keys, Mat::RedD, 0.76);
    for r in 0..2 {
        let r = f64::from(r);
        for i in 0..5 {
            let key = [
                x + 4.0 + f64::from(i) * 2.6 - r * 0.6,
                85.0 + r * 3.0,
                0.9,
                0.8,
            ];
            oval(c, key, Mat::Cream, 0.85);
        }
    }
    rect_on(c, [x + 3.0, 76.0, 12.0, 6.0], Mat::Metal, 0.4);
    let digits = if scene.since("neko") < 4.0 {
        Mat::Yellow
    } else {
        Mat::White
    };
    for i in 0..3 {
        let digit = [x + 4.4 + f64::from(i) * 3.4, 77.6, 2.2, 2.6];
        rect(c, digit, digits, 0.9);
    }
    rect_on(c, [x, 95.0, 18.0, 1.0], Mat::Yellow, 0.7);
    rect_on(c, [x + 7.0, 97.0, 4.0, 1.0], Mat::Yellow, 0.8);
}

// The beckoning cat: the paw waves, the bell follows, coins rain after a poke.
fn beckoning_cat(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("neko");
    let speed = if since < 4.0 { 9.0 } else { 2.6 };
    let a = (scene.t * speed).sin() * 3.0;
    let (x, y) = (224.0, 101.0);
    cat_sitting(c, [x, y]);
    let paw = (x + 8.0 + a * 0.3, y - 19.0 + a);
    let arm = [x + 5.0, y - 8.0, x + 8.0, y - 13.0, paw.0, paw.1];
    line_on(c, &arm, 3.0, Mat::White, 0.84);
    oval_on(c, [paw.0, paw.1, 2.0, 2.0], Mat::White, 0.9);
    rect_on(c, [x - 5.0, y - 11.0, 10.0, 1.4], Mat::Red, 0.6);
    let bell = x + scene.springs.bell.x * 2.0;
    oval_on(c, [bell, y - 9.0, 1.6, 1.6], Mat::Yellow, 0.85);
    #[rustfmt::skip]
    let plaque = [x - 4.0, y - 7.0, x + 1.0, y - 7.0, x + 1.0, y - 1.0, x - 4.0, y - 1.0];
    area_on(c, &plaque, Mat::Yellow, 0.7);
    if since < 3.0 {
        coins(c, since, [x, y]);
    }
}

fn cat_sitting(c: &mut Canvas, [x, y]: [f64; 2]) {
    oval_on(c, [x, y - 6.0, 6.4, 6.4], Mat::White, 0.74);
    oval_on(c, [x, y - 15.0, 6.0, 5.2], Mat::White, 0.8);
    for (s, light) in [(-1.0, 0.74), (1.0, 0.7)] {
        #[rustfmt::skip]
        let ear = [x + s * 6.0, y - 16.0, x + s * 5.4, y - 22.0, x + s * 1.6, y - 19.6];
        area_on(c, &ear, Mat::White, light);
    }
    point(c, x - 4.4, y - 19.4, Mat::Red, 0.7);
    point(c, x + 4.4, y - 19.4, Mat::Red, 0.7);
    for s in [-1.0, 1.0] {
        let eye = [x + s * 3.4, y - 15.0, x + s * 1.6, y - 15.8];
        line(c, &eye, 0.8, Mat::Ink, 0.5);
    }
    point(c, x, y - 13.4, Mat::Red, 0.6);
}

fn coins(c: &mut Canvas, since: f64, [x, y]: [f64; 2]) {
    for i in 0..12 {
        let n = f64::from(i);
        let p = since - n * 0.1;
        if p < 0.0 {
            continue;
        }
        let across = x + (hash(n) - 0.5) * 60.0 * p * 0.6;
        let down = y - 24.0 - 34.0 * p + 46.0 * p * p;
        if down < 101.0 {
            let w = (p * 12.0 + n).sin().abs() * 2.0 + 0.6;
            rect_on(c, [across, down, w, 2.4], Mat::Yellow, 0.85);
        }
    }
}
