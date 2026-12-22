//! The corner shop at an angle of the pavement: its front, a room behind the glass, the
//! pole and wires, a vending machine, a cat, a door that opens and people.

use super::props::{cat, lantern, steam};
use super::*;
use crate::pixel::canvas::on_sky;
use crate::pixel::crowd::{Arm, Facing, Placed, Skirt};
use crate::pixel::math::hypot;
use crate::pixel::space::{Cuboid, DrawList, quad};

const CAM: Camera = Camera::new([146.0, 66.0], [98.0, 240.0], [43.0, 97.0]);
// How long somebody takes to walk past.
const PASS_S: f64 = 14.0;

pub(in crate::pixel) const KONBINI: Place = Place {
    host: "kasse",
    secrets: &[
        Secret::new("cat", [136.0, 80.0, 22.0, 26.0]),
        Secret::new("sign", [112.0, 20.0, 24.0, 20.0]),
        Secret::new("vend", [212.0, 54.0, 24.0, 46.0]),
        Secret::new("moon", [10.0, 8.0, 30.0, 28.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("door", 3.0), Event::new("pass", PASS_S)],
    wind,
    still,
    people,
    live,
    ..PLAIN
};

fn wind(scene: &Scene) -> f64 {
    let t = scene.t;
    let p = t % 28.0;
    if p > 4.6 && p < 7.4 {
        ((p - 4.6) / 2.8 * std::f64::consts::PI).sin()
    } else {
        0.1 * t.sin()
    }
}

fn still(c: &mut Canvas) -> Vec<Sheet> {
    sky(c, 98.0);
    oval(c, [24.0, 22.0, 9.0, 9.0], Mat::Moon, 0.8);
    oval(c, [21.0, 20.0, 2.0, 1.6], Mat::Moon, 0.55);
    oval(c, [27.0, 25.0, 2.6, 2.0], Mat::Moon, 0.55);
    houses(c, [-6.0, 100.0], 90.0, 3.0);
    neighbour(c);
    paving(c);
    shop(c);

    // Everything but the lit window is dimmed behind the figure.
    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 0.0, 240.0, 120.0], dim, |c, k, x, y| {
            let window = x > 103.0 && x < 185.0 && y > 43.0 && y < 97.0;
            window || c.is(k, Mat::Sky)
        });
    }
    if c.light().night {
        night_light(c);
    }
    Vec::new()
}

// Down the side street the neighbour's house stands near the back.
fn neighbour(c: &mut Canvas) {
    let house = Cuboid::new([20.0, 84.0], [34.0, 97.0], [1.04, 1.9], Mat::House, 0.46);
    CAM.cuboid(c, &house);
    for r in 0..4 {
        for i in 0..6 {
            let window = [
                24.0 + f64::from(i) * 10.0,
                40.0 + f64::from(r) * 13.0,
                6.0,
                7.0,
            ];
            let pane = if (i * 3 + r) % 3 != 0 {
                Mat::Dark
            } else {
                Mat::Win
            };
            rect(c, window, pane, 0.5);
        }
    }
    balconies(c);
    noodle_bar(c);
}

// The roof's edge, railings and washing.
fn balconies(c: &mut Canvas) {
    let roof = Cuboid::new([19.0, 85.0], [31.0, 34.0], [1.0, 1.9], Mat::House, 0.3);
    CAM.cuboid(c, &roof);
    for y in [49.0, 62.0] {
        rect(c, [22.0, y, 60.0, 1.0], Mat::Metal, 0.4);
        for i in 0..20 {
            let post = [22.0 + f64::from(i) * 3.0, y - 3.0, 0.6, 3.0];
            rect(c, post, Mat::Metal, 0.34);
        }
    }
    for (x, y, mat) in [
        (28.0, 53.0, Mat::White),
        (33.0, 53.0, Mat::Red),
        (38.0, 53.0, Mat::Cyan),
        (64.0, 40.0, Mat::Leaf),
        (69.0, 40.0, Mat::Leaf),
    ] {
        rect(c, [x, y - 2.0, 4.0, 5.0], mat, 0.44);
    }
}

// A small noodle bar on the ground floor, guests at the counter.
fn noodle_bar(c: &mut Canvas) {
    rect(c, [21.0, 74.0, 62.0, 23.0], Mat::Wood, 0.3);
    rect(c, [24.0, 80.0, 40.0, 17.0], Mat::Lit, 0.72);
    rect(c, [66.0, 79.0, 13.0, 18.0], Mat::Wood, 0.5);
    rect(c, [67.4, 80.4, 10.0, 11.0], Mat::Lit, 0.8);
    rect(c, [72.0, 80.0, 1.0, 17.0], Mat::Wood, 0.36);
    let coats = [Mat::Navy, Mat::Red, Mat::Teal, Mat::Purple];
    for (i, coat) in coats.into_iter().enumerate() {
        let x = i as f64 * 9.0;
        oval(c, [29.0 + x, 89.0, 2.4, 2.6], Mat::Ink, 0.5);
        rect(c, [26.4 + x, 91.0, 5.4, 6.0], coat, 0.4);
    }
    rect(c, [24.0, 74.0, 58.0, 6.0], Mat::Red, 0.4);
    c.text("ラーメン", 33.0, 73.0, 7.0, paint(Mat::White, 0.95));
}

// Its curtain, lantern and the steam from the pot.
fn noodle_steam(c: &mut Canvas, scene: &Scene) {
    let drift = scene.springs.cloth.x * 0.5;
    for i in 0..5 {
        let strip = [25.0 + f64::from(i) * 8.0 + drift, 80.0, 7.0, 6.0];
        rect(c, strip, Mat::Navy, 0.5 + f64::from(i % 2) * 0.06);
    }
    let swing = scene.springs.lamp[0].x * 0.1;
    lantern(c, [87.0, 78.0], swing, 2.6, Mat::Red, "");
    steam(c, scene.t, [60.0, 73.0], scene.wind, 3);
}

// Road, kerb and tactile paving in perspective.
fn paving(c: &mut Canvas) {
    for cell in c.cells([0.0, 97.0, 240.0, 120.0]) {
        let z = 31.0 / (cell.y - 66.0);
        let x = 146.0 + (cell.x - 146.0) * z;
        let (mat, light) = ground(x, z);
        c.stamp(cell.k, paint(mat, light).on(0), cell.x, cell.y);
    }
}

// What lies at `x` and depth `z` on the street.
fn ground(x: f64, z: f64) -> (Mat, f64) {
    let along = z * 60.0;
    if z < 0.66 {
        let grit = hash((x * 1.3).floor() * 7.0 + (along * 3.0).floor()) > 0.93;
        if z < 0.6 && ((x + 400.0) % 26.0).abs() < 1.4 {
            return (Mat::White, 0.5);
        }
        if z > 0.635 {
            return (Mat::Metal, 0.6);
        }
        return (Mat::Road, 0.4 + if grit { -0.1 } else { 0.0 });
    }
    if z < 0.82 && z > 0.74 {
        let stud = (x / 1.8).floor() % 2.0 != 0.0;
        return (Mat::Yellow, if stud { 0.5 } else { 0.36 });
    }
    let slab = ((x / 9.0).floor() + (along / 3.0).floor()) % 2.0;
    (Mat::Road, 0.56 - slab * 0.05)
}

// The shop is a room of its own behind the glass.
fn shop(c: &mut Canvas) {
    const BACK: f64 = 1.9;
    rect(c, [100.0, 24.0, 138.0, 73.0], Mat::Wall, 0.4);
    rect(c, [103.0, 43.0, 82.0, 54.0], Mat::Lit, 0.8);
    let at = |x, y, z| CAM.project([x, y, z]);
    let floor = [
        at(103.0, 97.0, 1.0),
        at(185.0, 97.0, 1.0),
        at(185.0, 97.0, BACK),
        at(103.0, 97.0, BACK),
    ];
    quad(c, floor, Mat::White, 0.8);
    let joint = |c: &mut Canvas, (ax, ay): (f64, f64), (bx, by): (f64, f64)| {
        line(c, &[ax, ay, bx, by], 0.5, Mat::Metal, 0.7);
    };
    for i in 1..8 {
        let x = 103.0 + f64::from(i) * 10.2;
        joint(c, at(x, 97.0, 1.0), at(x, 97.0, BACK));
    }
    for z in [1.15, 1.35, 1.6] {
        joint(c, at(103.0, 97.0, z), at(185.0, 97.0, z));
    }
    for i in 0..3 {
        let x = 112.0 + f64::from(i) * 24.0;
        let lamp = [
            at(x, 43.0, 1.05),
            at(x + 10.0, 43.0, 1.05),
            at(x + 10.0, 43.0, 1.8),
            at(x, 43.0, 1.8),
        ];
        quad(c, lamp, Mat::White, 1.0);
    }
    fridge(c, at(103.0, 48.0, BACK), at(185.0, 97.0, BACK));
}

fn fridge(c: &mut Canvas, (x, y): (f64, f64), (right, bottom): (f64, f64)) {
    rect(c, [x, y, right - x, bottom - y], Mat::Glass, 0.72);
    for i in 0..8usize {
        for r in 0..5usize {
            let bottle = [x + 1.4 + i as f64 * 5.4, y + 2.0 + r as f64 * 4.6, 4.0, 3.4];
            rect(c, bottle, GOODS[(i * 3 + r) % 10], 0.56);
        }
    }
    for i in 0..9 {
        let bar = [x + f64::from(i) * 5.4, y, 0.7, bottom - y];
        rect(c, bar, Mat::Metal, 0.6);
    }
}

// What the shop and the machine throw onto the street.
fn night_light(c: &mut Canvas) {
    c.glow([40.0, 97.0, 240.0, 120.0], |x, y| {
        let spread = 50.0 + (y - 97.0) * 1.4;
        (1.05 - (x - 146.0).abs() / spread - (y - 97.0) / 40.0).clamp(0.0, 1.0)
    });
    c.glow([195.0, 97.0, 240.0, 120.0], |x, y| {
        (0.8 - hypot(x - 224.0, (y - 97.0) * 1.4) / 24.0).clamp(0.0, 1.0)
    });
    c.glow([0.0, 60.0, 100.0, 120.0], |x, y| {
        ((x - 40.0) / 90.0 - (y - 92.0).abs() / 60.0).clamp(0.0, 0.6)
    });
}

// How far the passer-by has come, 0..1; `None` while nobody is on the way.
fn passing(scene: &Scene) -> Option<f64> {
    let since = scene.event("pass");
    (since >= 0.0).then(|| since / PASS_S)
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let turning = t % 5.0 > 4.3;
    let page = if turning { 0.5 } else { -0.1 };
    let mut people = vec![
        Folk {
            skirt: Skirt::Of(Mat::Navy),
            look: [0.7, -0.2],
            yaw: Some(0.4),
            tall: 0.92,
            ..Folk::new("shop", "tanaka-yui", [147.0, 1.45])
        },
        Folk {
            look: [page, 0.8],
            arms: [
                Arm::front([-96.0, 430.0, -34.0, 420.0]),
                Arm::front([96.0, 430.0, 34.0, 420.0]),
            ],
            ..Folk::new("read", "endo", [124.0, 1.12])
        },
        Folk {
            facing: Facing::Away,
            trousers: Some(Mat::Dark),
            ..Folk::new("two", "hayashi", [163.0, 1.1])
        },
    ];
    if let Some(pass) = passing(scene) {
        people.push(Folk {
            yaw: Some(-0.55),
            look: [-0.6, 0.0],
            stride: (t * 5.0).sin(),
            ..Folk::new("pass", "misaki", [250.0 - pass * 220.0, 0.8])
        });
    }
    people
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    c.through(on_sky, |c| clouds(c, scene.t));
    moon_rabbit(c, scene);
    wires(c, scene);
    noodle_steam(c, scene);
    street(c, scene, crowd);
    moths(c, scene.t);
    let leaf = if c.light().night {
        Mat::Orange
    } else {
        Mat::Leaf
    };
    leaves(c, scene, leaf, 7);
}

// Everything from the back of the shop to the pavement.
fn street<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    let mut list = DrawList::default();
    list.add(1.7, |c| shelf(c, 128.0, 1.0));
    list.add(1.68, |c| shelf(c, 166.0, -1.0));
    list.add(1.45, |c| {
        crowd.draw(c, "shop");
    });
    list.add(1.12, |c| reader(c, crowd));
    list.add(1.1, |c| {
        crowd.draw(c, "two");
    });
    list.add(1.05, magazines);
    list.add(1.0, move |c| front(c, scene));
    list.add(0.95, vending);
    list.add(0.93, move |c| {
        c.placed([101.0, 99.0], [99.0, 101.0], 1.04, |c| banner(c, scene));
    });
    list.add(0.88, |c| {
        CAM.floor_shadow(c, 125.0, 0.88, 16.0, 0.2);
        c.placed([122.0, 97.0], [129.0, 102.0], 1.05, bike);
    });
    if let Some(pass) = passing(scene) {
        list.add(0.8, move |c| {
            CAM.floor_shadow(c, 250.0 - pass * 220.0, 0.8, 9.0, 0.24);
            crowd.draw(c, "pass");
        });
    }
    list.add(0.74, move |c| {
        let (x, y) = CAM.project([153.0, 97.0, 0.74]);
        CAM.floor_shadow(c, 153.0, 0.74, 7.0, 0.25);
        cat(c, scene, x, y - 1.0);
    });
    list.add(0.72, move |c| {
        c.placed([220.0, 104.0], [226.0, 107.0], 1.1, |c| can(c, scene));
    });
    list.paint(c);
}

// A shelf of goods seen from its aisle, on the side `s`.
fn shelf(c: &mut Canvas, x: f64, s: f64) {
    let (z0, z1) = (1.3, 1.75);
    let body = Cuboid::new([x - 4.0, x + 4.0], [74.0, 97.0], [z0, z1], Mat::Metal, 0.6);
    CAM.cuboid(c, &body);
    for r in 0..3usize {
        let y = 77.0 + r as f64 * 7.0;
        for i in 0..9usize {
            let z = z1 - (z1 - z0) * (i as f64 + 0.5) / 9.0;
            let side = x + s * 4.1;
            let (ax, ay) = CAM.project([side, y, z]);
            let low = CAM.project([side, y + 5.0, z]).1;
            let w = ((side - 146.0).abs() * 0.035).max(1.0);
            let tin = GOODS[(i * 3 + r * 5) % 10];
            rect(c, [ax - w / 2.0, ay, w, low - ay], tin, 0.56);
        }
    }

    // The end of the shelf faces the window.
    let (ax, ay) = CAM.project([x - 4.0, 74.0, z0]);
    for r in 0..3usize {
        for i in 0..3usize {
            let tin = [
                ax + 0.8 + i as f64 * 2.4 / z0,
                ay + 2.6 + r as f64 * 6.6 / z0,
                1.9 / z0,
                4.4 / z0,
            ];
            rect(c, tin, GOODS[(i * 5 + r * 3 + x as usize) % 10], 0.56);
        }
    }
}

// Somebody at the rack turns the pages.
fn reader(c: &mut Canvas, crowd: &Crowd) {
    let Some(Placed { x, y, k }) = crowd.draw(c, "read") else {
        return;
    };
    let k = k * 0.3;
    for (side, mat, light) in [(-1.0, Mat::White, 0.92), (1.0, Mat::Orange, 0.66)] {
        let out = x + side * 60.0 * k;
        #[rustfmt::skip]
        let page = [
            out, y - 400.0 * k, x, y - 380.0 * k, x, y - 290.0 * k, out, y - 312.0 * k,
        ];
        area(c, &page, mat, light);
    }
}

// The magazine rack under the window.
fn magazines(c: &mut Canvas) {
    let rack = Cuboid::new([104.0, 134.0], [86.0, 97.0], [1.02, 1.07], Mat::Dark, 0.5);
    CAM.cuboid(c, &rack);
    for i in 0..6usize {
        let (x, down) = (105.0 + i as f64 * 4.8, (i % 2) as f64);
        let cover = GOODS[(i * 3 + 1) % 10];
        rect(c, [x, 82.0 + down, 4.0, 7.0], cover, 0.54);
        rect(c, [x + 0.7, 83.0 + down, 2.6, 1.0], Mat::White, 0.9);
        oval(c, [x + 2.0, 86.4 + down, 1.1, 1.3], Mat::Skin, 0.6);
    }
}

// Window frames, the side wall, the door and the sign over them.
fn front(c: &mut Canvas, scene: &Scene) {
    for x in [103.0, 143.0, 184.0] {
        rect(c, [x, 43.0, 1.3, 54.0], Mat::Metal, 0.5);
    }
    rect(c, [103.0, 43.0, 82.0, 1.2], Mat::Metal, 0.55);
    rect(c, [103.0, 95.6, 82.0, 1.4], Mat::Metal, 0.55);
    for cell in c.cells([104.0, 44.0, 184.0, 96.0]) {
        // The glass mirrors the street.
        if ((cell.x - cell.y * 0.5 + 200.0) % 41.0).abs() < 3.0 {
            c.brighten(cell.k, 0.1);
        }
    }
    rect(c, [161.0, 47.0, 19.0, 9.0], Mat::Blue, 0.5);
    c.text("ATM", 162.4, 47.0, 8.0, paint(Mat::White, 0.95));
    side_wall(c);
    door(c, scene);
    signboard(c);
    c.placed([124.0, 31.0], [122.0, 28.4], 1.1, |c| sign(c, scene));
}

fn side_wall(c: &mut Canvas) {
    rect(c, [207.0, 43.0, 33.0, 54.0], Mat::Wall, 0.42);
    for y in (47..96).step_by(6) {
        rect(c, [207.0, f64::from(y), 33.0, 0.7], Mat::Wall, 0.3);
        let shift = if (f64::from(y) / 6.0) % 2.0 < 1.0 {
            0
        } else {
            4
        };
        for x in (207 + shift..240).step_by(8) {
            let joint = [f64::from(x), f64::from(y), 0.7, 6.0];
            rect(c, joint, Mat::Wall, 0.3);
        }
    }
}

// The striped board juts out over the pavement.
fn signboard(c: &mut Canvas) {
    let board = Cuboid::new([96.0, 246.0], [24.0, 41.0], [0.9, 1.0], Mat::White, 0.74);
    CAM.cuboid(c, &board);
    let (x, y) = CAM.project([96.0, 24.0, 0.9]);
    let bottom = CAM.project([96.0, 41.0, 0.9]).1;
    let h = (bottom - y) / 3.0;
    rect(c, [x, y, 240.0, h], Mat::Green, 0.55);
    rect(c, [x, y + h, 240.0, h], Mat::White, 0.76);
    rect(c, [x, y + 2.0 * h, 240.0, h], Mat::Orange, 0.52);
    rect(c, [x, y, 240.0, 1.0], Mat::White, 0.9);
    if c.light().night {
        c.glow([x, y, 240.0, bottom + 3.0], |_, _| 0.16);
    }
}

fn vending(c: &mut Canvas) {
    let case = Cuboid::new([211.0, 233.0], [54.0, 97.0], [0.92, 1.0], Mat::White, 0.62);
    CAM.cuboid(c, &case);
    let (x, y) = CAM.project([222.0, 97.0, 0.92]);
    c.placed([223.0, 97.0], [x, y], 1.06, samples);
}

// Cans behind glass, buttons, coin slot and tray.
fn samples(c: &mut Canvas) {
    rect(c, [212.0, 53.0, 22.0, 3.0], Mat::Red, 0.55);
    rect(c, [214.0, 57.5, 17.0, 20.0], Mat::Lit, 0.9);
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
    rect(c, [226.0, 83.0, 5.0, 3.0], Mat::Metal, 0.4);
    rect(c, [214.0, 89.0, 17.0, 5.0], Mat::Dark, 0.3);
}

fn bike(c: &mut Canvas) {
    for cx in [113.0, 131.0] {
        wheel(c, cx);
    }
    let frame = [
        113.0, 90.0, 117.0, 78.0, 129.0, 79.0, 122.0, 90.0, 113.0, 90.0,
    ];
    line(c, &frame, 1.1, Mat::Red, 0.5);
    line(c, &[117.0, 78.0, 122.0, 90.0], 1.1, Mat::Red, 0.5);
    let fork = [131.0, 90.0, 128.0, 74.0, 125.0, 73.0];
    line(c, &fork, 1.1, Mat::Red, 0.5);
    rect(c, [114.0, 76.0, 7.0, 1.6], Mat::Dark, 0.4);
    rect(c, [129.0, 74.0, 8.0, 6.0], Mat::Metal, 0.55);
}

fn wheel(c: &mut Canvas, cx: f64) {
    let rim: Vec<f64> = (0..=18)
        .flat_map(|i| {
            let a = f64::from(i) / 18.0 * std::f64::consts::TAU;
            [cx + a.cos() * 7.0, 90.0 + a.sin() * 7.0]
        })
        .collect();
    line(c, &rim, 0.9, Mat::Ink, 0.5);
    for i in 0..3 {
        let a = f64::from(i) * 1.05;
        let (dx, dy) = (a.cos() * 6.0, a.sin() * 6.0);
        let spoke = [cx - dx, 90.0 - dy, cx + dx, 90.0 + dy];
        line(c, &spoke, 0.4, Mat::Metal, 0.7);
    }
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

// The sliding door with its chime; somebody stands inside.
fn door(c: &mut Canvas, scene: &Scene) {
    // Shut unless somebody comes through.
    let since = scene.event("door");
    let cycle = if since < 0.0 { 9.0 } else { since };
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
        let x = 226.0 + (t * 5.1 + n * 2.0).sin() * 7.0 + (t * 11.0 + n).sin() * 1.6;
        let y = 52.0 + (t * 6.3 + n * 3.0).cos() * 3.0;
        point(c, x, y, Mat::White, 0.8);
    }
}
