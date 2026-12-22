//! The office, seen at an angle: blinds before the window, the plan on the board, three
//! desks with colleagues, a water cooler and a copier with a will of its own.

use super::props::{gust, plant, steam};
use super::*;
use crate::pixel::Mood;
use crate::pixel::crowd::{Joy, Stance, Talk};
use crate::pixel::space::{Cuboid, DrawList, Room, Surface, Wall};

const CAM: Camera = Camera::new([148.0, 36.0], [62.0, 192.0], [6.0, 76.0])
    .turned(0.4)
    .center([176.0, 38.0])
    .eye(34.0)
    .near(0.1);
const WALL_H: i32 = 70;
const TAU: f64 = std::f64::consts::TAU;
const COPY_S: f64 = 6.0;
const FLIGHT_S: f64 = 5.0;
const SEAT: f64 = 20.0;

pub(in crate::pixel) const BUERO: Place = Place {
    host: "okada",
    secrets: &[
        Secret::new("copy", [164.0, 82.0, 42.0, 38.0]),
        Secret::new("cactus", [138.0, 72.0, 16.0, 18.0]),
        Secret::new("board", [110.0, 10.0, 40.0, 30.0]),
        Secret::new("plane", [164.0, 70.0, 28.0, 12.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("copy", COPY_S)],
    wind: |scene| gust(scene.t, 8.0, 5.0, 2.0),
    still,
    people,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([130, WALL_H], window_wall);
    let right = c.sheet([142, WALL_H], folder_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::dots(|_, _, _| (Mat::Wall, 0.56))),
        floor: Some(Surface::tiles(130.0, 10.0, Mat::Teal, 0.4, 0.045)),
        ceiling: Some(Surface::dots(ceiling)),
    };
    CAM.room(c, &room);
    CAM.sun_floor(c, [98.0, 146.0], &[0.86], 0.22);
    Vec::new()
}

// Square panels, some of them lamps.
fn ceiling(u: f64, v: f64, _: f64) -> (Mat, f64) {
    if ((v * 3.0) % 1.0 - 0.5).abs() < 0.24 && (u % 0.5 - 0.25).abs() < 0.1 {
        return (Mat::White, 1.0);
    }
    let odd = ((u * 10.0).floor() + (v * 9.0).floor()) % 2.0;
    (Mat::White, 0.62 - odd * 0.03)
}

// The window onto the city with its tower, and the frame of the board.
fn window_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 130.0, 70.0], Mat::Wall, 0.72);
    rect(c, [26.0, 5.0, 62.0, 46.0], Mat::Metal, 0.55);
    c.rect(
        [27.6, 6.6, 58.8, 42.8],
        paint(Mat::Sky, |_, y| (y - 6.0) / 44.0),
    );
    for i in 0..6 {
        city_block(c, f64::from(i));
    }

    let tower = [68.0, 49.0, 71.0, 22.0, 72.0, 14.0, 73.0, 22.0, 76.0, 49.0];
    area(c, &tower, Mat::Red, 0.5);
    rect(c, [68.6, 32.0, 7.0, 1.4], Mat::White, 0.8);
    rect(c, [56.0, 6.0, 1.8, 43.0], Mat::Metal, 0.6);
    rect(c, [92.0, 6.0, 34.0, 23.0], Mat::Metal, 0.55);
    rect(c, [0.0, 67.0, 130.0, 3.0], Mat::Metal, 0.5);
}

fn city_block(c: &mut Canvas, i: f64) {
    let high = 14.0 + hash(i + 21.0) * 20.0;
    let x = 27.6 + i * 9.8;
    let wall = 0.34 + hash(i + 4.0) * 0.28;
    rect(c, [x, 49.4 - high, 9.0, high], Mat::House, wall);
    let mut r = 0.0;
    while r < high / 4.0 - 1.0 {
        for column in 0..3 {
            let column = f64::from(column);
            let window = [x + 1.4 + column * 2.6, 51.0 - high + r * 4.0, 1.5, 2.0];
            let lit = 0.4 + hash(i + r * 3.0 + column) * 0.3;
            rect(c, window, Mat::Win, lit);
        }
        r += 1.0;
    }
}

// Cupboards full of labelled folders.
fn folder_wall(c: &mut Canvas) {
    const SPINES: [Mat; 6] = [
        Mat::Blue,
        Mat::Blue,
        Mat::Red,
        Mat::Green,
        Mat::Yellow,
        Mat::Cream,
    ];
    rect(c, [0.0, 0.0, 142.0, 70.0], Mat::Wall, 0.64);
    rect(c, [0.0, 67.0, 142.0, 3.0], Mat::Metal, 0.5);
    for cupboard in 0..5usize {
        let x = 4.0 + cupboard as f64 * 24.0;
        rect(c, [x, 8.0, 22.0, 60.0], Mat::Metal, 0.5);
        for r in 0..5usize {
            let y = r as f64 * 11.6;
            rect(c, [x + 1.0, 10.0 + y, 20.0, 10.0], Mat::Dark, 0.4);
            for i in 0..6usize {
                let at = i as f64 * 3.2;
                let spine = SPINES[(i * 2 + r + cupboard) % 6];
                rect(c, [x + 1.6 + at, 11.0 + y, 2.8, 9.0], spine, 0.52);
                rect(c, [x + 2.2 + at, 13.0 + y, 1.5, 3.0], Mat::White, 0.9);
            }
        }
    }
}

// A colleague at a desk.
#[derive(Clone, Copy)]
struct Desk {
    id: &'static str,
    who: &'static str,
    x: f64,
    z: f64,
}

const fn desk(id: &'static str, who: &'static str, x: f64, z: f64) -> Desk {
    Desk { id, who, x, z }
}

const DESKS: [Desk; 3] = [
    desk("m", "nishida", 128.0, 0.84),
    desk("n", "endo", 170.0, 0.8),
    desk("l", "kimura", 150.0, 0.52),
];

fn colleague(desk: Desk) -> Folk {
    Folk {
        stance: Stance::Sitting(SEAT),
        ..Folk::new(desk.id, desk.who, [desk.x + 2.0, desk.z])
    }
}

fn people(scene: &Scene) -> Vec<Folk> {
    let [talking, thinking, reading] = DESKS.map(colleague);
    let joy = if scene.t % 23.0 > 20.0 {
        Joy::Delighted
    } else {
        Joy::Calm
    };
    vec![
        Folk {
            talk: Talk::Chatting,
            look: [0.5, 0.0],
            ..talking
        },
        Folk {
            mood: Mood::Thinking,
            ..thinking
        },
        Folk {
            look: [-0.4, 0.5],
            joy,
            ..reading
        },
    ]
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    let back = Wall::Back(1.0);
    CAM.hang(c, back, [86.0, 152.0], [9.0, 54.0], [66, 45], |c| {
        c.placed([124.0, 18.0], [32.0, 4.0], 0.93, |c| blinds(c, scene));
    });
    CAM.hang(c, back, [152.0, 188.0], [12.0, 36.0], [36, 24], |c| {
        c.placed([186.0, 26.0], [20.0, 12.0], 0.84, |c| plan(c, scene));
    });
    furniture(c, scene, crowd);
    let sway = scene.springs.cloth.x * 0.3 + (scene.t * 0.9).sin() * 0.02;
    plant(c, [232.0, 118.0], sway, 1.5);
    paper_plane(c, scene);
}

// A paper plane waits on the copier; touched, it flies a round through the office.
fn paper_plane(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("plane");
    let a = if since < FLIGHT_S {
        since / FLIGHT_S * TAU
    } else {
        0.0
    };
    let x = 180.0 - (1.0 - a.cos()) * 38.0;
    let y = 78.0 - a.sin() * 10.0 - (1.0 - a.cos()) * 24.0;
    // It points where it flies and dips its nose in the turns.
    let d = if a.sin() < 0.0 { 1.0 } else { -1.0 };
    let nose = [x + d * 11.0, y + a.cos() * d * 2.0];

    let [u, v] = nose;
    let wing = [u, v, x - d * 9.0, y - 6.0, x - d * 5.0, y];
    area(c, &wing, Mat::White, 0.96);
    let flap = [u, v, x - d * 5.0, y, x - d * 8.0, y + 4.0];
    area(c, &flap, Mat::White, 0.7);
    let keel = [u, v, x - d * 5.0, y, x - d * 3.0, y + 6.0];
    area(c, &keel, Mat::Metal, 0.6);
}

// Desks, cooler, cactus and copier, the farthest first.
fn furniture<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    let mut list = DrawList::default();
    list.add(CAM.depth(93.0, 0.92), cooler);
    for desk in DESKS {
        let Desk { id, x, z, .. } = desk;
        list.add(CAM.depth(x, z), move |c| {
            CAM.floor_shadow(c, x, z - 0.1, 20.0, 0.2);
            crowd.draw(c, id);
        });
        list.add(CAM.depth(x, z - 0.08), move |c| table(c, desk));
    }
    list.add(CAM.depth(162.0, 0.5), |c| {
        let at = [162.0, 59.0, 0.4];
        CAM.stand(c, [185.5, 84.0], at, 0.5, |c| cactus(c, scene));
    });
    list.add(CAM.depth(180.0, 0.36), |c| {
        CAM.floor_shadow(c, 178.0, 0.42, 12.0, 0.24);
        let at = [178.0, 76.0, 0.42];
        CAM.stand(c, [222.0, 98.0], at, 0.6, |c| copier(c, scene));
    });
    list.paint(c);
}

// The desk before a colleague; the screen shows us its back.
fn table(c: &mut Canvas, Desk { x, z, .. }: Desk) {
    let top = Cuboid::new(
        [x - 18.0, x + 18.0],
        [59.0, 61.0],
        [z - 0.16, z - 0.02],
        Mat::Wood,
        0.66,
    );
    CAM.cuboid(c, &top.edged());
    let front = Cuboid::new(
        [x - 17.0, x + 17.0],
        [61.0, 74.0],
        [z - 0.15, z - 0.14],
        Mat::Metal,
        0.56,
    );
    CAM.cuboid(c, &front);

    let k = 0.7 / CAM.depth(x, z - 0.1);
    monitor(c, CAM.project([x - 7.0, 59.0, z - 0.1]), k);

    // A stack of paper.
    let (u, v) = CAM.project([x + 10.0, 59.0, z - 0.1]);
    for i in 0..4 {
        let n = f64::from(i);
        let sheet = [u - 5.0 * k, v - (n + 1.0) * 1.1 * k, 9.0 * k, 1.1 * k];
        rect(c, sheet, Mat::White, 0.92 - f64::from(i % 2) * 0.2);
    }
}

fn monitor(c: &mut Canvas, (x, y): (f64, f64), k: f64) {
    let case = [x - 9.0 * k, y - 15.0 * k, 18.0 * k, 12.0 * k];
    rect(c, case, Mat::Dark, 0.4);
    let back = [x - 8.0 * k, y - 14.0 * k, 16.0 * k, 10.0 * k];
    rect(c, back, Mat::Dark, 0.52);
    let foot = [x - 1.4 * k, y - 3.0 * k, 3.0 * k, 3.0 * k];
    rect(c, foot, Mat::Metal, 0.5);
    oval(c, [x, y - 9.0 * k, 1.4 * k, 1.4 * k], Mat::Metal, 0.7);
}

// The water cooler.
fn cooler(c: &mut Canvas) {
    let (x, y) = CAM.project([93.0, 76.0, 0.94]);
    let k = 1.0 / CAM.depth(93.0, 0.94);
    CAM.floor_shadow(c, 93.0, 0.94, 6.0, 0.2);
    let body = [x - 5.0 * k, y - 24.0 * k, 10.0 * k, 24.0 * k];
    rect(c, body, Mat::White, 0.76);
    let bottle = [x, y - 31.0 * k, 4.6 * k, 7.0 * k];
    oval(c, bottle, Mat::Cyan, 0.82);
    let niche = [x - 3.0 * k, y - 19.0 * k, 6.0 * k, 4.0 * k];
    rect(c, niche, Mat::Dark, 0.4);
    let hot = [x - 2.0 * k, y - 18.0 * k, 1.4 * k, 2.0 * k];
    rect(c, hot, Mat::Red, 0.6);
    let cold = [x + 0.8 * k, y - 18.0 * k, 1.4 * k, 2.0 * k];
    rect(c, cold, Mat::Cyan, 0.7);
}

// The blinds sway together.
fn blinds(c: &mut Canvas, scene: &Scene) {
    for i in 0..6 {
        let n = f64::from(i);
        let y = 18.0 + n * 2.6;
        let d = scene.springs.cloth.x * n * 0.28;
        let slat = [
            92.0 + d,
            y,
            156.0 + d,
            y,
            156.0 + d,
            y + 1.3,
            92.0 + d,
            y + 1.3,
        ];
        area(c, &slat, Mat::Cream, 0.8);
    }
    let cord = [152.0, 18.0, 152.0 + scene.springs.sign.x * 0.5, 48.0];
    line(c, &cord, 0.4, Mat::Cream, 0.9);
}

// The board: a rising chart; poked, the real plan for lunch.
fn plan(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    if scene.since("board") < 7.0 {
        c.text("ラーメン", 169.0, 15.0, 8.4, paint(Mat::Red, 0.5));
        oval(c, [186.0, 32.0, 8.0, 3.0], Mat::Red, 0.5);
        oval(c, [186.0, 30.4, 7.0, 1.6], Mat::Yellow, 0.75);
        oval(c, [183.0, 30.0, 1.8, 1.0], Mat::White, 1.0);
        rect(c, [188.0, 27.0, 3.0, 3.4], Mat::Dark, 0.3);
        steam(c, t, [186.0, 29.0], 0.0, 3);
        return;
    }

    let grown = ((t * 0.8) % 9.0).floor();
    for i in 0..6 {
        let n = f64::from(i);
        let ripple = (n * 2.0).sin() * 1.4;
        let bar = [
            170.0 + n * 4.0,
            35.0 - 3.0 - n * 2.2 - ripple,
            2.6,
            3.0 + n * 2.2 + ripple,
        ];
        let (mat, light) = if n < grown {
            (Mat::Teal, 0.5)
        } else {
            (Mat::Cyan, 0.75)
        };
        rect(c, bar, mat, light);
    }
    line(c, &[169.0, 35.4, 196.0, 35.4], 0.7, Mat::Ink, 0.5);
    let trend = [170.0, 28.0, 178.0, 25.0, 184.0, 26.0, 193.0, 18.0];
    line(c, &trend, 0.8, Mat::Red, 0.5);
    let tip = [195.0, 16.0, 191.0, 17.4, 194.4, 20.4];
    area(c, &tip, Mat::Red, 0.5);
    for (y, w) in [(19.0, 6.0), (22.0, 5.0), (25.0, 6.0)] {
        rect(c, [197.0, y, w, 0.8], Mat::Ink, 0.5);
    }
}

// Poked, it shakes and prints pictures of a cat.
fn copier(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("copy");
    let jammed = e < 6.0;
    let shake = if jammed { (e * 40.0).sin() * 0.35 } else { 0.0 };
    let x = 206.0 + shake;
    let running = scene.event("copy");
    let p = if running < 0.0 { 0.0 } else { running / COPY_S };

    rect(c, [x, 66.0, 32.0, 32.0], Mat::Metal, 0.66);
    rect(c, [x, 64.0, 32.0, 3.0], Mat::White, 0.8);
    for (y, h) in [(76.0, 7.0), (86.0, 8.0)] {
        rect(c, [x + 2.0, y, 28.0, h], Mat::Metal, 0.5);
    }
    for y in [79.0, 89.6] {
        rect(c, [x + 12.0, y, 8.0, 1.0], Mat::Dark, 0.4);
    }
    rect(c, [x + 21.0, 68.0, 9.0, 5.0], Mat::Dark, 0.3);
    rect(c, [x + 22.0, 69.0, 5.0, 3.0], Mat::Green, 0.7);
    rect(c, [x + 1.0 + p * 28.0, 64.0, 2.4, 1.4], Mat::Cyan, 1.0);

    let pages = if jammed {
        1 + (e * 2.4).floor() as u32
    } else {
        1
    };
    for i in 0..pages {
        let n = f64::from(i);
        let (px, py) = if jammed {
            let q = (e * 2.4 - n).clamp(0.0, 1.0);
            (x - 11.0 * q - n * 2.0 * q, 72.0 + q * q * (20.0 + n))
        } else {
            let q = (p * 1.6).clamp(0.0, 1.0);
            (x - 11.0 * q, 72.0 + q * q * 5.0)
        };
        page(c, [px, py], if jammed { Print::Cat } else { Print::Text });
    }
}

#[derive(Clone, Copy)]
enum Print {
    Text,
    Cat,
}

fn page(c: &mut Canvas, [x, y]: [f64; 2], print: Print) {
    let paper = [x, y, x + 11.0, y - 1.0, x + 11.0, y + 6.0, x, y + 7.0];
    area(c, &paper, Mat::White, 0.95);
    match print {
        Print::Text => rect(c, [x + 2.0, y + 2.0, 6.0, 0.8], Mat::Ink, 0.5),
        Print::Cat => {
            oval(c, [x + 5.4, y + 3.4, 2.4, 2.0], Mat::Cat, 0.5);
            for ear in [4.0, 7.0] {
                point(c, x + ear, y + 1.2, Mat::Cat, 0.5);
            }
        }
    }
}

// It blooms when poked.
fn cactus(c: &mut Canvas, scene: &Scene) {
    let (t, e) = (scene.t, scene.since("cactus"));
    let bloom = if e < 8.0 {
        (e * 1.4).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let breath = 1.0 + (t * 1.5).sin() * 0.02;
    let pot = [181.0, 79.0, 190.0, 79.0, 189.0, 84.0, 182.0, 84.0];
    area(c, &pot, Mat::Orange, 0.5);
    oval(c, [185.5, 74.4, 3.4 * breath, 5.0], Mat::Leaf, 0.5);
    oval(c, [190.0, 74.0, 1.5, 2.6], Mat::Leaf, 0.55);
    oval(c, [181.0, 75.0, 1.4, 2.2], Mat::Leaf, 0.45);
    for i in 0..5 {
        let x = 183.6 + f64::from(i % 3) * 1.8;
        point(c, x, 71.6 + f64::from(i) * 1.4, Mat::White, 0.9);
    }
    if bloom <= 0.0 {
        return;
    }

    for i in 0..5 {
        let (sin, cos) = (f64::from(i) / 5.0 * TAU + t).sin_cos();
        let petal = [
            185.5 + cos * 2.4 * bloom,
            68.4 + sin * 2.1 * bloom,
            1.5 * bloom,
            1.4 * bloom,
        ];
        oval(c, petal, Mat::Purple, 0.75);
    }
    oval(c, [185.5, 68.4, 1.2, 1.2], Mat::Yellow, 0.85);
}
