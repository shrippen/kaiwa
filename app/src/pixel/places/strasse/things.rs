//! The things on the street corner: shrine, van, awning, post box, mirror, light.

use super::*;

const TAU: f64 = std::f64::consts::TAU;

// The gate on its steps at the end of the lane, around its foot.
pub(super) fn gate(c: &mut Canvas) {
    for i in 0..5 {
        let n = f64::from(i);
        let step = [-13.0 + n, -2.6 * (n + 1.0), 26.0 - n * 2.0, 2.7];
        rect(c, step, Mat::Metal, 0.72 - n * 0.05);
    }
    rect(c, [-11.0, -46.0, 3.6, 33.0], Mat::Red, 0.52);
    rect(c, [7.4, -46.0, 3.6, 33.0], Mat::Red, 0.52);
    rect(c, [-13.0, -39.0, 26.0, 3.0], Mat::Red, 0.5);
    #[rustfmt::skip]
    let beam = [-18.0, -50.0, 18.0, -50.0, 16.0, -45.0, -16.0, -45.0];
    area(c, &beam, Mat::Red, 0.6);
    rect(c, [-18.0, -52.0, 36.0, 2.6], Mat::Dark, 0.4);
}

// The sacred rope with its paper; poked, the fox peeps out.
pub(super) fn shrine(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("tori");
    if since < 6.0 {
        fox(c, since);
    }
    let y = 70.0 + scene.springs.wire.x;
    #[rustfmt::skip]
    let rope = [151.0, 68.0, 154.0, y, 157.0, 68.0, 160.0, y, 162.0, 68.0];
    line(c, &rope, 0.8, Mat::Cream, 0.9);
    let sway = scene.springs.cloth.x;
    for i in 0..2 {
        let x = 154.0 + f64::from(i) * 6.0;
        let paper = [x, 70.0, x + sway, 72.0, x - 0.8 + sway * 1.6, 74.0];
        line(c, &paper, 0.9, Mat::White, 1.0);
    }
}

fn fox(c: &mut Canvas, since: f64) {
    let p = ((since / 6.0).clamp(0.0, 1.0) * PI).sin();
    let (x, y) = (156.0, 80.0 - (p * 2.0).min(1.0) * 5.0);
    for i in 0..3 {
        let i = f64::from(i);
        let a = -0.7 + i * 0.7 + (since * 5.0 + i).sin() * 0.2;
        let (sin, cos) = a.sin_cos();
        #[rustfmt::skip]
        let tail = [
            x - 2.0, y + 3.0, x + sin * 11.0 - 2.0, y - cos * 9.0, x + sin * 13.0,
            y - cos * 12.0, x + sin * 11.0 + 3.0, y - cos * 8.0, x + 3.0, y + 3.0,
        ];
        area(c, &tail, Mat::Orange, 0.6);
        let tip = [x + sin * 12.0, y - cos * 11.0, 1.6, 1.8];
        oval(c, tip, Mat::White, 1.0);
    }
    #[rustfmt::skip]
    let head = [
        x - 4.0, y - 3.0, x - 4.0, y - 8.0, x - 1.4, y - 5.0, x + 1.4, y - 5.0, x + 4.0,
        y - 8.0, x + 4.0, y - 3.0, x, y + 4.0,
    ];
    area(c, &head, Mat::Orange, 0.7);
    #[rustfmt::skip]
    let muzzle = [x - 2.4, y, x + 2.4, y, x, y + 4.0];
    area(c, &muzzle, Mat::White, 1.0);
    point(c, x - 1.8, y - 2.0, Mat::Ink, 0.5);
    point(c, x + 1.6, y - 2.0, Mat::Ink, 0.5);
}

// The small van: it shakes while under way, its tail lamps lit until it is far up.
pub(super) fn van(c: &mut Canvas, t: f64, since: f64, gone: f64) {
    let b = if since >= 0.0 {
        (t * 22.0).sin() * 0.12
    } else {
        0.0
    };
    for s in [-1.0, 1.0] {
        rect(c, [s * 5.6 - 1.4, -2.6, 2.8, 2.6], Mat::Ink, 0.5);
    }
    rect(c, [-7.4, -18.0 + b, 14.8, 16.0], Mat::White, 0.76);
    rect(c, [-6.2, -16.6 + b, 12.4, 6.0], Mat::Glass, 0.6);
    rect(c, [-7.4, -8.0 + b, 14.8, 1.0], Mat::Metal, 0.6);
    let lamp = if since >= 0.0 && gone < 0.98 {
        Mat::Red
    } else {
        Mat::RedD
    };
    for s in [-1.0, 1.0] {
        rect(c, [s * 6.0 - 1.0, -7.0 + b, 2.0, 2.4], lamp, 0.6);
    }
    rect(c, [-2.4, -5.6 + b, 4.8, 2.0], Mat::Yellow, 0.8);
    rect(c, [-7.4, -2.6 + b, 14.8, 1.0], Mat::Dark, 0.4);
}

// Crates of fruit with their price cards.
pub(super) fn crates(c: &mut Canvas) {
    for (x, fruit) in [
        (157.0, Mat::Orange),
        (171.0, Mat::Red),
        (197.0, Mat::Yellow),
        (208.0, Mat::Green),
    ] {
        #[rustfmt::skip]
        let tray = [x, 90.0, x + 12.0, 90.0, x + 13.0, 96.0, x - 1.0, 96.0];
        area(c, &tray, Mat::Wood, 0.7);
        for r in 0..2 {
            let r = f64::from(r);
            for j in 0..4 {
                let one = [x + 1.8 + f64::from(j) * 2.9, 91.0 + r * 2.6, 1.6, 1.6];
                oval(c, one, fruit, 0.6 + r * 0.06);
            }
        }
        rect(c, [x - 1.0, 96.0, 14.0, 6.0], Mat::Wood, 0.54);
        rect(c, [x - 1.0, 98.6, 14.0, 0.7], Mat::Wood, 0.34);
        rect(c, [x + 3.0, 85.6, 6.0, 4.0], Mat::White, 0.92);
        rect(c, [x + 4.0, 87.0, 4.0, 0.8], Mat::Ink, 0.5);
    }
}

pub(super) fn awning(c: &mut Canvas, scene: &Scene) {
    for i in 0..12 {
        let n = f64::from(i);
        let x = 151.0 + n * 6.1;
        let q = scene.springs.cloth.x * 0.6 + wave(n, scene.t, 0.2);
        let mat = if i % 2 != 0 { Mat::White } else { Mat::Red };
        #[rustfmt::skip]
        let cloth = [x + 1.4, 53.0, x + 7.4, 53.0, x + 6.1, 60.0, x, 60.0];
        area(c, &cloth, mat, 0.66);
        #[rustfmt::skip]
        let flap = [
            x, 60.0, x + 6.1, 60.0, x + 6.1 + q, 62.6, x + 3.0 + q, 64.0, x + q, 62.6,
        ];
        area(c, &flap, mat, 0.5);
    }
}

// The flag for shaved ice.
pub(super) fn ice_flag(c: &mut Canvas, scene: &Scene) {
    let a = scene.springs.cloth.x * 1.6;
    #[rustfmt::skip]
    let flag = [211.0, 66.0, 220.0, 66.0, 220.0 + a, 80.0, 211.0 + a, 80.0];
    area(c, &flag, Mat::White, 0.92);
    #[rustfmt::skip]
    let foot = [
        211.0 + a * 0.8, 76.0, 220.0 + a * 0.8, 76.0, 220.0 + a, 80.0, 211.0 + a, 80.0,
    ];
    area(c, &foot, Mat::Cyan, 0.66);
    c.text("氷", 211.4 + a * 0.5, 66.6, 8.0, paint(Mat::Red, 0.5));
}

// Cloths on a line upstairs, and fruit drying under the eaves.
pub(super) fn washing(c: &mut Canvas, scene: &Scene) {
    let cloth = scene.springs.cloth.x;
    let sag = 28.6 + scene.springs.wire.x * 0.4;
    line(
        c,
        &[156.0, 28.0, 186.0, sag, 219.0, 28.0],
        0.4,
        Mat::Ink,
        0.5,
    );
    let towels = [Mat::White, Mat::Red, Mat::Cyan, Mat::Yellow, Mat::White];
    for (i, mat) in towels.into_iter().enumerate() {
        let n = i as f64;
        let x = 161.0 + n * 11.0;
        let q = cloth * 1.3 + wave(n, scene.t, 0.3);
        let low = 36.0 + (i % 2) as f64;
        #[rustfmt::skip]
        let towel = [x, 28.4, x + 7.0, 28.4, x + 7.0 + q, low, x + q, low];
        area(c, &towel, mat, 0.7);
    }
    for i in 0..4 {
        let x = 200.0 + f64::from(i) * 5.0;
        rect(c, [x - 1.6, 34.4, 3.6, 3.0], Mat::Orange, 0.46);
        let mat = if i % 2 != 0 { Mat::Red } else { Mat::Purple };
        oval(c, [x + cloth * 0.2, 33.0, 2.2, 1.8], mat, 0.66);
    }
}

pub(super) fn bike(c: &mut Canvas) {
    for s in [-1.0, 1.0] {
        let rim: Vec<f64> = (0..=14)
            .flat_map(|i| {
                let a = f64::from(i) / 14.0 * TAU;
                [s * 5.4 + a.cos() * 3.4, -3.4 + a.sin() * 3.4]
            })
            .collect();
        line(c, &rim, 0.55, Mat::Ink, 0.5);
    }
    #[rustfmt::skip]
    let frame = [-5.4, -3.4, -3.0, -8.6, 3.4, -8.2, 0.0, -3.4, -5.4, -3.4];
    line(c, &frame, 0.7, Mat::Cyan, 0.56);
    line(c, &[-3.0, -8.6, 0.0, -3.4], 0.7, Mat::Cyan, 0.56);
    let fork = [5.4, -3.4, 4.0, -10.0, 2.4, -10.4];
    line(c, &fork, 0.7, Mat::Cyan, 0.56);
    rect(c, [-4.6, -9.8, 3.6, 1.0], Mat::Dark, 0.4);
    rect(c, [4.0, -9.4, 4.0, 3.0], Mat::Wood, 0.66);
}

pub(super) fn flower_pot(c: &mut Canvas, lean: f64, bloom: Mat) {
    #[rustfmt::skip]
    let pot = [-1.7, -3.0, 1.7, -3.0, 1.2, 0.0, -1.2, 0.0];
    area(c, &pot, Mat::Orange, 0.46);
    for k in 0..4 {
        let leaf = [
            -1.4 + f64::from(k) + lean * 0.1,
            -4.0 - f64::from(k % 2),
            1.2,
            1.2,
        ];
        oval(c, leaf, Mat::Leaf, 0.5);
    }
    oval(c, [lean * 0.1, -5.6, 1.1, 1.1], bloom, 0.7);
}

// The old round post box; somebody lives in its slot.
pub(super) fn post_box(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("box");
    let (x, y) = (192.0, 101.0);
    rect(c, [x - 1.4, y - 8.0, 3.0, 10.0], Mat::Red, 0.4);
    let round = move |u: f64, _| 0.58 - (u - x) * 0.016;
    rect(c, [x - 7.0, y - 26.0, 14.0, 19.0], Mat::Red, round);
    rect(c, [x - 7.6, y - 27.4, 15.2, 2.0], Mat::Red, 0.68);
    rect(c, [x - 5.0, y - 22.0, 10.0, 1.8], Mat::Ink, 0.5);
    c.text("〒", x - 4.0, y - 19.6, 8.0, paint(Mat::White, 0.95));
    if since >= 5.0 {
        return;
    }

    // The cat looks out of the slot.
    let p = 1.0_f64.min(since * 2.0).min((5.0 - since) * 2.0);
    oval(c, [x, y - 21.6 - p * 1.6, 3.6, 2.6 * p], Mat::Cat, 0.6);
    point(c, x - 1.6, y - 22.4 - p, Mat::EyeCat, 0.9);
    point(c, x + 1.4, y - 22.4 - p, Mat::EyeCat, 0.9);
    #[rustfmt::skip]
    let ears = [
        [x - 3.4, y - 23.4, x - 3.0, y - 26.0 - p, x - 1.0, y - 24.4],
        [x + 1.0, y - 24.4, x + 3.0, y - 26.0 - p, x + 3.4, y - 23.4],
    ];
    for ear in ears {
        area(c, &ear, Mat::Cat, 0.5);
    }
    if since < 3.0 {
        c.say("にゃ", x + 6.0, y - 42.0);
    }
}

// The convex mirror at the corner; poked, somebody waves in it.
pub(super) fn mirror(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("mirror");
    let a = scene.springs.sign.x * 0.3;
    oval(c, [110.0 + a, 32.0, 9.4, 9.4], Mat::Orange, 0.58);
    let sky = |_, y: f64| ((y - 24.0) / 14.0).clamp(0.0, 1.0);
    c.oval([110.0 + a, 32.0, 7.8, 7.8], paint(Mat::Sky, sky), &flat);
    rect(c, [104.6, 35.0, 11.0, 2.4], Mat::House, 0.5);
    oval(c, [110.0, 40.0, 5.4, 2.6], Mat::Road, 0.5);

    if since >= 5.0 {
        let p = (scene.t % 60.0) / 6.0;
        if p < 1.0 {
            rect(c, [104.0 + p * 11.0, 36.0, 2.6, 1.6], Mat::Red, 0.6);
        }
        return;
    }
    oval(c, [110.0, 33.0, 3.0, 3.2], Mat::Skin, 0.7);
    oval(c, [110.0, 31.0, 3.4, 2.0], Mat::Wood2, 0.5);
    #[rustfmt::skip]
    let shirt = [105.0, 39.6, 107.0, 36.6, 113.0, 36.6, 115.0, 39.6];
    area(c, &shirt, Mat::Yellow, 0.6);
    let u = (since * 11.0).sin() * 1.6;
    line(c, &[113.0, 37.0, 115.6 + u, 31.6], 1.4, Mat::Yellow, 0.6);
    point(c, 109.0, 33.0, Mat::Ink, 0.5);
    point(c, 111.4, 33.0, Mat::Ink, 0.5);
}

// Red while nobody crosses; poked, both little people dance.
pub(super) fn traffic_light(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let go = scene.event("child") >= 0.0;
    let dance = scene.since("light") < 6.0;
    let green = go || dance;
    rect(c, [207.0, 16.0, 14.0, 30.0], Mat::Dark, 0.36);
    let (stop, stop_light) = if go && !dance {
        (Mat::Ink, 0.5)
    } else {
        (Mat::Red, 0.62)
    };
    rect(c, [209.0, 18.0, 10.0, 12.0], stop, stop_light);
    let (walk, walk_light) = if green {
        (Mat::Teal, 0.64)
    } else {
        (Mat::Ink, 0.5)
    };
    rect(c, [209.0, 32.0, 10.0, 12.0], walk, walk_light);

    let step = (t * if dance { 14.0 } else { 7.0 }).sin() * 1.6;
    let arms = if dance { Arms::Up } else { Arms::Down };
    if !go || dance {
        figurine(c, 24.0, if dance { step } else { 0.4 }, arms);
    }
    if green {
        figurine(c, 38.0, step, arms);
    }
    if dance {
        notes(c, t);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Arms {
    Down,
    Up,
}

// The little person of the light, legs `s` apart.
fn figurine(c: &mut Canvas, y: f64, s: f64, arms: Arms) {
    let x = 214.0;
    oval(c, [x, y - 3.4, 1.2, 1.2], Mat::White, 0.95);
    rect(c, [x - 0.9, y - 2.0, 2.0, 3.6], Mat::White, 0.95);
    line(c, &[x, y + 1.4, x - s, y + 4.4], 0.9, Mat::White, 0.95);
    line(c, &[x, y + 1.4, x + s, y + 4.4], 0.9, Mat::White, 0.95);
    if arms == Arms::Up {
        let up = [x - 3.0, y - 2.0 - s, x, y - 1.0, x + 3.0, y - 2.0 + s];
        line(c, &up, 0.9, Mat::White, 0.95);
    }
}

// Notes rising beside the light.
fn notes(c: &mut Canvas, t: f64) {
    for (i, colour) in GOODS.into_iter().enumerate().take(3) {
        let x = 198.0 - i as f64 * 6.0;
        let fall = (t * 9.0 + i as f64 * 7.0) % 18.0;
        let note = [x, 34.0 - fall, x, 30.0 - fall, x + 2.0, 31.0 - fall];
        line(c, &note, 0.8, colour, 0.6);
    }
}
