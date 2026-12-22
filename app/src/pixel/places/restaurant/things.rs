//! What stands on the tables and the bar, and the robot.

use super::*;

const TAU: f64 = std::f64::consts::TAU;
const BUBBLES: [Mat; 6] = [
    Mat::Red,
    Mat::Orange,
    Mat::Yellow,
    Mat::Green,
    Mat::Cyan,
    Mat::Purple,
];

pub(super) fn rice(c: &mut Canvas, _: &Scene, table: Table) {
    let k = table.size();
    bowl(c, table.at(-6.0, 0.84), k, Mat::Navy, Mat::White);
    bowl(c, table.at(6.0, 0.82), k, Mat::Red, Mat::Yellow);
}

// The child's plate with its flag and a melon soda.
pub(super) fn kids_meal(c: &mut Canvas, scene: &Scene, table: Table) {
    let k = table.size();
    CAM.stand(c, [132.0, 90.0], [57.0, 60.0, 0.82], 0.46, |c| {
        plate(c, scene);
    });
    let [u, v] = table.at(8.0, 0.84);
    let glass = [u - 2.4 * k, v - 9.0 * k, 5.0 * k, 9.0 * k];
    rect(c, glass, Mat::Glass, 0.86);
    let soda = [u - 1.9 * k, v - 7.0 * k, 4.0 * k, 6.6 * k];
    rect(c, soda, Mat::Green, 0.68);
    oval(c, [u, v - 8.6 * k, 2.2 * k, 1.6 * k], Mat::White, 0.95);
    let straw = [u, v - 6.0 * k, u + 2.6 * k, v - 13.0 * k];
    line(c, &straw, 0.8, Mat::Red, 0.6);
    for i in 0..3 {
        let i = f64::from(i);
        let rise = (scene.t * 3.0 + i * 2.4) % 6.0;
        point(c, u - 1.0 + i * 1.3, v - 1.0 - rise, Mat::White, 1.0);
    }
}

// A sizzling plate, soup and the call button.
pub(super) fn hot_dishes(c: &mut Canvas, scene: &Scene, table: Table) {
    let (t, w, k) = (scene.t, scene.wind, table.size());
    let [x, y] = table.at(-5.0, 0.84);
    oval(c, [x, y - 0.6 * k, 5.0 * k, 1.5 * k], Mat::White, 0.92);
    oval(c, [x, y - 1.8 * k, 3.6 * k, 1.8 * k], Mat::Wood, 0.5);
    let sauce = [x - 2.0 * k, y - 2.6 * k, x + 2.0 * k, y - 2.0 * k];
    line(c, &sauce, 1.0, Mat::RedD, 0.7);
    steam(c, t, [x, y - 4.0 * k], w, 2);
    let [u, v] = table.at(6.0, 0.82);
    bowl(c, [u, v], k * 0.9, Mat::Teal, Mat::White);
    steam(c, t + 3.0, [u, v - 4.0 * k], w, 2);
    CAM.stand(c, [177.0, 91.0], [129.0, 60.0, 0.76], 0.42, |c| {
        bell(c, scene);
    });
}

fn plate(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x);
    let since = scene.since("flag");
    oval(c, [132.0, 88.6, 10.0, 2.2], Mat::White, 0.95);
    oval(c, [130.0, 86.6, 4.4, 3.4], Mat::Orange, 0.6);
    oval(c, [137.0, 87.4, 2.6, 1.8], Mat::Wood, 0.6);
    oval(c, [125.0, 87.6, 1.8, 1.5], Mat::Leaf, 0.55);
    line(c, &[130.0, 84.0, 130.0, 75.0], 0.6, Mat::Wood, 0.6);
    let top = 75.4 + (t * 7.0).sin() * 0.5;
    let low = 79.4 + (t * 7.0 + 1.0).sin() * 0.5;
    #[rustfmt::skip]
    let flag = [130.0, 75.0, 136.0 + sway, top, 136.0 + sway, low, 130.0, 79.0];
    area(c, &flag, Mat::White, 1.0);
    oval(c, [133.0 + sway * 0.5, 77.2, 1.3, 1.2], Mat::Red, 0.55);
    if since >= 3.0 {
        return;
    }

    // Confetti.
    let p = (since * 0.8).clamp(0.0, 1.0);
    if p >= 1.0 {
        return;
    }
    for i in 0..18usize {
        let a = i as f64 / 18.0 * TAU;
        let r = p * (13.0 + (i % 2) as f64 * 5.0);
        let (sin, cos) = a.sin_cos();
        let fall = p * p * 5.0;
        let bit = [
            132.0 + cos * r * 0.8,
            68.0 + sin * r * 0.8 + fall,
            132.0 + cos * r,
            68.0 + sin * r + fall,
        ];
        line(c, &bit, 0.8, GOODS[i % 5], 0.85 - p * 0.2);
    }
}

fn bell(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("bell");
    let h = if since < 0.2 { 1.0 } else { 0.0 };
    oval(c, [177.0, 88.4, 4.0, 2.8 - h * 0.6], Mat::Metal, 0.74);
    rect(c, [172.6, 88.6, 9.0, 1.6], Mat::Dark, 0.4);
    rect(c, [176.2, 84.4 + h, 1.8, 1.6], Mat::Metal, 0.9);
    if since >= 2.4 {
        return;
    }
    for s in [-1.0, 1.0] {
        for i in 0..2 {
            let i = f64::from(i);
            let ring = [
                177.0 + s * (6.0 + i * 3.0),
                82.0 - i,
                177.0 + s * (7.4 + i * 3.0),
                86.0,
            ];
            line(c, &ring, 0.7, Mat::Yellow, 0.9);
        }
    }
    c.say("ピンポン", 160.0, 62.0);
}

// The drinks machine, around the middle of the bar's top.
pub(super) fn dispenser(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    rect(c, [-17.0, -30.0, 34.0, 30.0], Mat::Metal, 0.62);
    rect(c, [-17.0, -31.4, 34.0, 2.0], Mat::Metal, 0.8);
    rect(c, [-15.0, -28.0, 30.0, 7.0], Mat::Red, 0.52);
    c.text("ドリンク", -13.6, -28.4, 6.6, paint(Mat::White, 0.95));
    let chosen = scene.turn() % 4;
    let since = scene.since("jug");
    let pouring = scene.event("pour") > 1.0;
    for (i, drink) in DRINKS.into_iter().enumerate() {
        let x = -13.0 + i as f64 * 7.2;
        rect(c, [x, -20.0, 5.0, 6.0], drink, 0.56);
        rect(c, [x + 1.8, -14.0, 1.4, 2.4], Mat::Dark, 0.4);
        if since < 5.0 || (i == chosen && pouring) {
            rect(c, [x + 1.9, -12.0, 1.2, 9.0], drink, 0.7);
        }
    }
    rect(c, [-15.0, -3.0, 30.0, 3.0], Mat::Dark, 0.4);
    let cup = [-12.4 + chosen as f64 * 7.2, -8.0, 4.4, 5.0];
    rect(c, cup, Mat::Glass, 0.86);
    if since >= 5.0 {
        return;
    }

    // Every tap at once: it foams over.
    for i in 0..26 {
        let n = f64::from(i);
        let y = -34.0 + (n + t * 6.0).sin() * 0.8 - since.clamp(0.0, 1.0) * 2.0;
        let colour = BUBBLES[(n / 4.4).floor() as usize];
        rect(c, [-15.0 + n * 1.16, y, 1.4, 3.0], colour, 0.7);
    }
}

// The serving robot, a cat's face on top.
pub(super) fn robot(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let since = scene.since("robot");
    let tilt = if scene.event("robot") < 0.0 {
        0.0
    } else {
        scene.springs.own[0].x * 0.4 + (t * 2.0).cos() * 0.5
    };
    let shake = if since < 4.0 {
        (since * 6.0).sin()
    } else {
        0.0
    };
    let (x, y) = (207.0, 110.0);
    trays(c, scene, [x, y], tilt);
    head(c, [x, y]);
    face(c, t, since, [x, y], shake);
    if since < 3.0 {
        c.say("にゃん", 184.0, 42.0);
    }
}

// Wheels, posts and the two trays with what they carry.
fn trays(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2], tilt: f64) {
    rect(c, [x - 10.0, y - 5.0, 20.0, 5.0], Mat::White, 0.7);
    oval(c, [x - 6.0, y, 2.0, 2.0], Mat::Ink, 0.5);
    oval(c, [x + 6.0, y, 2.0, 2.0], Mat::Ink, 0.5);
    rect(c, [x - 9.0, y - 30.0, 2.0, 26.0], Mat::White, 0.8);
    rect(c, [x + 7.0, y - 30.0, 2.0, 26.0], Mat::White, 0.8);

    // The lower tray holds a bowl.
    let low = y - 11.0;
    rect(c, [x - 9.0, low, 18.0, 1.8], Mat::Metal, 0.7);
    #[rustfmt::skip]
    let cup = [x - 3.0, low - 4.0, x + 5.0, low - 4.0, x + 4.0, low, x - 2.0, low];
    area(c, &cup, Mat::Navy, 0.6);
    oval(c, [x + 1.0, low - 4.0, 3.4, 1.2], Mat::White, 0.95);

    // The upper one a warm dish.
    let high = y - 21.0;
    rect(c, [x - 9.0, high, 18.0, 1.8], Mat::Metal, 0.7);
    oval(c, [x - 2.0, high - 1.0, 5.0, 1.4], Mat::White, 0.95);
    oval(
        c,
        [x - 2.0 + tilt * 0.5, high - 3.0, 3.4, 2.2],
        Mat::Orange,
        0.62,
    );
    steam(c, scene.t, [x - 2.0, high - 5.0], tilt * 0.2, 2);
}

fn head(c: &mut Canvas, [x, y]: [f64; 2]) {
    rect(c, [x - 10.0, y - 45.0, 20.0, 15.0], Mat::White, 0.86);
    #[rustfmt::skip]
    let ears = [
        ([x - 10.0, y - 44.0, x - 8.0, y - 51.0, x - 3.0, y - 45.0], Mat::White, 0.8),
        ([x + 3.0, y - 45.0, x + 8.0, y - 51.0, x + 10.0, y - 44.0], Mat::White, 0.8),
        ([x - 8.4, y - 45.0, x - 7.6, y - 48.4, x - 5.0, y - 45.0], Mat::Purple, 0.75),
        ([x + 5.0, y - 45.0, x + 7.6, y - 48.4, x + 8.4, y - 45.0], Mat::Purple, 0.75),
    ];
    for (ear, mat, light) in ears {
        area(c, &ear, mat, light);
    }
    rect(c, [x - 8.0, y - 43.0, 16.0, 10.4], Mat::Ink, 0.5);
}

// Eyes and mouth on the screen around `x`, shaken when poked.
fn face(c: &mut Canvas, t: f64, since: f64, [x, y]: [f64; 2], shake: f64) {
    let blink = t % 3.4 < 0.14;
    for s in [-1.0, 1.0] {
        let eye = x + s * 4.0 + shake * 2.0;
        if since < 4.0 {
            #[rustfmt::skip]
            let arc = [eye - 1.8, y - 37.4, eye, y - 40.0, eye + 1.8, y - 37.4];
            line(c, &arc, 0.9, Mat::Cyan, 0.95);
        } else if blink {
            rect(c, [eye - 1.6, y - 38.4, 3.2, 0.9], Mat::Cyan, 0.95);
        } else {
            rect(c, [eye - 1.2, y - 41.0, 2.6, 4.4], Mat::Cyan, 0.95);
        }
    }
    let mouth = x + shake * 2.0;
    #[rustfmt::skip]
    let smile = [mouth - 1.6, y - 35.6, mouth, y - 34.8, mouth + 1.6, y - 35.6];
    line(c, &smile, 0.7, Mat::Cyan, 0.9);
}
