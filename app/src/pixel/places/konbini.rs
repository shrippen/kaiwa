//! The corner shop: its front, the pole and wires, a vending machine, a cat and a door
//! that opens.

use super::*;
use crate::pixel::math::hypot;

pub(in crate::pixel) const KONBINI: Place = Place {
    host: "kasse",
    secrets: &[
        Secret::new("cat", [136.0, 80.0, 22.0, 26.0]),
        Secret::new("sign", [112.0, 20.0, 24.0, 20.0]),
        Secret::new("vend", [212.0, 54.0, 24.0, 46.0]),
        Secret::new("moon", [10.0, 8.0, 30.0, 28.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    wind,
    still,
    live,
    over: None,
};

fn wind(t: f64) -> f64 {
    let p = t % 8.0;
    if p > 4.6 && p < 7.4 {
        ((p - 4.6) / 2.8 * std::f64::consts::PI).sin() * (1.0 + 0.4 * (t * 9.0).sin())
    } else {
        0.1 * t.sin()
    }
}

fn still(c: &mut Canvas) {
    sky(c, 98.0);
    moon(c);
    houses(c, [-6.0, 100.0], 98.0, 3.0);
    road(c);
    front(c);
    lamps(c);
    shelves(c);
    magazines(c);
    frames(c);
    side_wall(c);
    vending(c);
    umbrellas(c);
    bike(c);
    pole(c);

    // Everything but the lit window is dimmed behind the figure.
    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 0.0, 240.0, 120.0], dim, |c, k, x, y| {
            let window = x > 103.0 && x < 238.0 && y > 43.0 && y < 97.0;
            window || c.is(k, Mat::Sky)
        });
    }
    if c.light().night {
        night_light(c);
    }
}

fn moon(c: &mut Canvas) {
    if !c.light().night || c.light().sun {
        oval(c, [24.0, 22.0, 9.0, 9.0], Mat::Moon, 0.7);
        return;
    }
    oval(c, [24.0, 22.0, 9.0, 9.0], Mat::Moon, 0.8);
    for crater in [
        [21.0, 20.0, 2.0, 1.6],
        [27.0, 25.0, 2.6, 2.0],
        [27.0, 18.0, 1.2, 1.0],
    ] {
        oval(c, crater, Mat::Moon, 0.55);
    }
}

// Road, kerb, tactile paving and a drain.
fn road(c: &mut Canvas) {
    rect(c, [0.0, 97.0, 240.0, 23.0], Mat::Road, |x: f64, y: f64| {
        let grit = hash((x * 1.3).floor() * 7.0 + (y * 1.3).floor()) > 0.93;
        0.52 - (y - 97.0) * 0.008 + if grit { -0.1 } else { 0.0 }
    });
    rect(c, [0.0, 97.0, 240.0, 1.6], Mat::Metal, 0.42);
    rect(c, [0.0, 104.0, 240.0, 3.4], Mat::Yellow, |x: f64, _| {
        if (x / 2.4).floor() % 2.0 != 0.0 {
            0.42
        } else {
            0.3
        }
    });
    rect(c, [0.0, 112.0, 240.0, 0.8], Mat::Road, 0.3);
    for x in (4..240).step_by(26) {
        rect(c, [f64::from(x), 115.5, 13.0, 1.7], Mat::White, 0.45);
    }
    oval(c, [196.0, 115.0, 7.0, 2.0], Mat::Metal, 0.32);
    oval(c, [196.0, 115.0, 5.0, 1.2], Mat::Metal, 0.22);
}

fn front(c: &mut Canvas) {
    rect(c, [100.0, 24.0, 138.0, 74.0], Mat::Wall, 0.4);
    rect(c, [98.0, 21.0, 142.0, 3.0], Mat::Metal, 0.42);
    rect(c, [98.0, 41.0, 142.0, 1.4], Mat::Ink, 0.5);
    rect(c, [98.0, 24.0, 142.0, 5.6], Mat::Green, 0.55);
    rect(c, [98.0, 29.6, 142.0, 5.6], Mat::White, 0.74);
    rect(c, [98.0, 35.2, 142.0, 5.8], Mat::Orange, 0.5);
    rect(c, [98.0, 24.0, 142.0, 1.0], Mat::White, 0.9);
}

// Inside: the light, ceiling lamps and the fridge.
fn lamps(c: &mut Canvas) {
    rect(c, [104.0, 44.0, 80.0, 53.0], Mat::Lit, |_, y| {
        0.78 - (y - 44.0) * 0.006
    });
    for i in 0..5 {
        let x = 108.0 + f64::from(i) * 16.0;
        rect(c, [x, 46.0, 10.0, 1.6], Mat::White, 1.0);
    }

    rect(c, [148.0, 50.0, 36.0, 34.0], Mat::Glass, 0.7);
    for i in 0..4usize {
        let n = i as f64;
        rect(c, [148.0 + n * 9.0, 50.0, 0.9, 34.0], Mat::Metal, 0.6);
        for r in 0..4usize {
            for b in 0..3usize {
                let (row, bottle) = (r as f64, b as f64);
                let x = 150.0 + n * 9.0 + bottle * 2.3;
                let drink = GOODS[(i * 3 + r * 2 + b) % 10];
                rect(c, [x, 52.5 + row * 8.0, 1.7, 5.0], drink, 0.56);
                let cap = [150.4 + n * 9.0 + bottle * 2.3, 51.6 + row * 8.0, 0.9, 1.0];
                rect(c, cap, Mat::White, 0.7);
            }
        }
    }
}

// Shelves of goods; the second has rice balls.
fn shelves(c: &mut Canvas) {
    for r in 0..4usize {
        let y = 60.0 + r as f64 * 8.0;
        rect(c, [106.0, y, 40.0, 1.2], Mat::Metal, 0.5);
        for i in 0..13usize {
            goods(c, i, r, y);
        }
        rect(c, [106.0, y + 1.2, 40.0, 0.8], Mat::White, 0.85);
        for i in 0..6usize {
            let tag = if i % 3 != 0 { Mat::White } else { Mat::Red };
            rect(c, [108.0 + i as f64 * 6.6, y + 1.0, 1.6, 1.0], tag, 0.6);
        }
    }
}

fn goods(c: &mut Canvas, i: usize, r: usize, y: f64) {
    let x = i as f64 * 3.0;
    if r == 1 {
        let rice = [106.6 + x, y, 108.0 + x, y - 4.0, 109.4 + x, y];
        area(c, &rice, Mat::White, 0.8);
        rect(c, [107.4 + x, y - 1.4, 1.3, 1.4], Mat::Dark, 0.3);
        return;
    }
    let mat = GOODS[(i * 7 + r * 3 + (i * i) % 4) % 10];
    let h = 3.4 + ((i * 5 + r) % 3) as f64;
    rect(c, [106.8 + x, y - h, 2.3, h], mat, 0.58);
    rect(c, [107.1 + x, y - h + 1.0, 1.6, 1.0], Mat::White, 0.8);
}

// The magazine rack under the window.
fn magazines(c: &mut Canvas) {
    rect(c, [104.0, 87.0, 80.0, 10.0], Mat::Dark, 0.5);
    for i in (0..13usize).filter(|&i| !(i > 4 && i < 7)) {
        let (x, down) = (i as f64 * 6.0, (i % 2) as f64);
        let cover = GOODS[(i * 3 + 1) % 10];
        rect(c, [105.5 + x, 84.0 + down, 4.6, 7.0], cover, 0.52);
        rect(c, [106.3 + x, 85.0 + down, 3.0, 1.0], Mat::White, 0.85);
        oval(c, [107.8 + x, 88.4 + down, 1.2, 1.4], Mat::Skin, 0.6);
    }
}

// Window frames and stickers.
fn frames(c: &mut Canvas) {
    for x in [103.0, 143.0, 184.0] {
        rect(c, [x, 43.0, 1.3, 54.0], Mat::Metal, 0.5);
    }
    rect(c, [103.0, 43.0, 82.0, 1.2], Mat::Metal, 0.55);
    rect(c, [103.0, 91.6, 82.0, 0.9], Mat::Metal, 0.55);
    rect(c, [145.0, 45.6, 12.0, 5.0], Mat::Blue, 0.5);
    rect(c, [105.0, 45.0, 8.0, 9.0], Mat::Red, 0.5);
    oval(c, [109.0, 49.0, 2.4, 1.7], Mat::Cream, 0.7);
    rect(c, [106.0, 52.0, 6.0, 0.8], Mat::White, 0.9);
}

fn side_wall(c: &mut Canvas) {
    rect(c, [207.0, 43.0, 33.0, 54.0], Mat::Wall, 0.52);
    for y in (47..96).step_by(6) {
        let shift = if (f64::from(y) / 6.0) % 2.0 < 1.0 {
            0
        } else {
            4
        };
        for x in (207 + shift..240).step_by(8) {
            let joint = [f64::from(x), f64::from(y), 0.7, 6.0];
            rect(c, joint, Mat::Wall, 0.4);
        }
    }
    for y in (47..96).step_by(6) {
        rect(c, [207.0, f64::from(y), 33.0, 0.7], Mat::Wall, 0.4);
    }
}

// The vending machine: samples, buttons, coin slot, tray.
fn vending(c: &mut Canvas) {
    rect(c, [212.0, 53.0, 24.0, 45.0], Mat::White, 0.62);
    rect(c, [212.0, 53.0, 24.0, 3.0], Mat::Red, 0.55);
    rect(c, [233.0, 56.0, 3.0, 42.0], Mat::White, 0.42);
    rect(c, [214.0, 57.5, 17.0, 20.0], Mat::Lit, 0.86);
    for r in 0..3usize {
        for i in 0..6usize {
            let (row, x) = (r as f64, i as f64 * 2.7);
            let can = GOODS[(i * 3 + r * 5 + 2) % 10];
            rect(c, [214.8 + x, 59.0 + row * 6.4, 1.9, 4.0], can, 0.54);
            let lid = [215.0 + x, 58.4 + row * 6.4, 1.4, 0.8];
            rect(c, lid, Mat::Metal, 0.8);
            let button = if r == 2 { Mat::Red } else { Mat::Cyan };
            rect(c, [214.8 + x, 63.6 + row * 6.4, 1.8, 0.9], button, 0.62);
        }
    }
    rect(c, [214.0, 80.0, 9.0, 6.0], Mat::Red, 0.45);
    c.text("会", 215.0, 79.6, 6.0, paint(Mat::White, 0.9));
    rect(c, [226.0, 80.0, 4.0, 1.0], Mat::Ink, 0.5);
    rect(c, [226.0, 83.0, 5.0, 3.0], Mat::Metal, 0.4);
    rect(c, [214.0, 89.0, 17.0, 5.0], Mat::Dark, 0.3);
    rect(c, [212.0, 97.0, 24.0, 1.4], Mat::Ink, 0.5);
}

// The umbrella stand by the door.
fn umbrellas(c: &mut Canvas) {
    rect(c, [187.0, 88.0, 7.0, 10.0], Mat::Metal, 0.42);
    for (i, cloth) in [Mat::Cyan, Mat::Dark, Mat::Red].into_iter().enumerate() {
        let n = i as f64;
        let (x, y) = (187.6 + n * 2.6, 78.0 - n);
        line(c, &[188.5 + n * 2.0, 90.0, x, y], 0.9, cloth, 0.6);
        let handle = [x, y, 189.0 + n * 2.6, 76.5 - n];
        line(c, &handle, 0.8, Mat::Wood, 0.6);
    }
}

fn bike(c: &mut Canvas) {
    for cx in [113.0, 131.0] {
        wheel(c, cx);
    }
    let frame = [
        113.0, 96.0, 117.0, 84.0, 129.0, 85.0, 122.0, 96.0, 113.0, 96.0,
    ];
    line(c, &frame, 1.1, Mat::Red, 0.5);
    line(c, &[117.0, 84.0, 122.0, 96.0], 1.1, Mat::Red, 0.5);
    let fork = [131.0, 96.0, 128.0, 80.0, 125.0, 79.0];
    line(c, &fork, 1.1, Mat::Red, 0.5);
    rect(c, [114.0, 82.0, 7.0, 1.6], Mat::Dark, 0.4);

    // Basket with a leek.
    rect(c, [129.0, 80.0, 8.0, 6.0], Mat::Metal, 0.55);
    for i in 0..4 {
        let slat = [130.0 + f64::from(i) * 2.0, 80.6, 0.6, 5.0];
        rect(c, slat, Mat::Dark, 0.3);
    }
    let greens = [
        131.0, 80.0, 132.0, 75.0, 134.0, 77.0, 136.0, 74.0, 136.4, 80.0,
    ];
    area(c, &greens, Mat::Leaf, 0.55);
}

fn wheel(c: &mut Canvas, cx: f64) {
    let rim: Vec<f64> = (0..=18)
        .flat_map(|i| {
            let a = f64::from(i) / 18.0 * std::f64::consts::TAU;
            [cx + a.cos() * 7.0, 96.0 + a.sin() * 7.0]
        })
        .collect();
    line(c, &rim, 0.9, Mat::Ink, 0.5);
    for i in 0..3 {
        let a = f64::from(i) * 1.05;
        let (dx, dy) = (a.cos() * 6.0, a.sin() * 6.0);
        let spoke = [cx - dx, 96.0 - dy, cx + dx, 96.0 + dy];
        line(c, &spoke, 0.4, Mat::Metal, 0.7);
    }
}

// The pole with its transformer and notices.
fn pole(c: &mut Canvas) {
    post(c);
    rect(c, [-2.0, 9.0, 18.0, 1.4], Mat::Metal, 0.36);
    rect(c, [0.0, 16.0, 14.0, 1.4], Mat::Metal, 0.36);
    rect(c, [9.0, 36.0, 6.0, 10.0], Mat::Metal, 0.46);
    rect(c, [9.0, 38.0, 6.0, 1.0], Mat::Metal, 0.3);
    notice(c);
    for i in 0..3 {
        let y = 69.0 + f64::from(i) * 2.4;
        rect(c, [5.4, y, 2.2, 0.8], Mat::Ink, 0.5);
    }
}

// The part of the pole that is drawn again in front of the train.
fn post(c: &mut Canvas) {
    rect(c, [5.0, 5.0, 3.0, 95.0], Mat::Metal, |x, _| {
        0.5 - (x - 5.0) * 0.08
    });
}

fn notice(c: &mut Canvas) {
    rect(c, [4.0, 66.0, 5.0, 12.0], Mat::Green, 0.5);
    rect(c, [4.8, 67.5, 3.4, 9.0], Mat::White, 0.8);
}

// What the shop and the machine throw onto the street.
fn night_light(c: &mut Canvas) {
    c.glow([60.0, 97.0, 240.0, 120.0], |x, y| {
        (1.05 - (x - 146.0).abs() / 58.0 - (y - 97.0) / 34.0).clamp(0.0, 1.0)
    });
    c.glow([195.0, 97.0, 240.0, 120.0], |x, y| {
        (0.8 - hypot(x - 224.0, (y - 97.0) * 1.4) / 24.0).clamp(0.0, 1.0)
    });
    c.glow([0.0, 60.0, 100.0, 120.0], |x, y| {
        ((x - 40.0) / 90.0 - (y - 92.0).abs() / 60.0).clamp(0.0, 0.6)
    });
    c.glow([98.0, 21.0, 240.0, 43.0], |_, _| 0.15);
}

fn live(c: &mut Canvas, scene: &Scene) {
    clouds(c, scene.t);
    moon_rabbit(c, scene);
    train(c, scene.t);
    wires(c, scene);
    sign(c, scene);
    reader(c, scene.t);
    door(c, scene);
    banner(c, scene);
    cat(c, scene, 147.0, 98.0);
    can(c, scene);
    moths(c, scene.t);
    let leaf = if c.light().night {
        Mat::Orange
    } else {
        Mat::Leaf
    };
    leaves(c, scene, leaf, 7);
}

// A rabbit pounds rice in the moon.
fn moon_rabbit(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("moon");
    if since >= 5.0 {
        return;
    }

    let p = (since * 4.0).sin().abs();
    oval(c, [24.0, 22.0, 11.0, 11.0], Mat::Moon, 0.82);
    oval(c, [20.0, 25.0, 2.6, 3.2], Mat::Metal, 0.3);
    oval(c, [21.0, 20.6, 1.9, 1.7], Mat::Metal, 0.3);
    line(c, &[20.0, 19.0, 19.0 - p, 15.4], 1.0, Mat::Metal, 0.3);
    line(c, &[21.8, 19.0, 22.0, 15.0], 1.0, Mat::Metal, 0.3);
    rect(c, [25.4, 25.4, 5.4, 4.0], Mat::Wood, 0.5);
    rect(c, [25.8, 24.4 - p, 4.6, 1.6], Mat::White, 1.0);
    let handle = [22.0, 23.0, 27.6, 15.5 + p * 7.6];
    line(c, &handle, 1.0, Mat::Wood, 0.6);
    rect(c, [25.6, 14.6 + p * 7.6, 4.0, 2.6], Mat::Wood, 0.7);
}

// A late train far behind the houses.
fn train(c: &mut Canvas, t: f64) {
    let ride = (t % 19.0) / 6.0;
    if ride >= 1.0 {
        return;
    }

    let x = -60.0 + ride * 190.0;
    let car = [x.max(0.0), 58.0, (98.0 - x).min(56.0), 5.0];
    rect(c, car, Mat::Dark, 0.3);
    for i in 0..9 {
        let wx = x + 3.0 + f64::from(i) * 6.0;
        if wx < 96.0 {
            rect(c, [wx, 59.0, 4.0, 2.6], Mat::Win, 0.8);
        }
    }
    houses(c, [-6.0, 100.0], 98.0, 3.0);
    post(c);
    notice(c);
}

// Wires swing late, a crow rides them.
fn wires(c: &mut Canvas, scene: &Scene) {
    use std::f64::consts::PI;
    let swing = scene.springs.wire.x;
    for i in 0..2 {
        let n = f64::from(i);
        let sw = swing * (1.0 + n * 0.3);
        let wire: Vec<f64> = (0..=12)
            .flat_map(|k| {
                let u = f64::from(k) / 12.0;
                let sag = (u * PI).sin() * (6.0 + n * 1.5 + sw * 1.6);
                [6.0 + u * 238.0, 9.0 + n * 4.0 - u * (14.0 - n) + sag]
            })
            .collect();
        line(c, &wire, 0.5, Mat::Ink, 0.5);
    }

    let u = 0.34;
    let y = 9.0 - u * 14.0 + (u * PI).sin() * (6.0 + swing * 1.6);
    let x = 6.0 + u * 238.0;
    let nod = if scene.t % 5.0 < 0.5 { 1.0 } else { 0.0 };
    oval(c, [x, y - 3.0, 3.0, 2.0], Mat::Ink, 0.5);
    oval(c, [x + 2.6, y - 5.0 + nod, 1.6, 1.4], Mat::Ink, 0.5);
    rect(c, [x + 4.0, y - 5.0 + nod, 1.6, 0.8], Mat::Metal, 0.6);
    let tail = [x - 2.0, y - 3.0, x - 6.0, y - 1.6 - swing];
    line(c, &tail, 1.2, Mat::Ink, 0.5);
}

// The sign says 24, or 会話 once found.
fn sign(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("sign");
    let lit = since >= 0.5 || (since * 24.0).floor() % 2.0 != 0.0;
    let back = if lit { 0.5 } else { 0.2 };
    rect(c, [113.0, 21.0, 22.0, 20.0], Mat::Blue, back);
    if !lit {
        return;
    }
    if since < 6.0 {
        c.text("会", 116.4, 22.6, 15.0, paint(Mat::White, 1.0));
        return;
    }

    for bar in [
        [116.0, 25.0, 6.0, 1.6],
        [120.4, 25.0, 1.6, 6.0],
        [116.0, 30.0, 6.0, 1.6],
        [116.0, 30.0, 1.6, 6.4],
        [116.0, 35.4, 6.0, 1.6],
        [125.0, 25.0, 1.6, 7.0],
        [125.0, 31.0, 7.0, 1.6],
        [129.4, 25.0, 1.6, 12.0],
    ] {
        rect(c, bar, Mat::White, 1.0);
    }
}

// Somebody at the rack turns a page.
fn reader(c: &mut Canvas, t: f64) {
    let (x, y) = (138.0, 66.0);
    let p = (t % 5.0) / 5.0;
    let turn = if p > 0.85 { (p - 0.85) / 0.15 } else { 0.0 };
    let nod = (t * 0.8).sin() * 0.4;
    oval(c, [x, y + nod, 4.0, 4.6], Mat::Dark, 0.3);
    oval(c, [x + 0.6, y - 1.0 + nod, 4.4, 3.6], Mat::Ink, 0.5);
    #[rustfmt::skip]
    let coat = [
        x - 7.0, y + 26.0, x - 6.0, y + 7.0, x, y + 4.0, x + 6.0, y + 7.0, x + 7.0, y + 26.0,
    ];
    area(c, &coat, Mat::Navy, 0.5);
    let arm = [x - 5.0, y + 9.0, x - 7.0, y + 15.0, x - 3.0, y + 14.0];
    line(c, &arm, 2.0, Mat::Navy, 0.4);
    #[rustfmt::skip]
    let (left, right) = (
        [x - 9.0, y + 12.0, x - 3.0, y + 14.0, x - 3.0, y + 19.0, x - 9.0, y + 17.0],
        [x + 3.0, y + 12.0, x - 3.0, y + 14.0, x - 3.0, y + 19.0, x + 3.0, y + 17.0],
    );
    area(c, &left, Mat::White, 0.85);
    area(c, &right, Mat::White, 0.7);
    if turn > 0.0 {
        let a = turn * std::f64::consts::PI;
        let (dx, dy) = (a.cos() * 6.0, a.sin() * 4.0);
        #[rustfmt::skip]
        let page = [
            x - 3.0, y + 14.0, x - 3.0 + dx, y + 12.0 - dy, x - 3.0 + dx, y + 17.0 - dy,
            x - 3.0, y + 19.0,
        ];
        area(c, &page, Mat::White, 1.0);
    }
    rect(c, [143.0, 43.0, 1.3, 54.0], Mat::Metal, 0.5);
    rect(c, [130.0, 87.0, 13.0, 5.0], Mat::Dark, 0.5);
}

// The sliding door with its chime; somebody stands inside.
fn door(c: &mut Canvas, scene: &Scene) {
    let cycle = scene.t % 13.0;
    let open = if cycle < 0.6 {
        cycle / 0.6
    } else if cycle < 2.4 {
        1.0
    } else if cycle < 3.0 {
        (3.0 - cycle) / 0.6
    } else {
        0.0
    };

    doorway(c, scene);
    for leaf in [Leaf::Left, Leaf::Right] {
        door_leaf(c, leaf, open * 9.0);
    }
    rect(c, [185.0, 43.0, 23.0, 1.6], Mat::Metal, 0.55);
    rect(c, [185.0, 43.0, 1.2, 54.0], Mat::Metal, 0.5);
    rect(c, [206.6, 43.0, 1.2, 54.0], Mat::Metal, 0.5);
    rect(c, [193.0, 41.6, 7.0, 1.6], Mat::Dark, 0.4);
    let lamp = if open != 0.0 { Mat::Red } else { Mat::Green };
    point(c, 196.0, 42.4, lamp, 0.9);
    rect(c, [186.0, 97.0, 21.0, 2.4], Mat::Dark, 0.4);

    if open > 0.3 && c.light().night {
        c.glow([166.0, 97.0, 226.0, 120.0], |x, y| {
            open * (0.8 - (x - 196.0).abs() / 28.0 - (y - 97.0) / 40.0).clamp(0.0, 1.0)
        });
    }
}

// Behind the door: coffee machine, somebody, steam.
fn doorway(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    rect(c, [186.0, 43.0, 21.0, 54.0], Mat::Lit, 0.84);
    rect(c, [188.0, 56.0, 8.0, 1.0], Mat::Metal, 0.5);
    for i in 0..3usize {
        let jar = [188.6 + i as f64 * 2.6, 52.0, 1.8, 4.0];
        rect(c, jar, GOODS[i * 2], 0.55);
    }
    rect(c, [197.0, 62.0, 9.0, 22.0], Mat::Wood, 0.55);
    rect(c, [197.0, 61.0, 9.0, 1.4], Mat::White, 0.8);
    rect(c, [198.0, 53.0, 7.0, 8.0], Mat::Metal, 0.5);
    let flicker = 0.66 + 0.1 * (t * 4.0).sin();
    rect(c, [199.0, 54.0, 5.0, 5.6], Mat::Orange, flicker);
    for i in 0..3 {
        let bun = [200.0 + f64::from(i) * 1.6, 58.0, 0.9, 0.9];
        oval(c, bun, Mat::Cream, 0.7);
    }
    for i in 0..3 {
        let n = f64::from(i);
        let p = (t * 0.5 + n / 3.0) % 1.0;
        let x = 201.0 + (p * 6.0 + n).sin() * 1.4 + scene.wind * p * 3.0;
        point(c, x, 52.0 - p * 6.0, Mat::White, 0.9 - p * 0.3);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Leaf {
    Left,
    Right,
}

// One glass half of the door, slid `by` dots into the frame.
fn door_leaf(c: &mut Canvas, leaf: Leaf, by: f64) {
    let x = match leaf {
        Leaf::Left => 186.0,
        Leaf::Right => 196.5 + by,
    };
    let w = 10.5 - by;
    if w <= 0.4 {
        return;
    }

    for cell in c.cells([x, 44.0, x + w, 97.0]) {
        let gleam = (cell.x - cell.y * 0.3 - x + 14.0).abs() % 9.0 < 1.4;
        let mat = if gleam { Mat::White } else { Mat::Glass };
        c.recast(cell.k, mat, 0.74);
    }
    let edge = if leaf == Leaf::Right { x } else { x + w - 1.0 };
    rect(c, [edge, 44.0, 1.0, 53.0], Mat::Metal, 0.6);
    rect(c, [x, 68.0, w, 2.6], Mat::Green, 0.6);
    rect(c, [x, 64.6, w, 1.0], Mat::Red, 0.6);
}

// The oden banner: a wave runs down the cloth.
fn banner(c: &mut Canvas, scene: &Scene) {
    let (t, x, sway) = (scene.t, 101.0, scene.springs.cloth.x);
    line(c, &[x, 44.0, x, 99.0], 1.0, Mat::White, 0.6);
    for i in 0..40 {
        let n = f64::from(i);
        let y = 46.0 + n;
        let phase = t * 4.2 - n * 0.16;
        let o =
            phase.sin() * (0.4 + sway.abs() * 2.2) * n / 40.0 + sway * 3.4 * (n / 40.0).powf(2.0);
        for cell in c.cells([x + 1.0 + o * 0.2, y, x + 11.0 + o, y + 1.0]) {
            let light = 0.5 + (phase + (cell.x - x) * 0.3).sin() * 0.16;
            c.stamp(cell.k, paint(Mat::Red, light).on(8), 0.0, 0.0);
        }
    }
    for (i, letter) in ["お", "で", "ん"].into_iter().enumerate() {
        let n = i as f64;
        let at = x + 1.6 + sway * n * 0.7;
        c.text(letter, at, 49.0 + n * 11.0, 9.0, paint(Mat::White, 0.95));
    }
    rect(c, [x, 45.4, 11.0, 0.9], Mat::White, 0.6);
}

// The shop's cat. Jumps and says hello when poked.
fn cat(c: &mut Canvas, scene: &Scene, x: f64, y: f64) {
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

    cat_tail(c, scene, x, y_now);
    cat_body(c, x, y_now, breath, look, t);
    cat_face(c, x, y_now, blink, look);
    if e < 1.8 {
        say(c, "にゃ！", x + 7.0, y_now - 31.0);
    }
}

fn cat_tail(c: &mut Canvas, scene: &Scene, x: f64, y: f64) {
    let mut p = (x - 5.0, y - 1.0);
    let mut a = 2.7;
    let mut tail = vec![p.0, p.1];
    for link in &scene.springs.cat_tail {
        a += -0.42 + link.x;
        p = (p.0 + f64::cos(a) * 2.6, p.1 + f64::sin(a) * -2.6);
        tail.extend([p.0, p.1]);
    }
    c.stroke(&tail, 1.8, paint(Mat::Cat, 0.45).on(9), &flat);
}

fn cat_body(c: &mut Canvas, x: f64, y: f64, br: f64, look: f64, t: f64) {
    let fur = |light| paint(Mat::Cat, light).on(9);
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

// The vending machine drops a can that rolls away.
fn can(c: &mut Canvas, scene: &Scene) {
    let v = scene.since("vend");
    if v >= 6.0 {
        return;
    }

    let x = if v < 0.5 {
        220.0
    } else {
        220.0 - ((v - 0.5) / 2.2).min(1.0) * 34.0
    };
    let y = if v < 0.5 {
        88.0 + v * 8.0
    } else if v < 0.8 {
        92.0 + (v - 0.5) * 40.0
    } else {
        104.0 - ((v - 0.8) * 7.0).sin().abs() * 5.0 * (-(v - 0.8) * 1.6).exp()
    };
    let rolling = (0.5..2.7).contains(&v) && (v * 9.0).floor() % 2.0 != 0.0;
    let (red, white) = (paint(Mat::Red, 0.6).on(9), paint(Mat::White, 0.9).on(9));
    if rolling {
        c.rect([x - 2.4, y - 1.4, 5.0, 3.0], red);
        c.rect([x - 0.6, y - 1.4, 1.4, 3.0], white);
    } else {
        c.rect([x - 1.4, y - 2.6, 3.0, 5.2], red);
        c.rect([x - 1.4, y - 1.0, 3.0, 1.4], white);
    }
    if v < 0.5 {
        let row = ((v * 12.0).floor() % 3.0) * 6.4;
        for i in 0..6 {
            let button = [214.8 + f64::from(i) * 2.7, 63.6 + row, 1.8, 0.9];
            rect(c, button, Mat::White, 1.0);
        }
    }
}

// Moths at the lamp of the machine.
fn moths(c: &mut Canvas, t: f64) {
    if !c.light().night {
        return;
    }
    for i in 0..3 {
        let n = f64::from(i);
        let x = 224.0 + (t * 5.1 + n * 2.0).sin() * 7.0 + (t * 11.0 + n).sin() * 1.6;
        let y = 50.0 + (t * 6.3 + n * 3.0).cos() * 3.0;
        point(c, x, y, Mat::White, 0.8);
    }
}
