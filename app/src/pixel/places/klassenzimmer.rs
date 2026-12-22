//! The classroom seen from the teacher's desk: a board that is written on, a wall of
//! windows, five pupils at their desks.

use super::props::{clock_face, gust, wave};
use super::*;
use crate::pixel::crowd::{Arm, Joy, Lids, Stance, Talk};
use crate::pixel::space::{Cuboid, DrawList, Room, Surface};

// Looked down on from above the pupils' heads, the vanishing point near the top.
const CAM: Camera = Camera::new([122.0, 6.0], [62.0, 188.0], [-14.0, 78.0])
    .center([126.0, 3.0])
    .eye(42.0);
// Pupils are smaller than the people the camera expects.
const PUPIL_EYES: f64 = 33.0;
const SEAT: f64 = 6.0;
// The walls' sheets reach above the pictures on them.
const WALL_H: i32 = 92;
const PICTURE_TOP: f64 = 20.0;

pub(in crate::pixel) const KLASSENZIMMER: Place = Place {
    host: "tanaka-sensei",
    secrets: &[
        Secret::new("board", [94.0, 10.0, 84.0, 38.0]),
        Secret::new("clock", [178.0, 3.0, 14.0, 14.0]),
        Secret::new("globe", [188.0, 38.0, 16.0, 18.0]),
        Secret::new("bug", [212.0, 70.0, 20.0, 16.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("chalk", 9.0), Event::new("hand", 7.0)],
    wind: |scene| gust(scene.t, 8.0, 4.6, 2.8),
    still,
    people,
    tick,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = wall(c, 126, board_wall);
    let right = wall(c, 110, window_wall);
    let left = wall(c, 110, pupils_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::Sheet(&left)),
        floor: Some(Surface::dots(boards)),
        ceiling: Some(Surface::dots(|u, v, _| {
            let lamp = ((v * 4.0) % 1.0 - 0.5).abs() < 0.16 && (u - 0.55).abs() < 0.22;
            (Mat::White, if lamp { 1.0 } else { 0.66 })
        })),
    };
    CAM.room(c, &room);
    sunlight(c);
    Vec::new()
}

// A cream wall with its picture in the lower part.
fn wall(c: &mut Canvas, width: i32, picture: fn(&mut Canvas)) -> Sheet {
    c.sheet([width, WALL_H], |c| {
        let all = [0.0, 0.0, f64::from(width), f64::from(WALL_H)];
        rect(c, all, Mat::Cream, 0.7);
        c.placed([0.0, 0.0], [0.0, PICTURE_TOP], 1.0, picture);
    })
}

// Wooden panelling below the cream wall.
fn wainscot(c: &mut Canvas, width: f64) {
    rect(c, [0.0, 0.0, width, 72.0], Mat::Cream, 0.7);
    rect(c, [0.0, 52.0, width, 20.0], Mat::Wood, |x: f64, _| {
        0.6 - ((x / 5.0).floor() % 2.0) * 0.05
    });
}

fn board_wall(c: &mut Canvas) {
    wainscot(c, 126.0);
    rect(c, [0.0, 51.0, 126.0, 1.6], Mat::Wood, 0.76);
    rect(c, [26.0, 7.0, 84.0, 40.0], Mat::Wood, 0.5);
    for i in 0..12usize {
        let x = i as f64 * 10.5;
        rect(c, [x + 0.6, 53.6, 9.6, 16.0], Mat::Wood, 0.4);
        rect(c, [x + 1.6, 55.0, 7.6, 13.0], GOODS[(i * 5) % 9], 0.42);
    }
    rect(c, [28.0, 9.0, 80.0, 36.0], Mat::Teal, |x: f64, y: f64| {
        0.26 + hash((x / 5.0).floor() + (y / 4.0).floor() * 31.0) * 0.035
    });
    rect(c, [28.0, 45.0, 80.0, 2.0], Mat::Wood, 0.74);
    let chalk = [Mat::White, Mat::Yellow, Mat::Red, Mat::Cyan];
    for (i, mat) in chalk.into_iter().enumerate() {
        rect(c, [36.0 + i as f64 * 6.0, 44.4, 4.0, 1.0], mat, 0.85);
    }
}

fn window_wall(c: &mut Canvas) {
    wainscot(c, 110.0);
    for i in 0..4 {
        window(c, i);
    }
    rect(c, [0.0, 50.0, 110.0, 2.4], Mat::Wood, 0.8);
}

fn window(c: &mut Canvas, i: i32) {
    let n = f64::from(i);
    let x = 6.0 + n * 27.0;
    rect(c, [x - 1.6, 8.0, 25.0, 42.0], Mat::Wood, 0.5);
    rect(c, [x, 10.0, 22.0, 38.0], Mat::Sky, |_, v| (v - 10.0) / 44.0);
    for b in 0..3 {
        let b = f64::from(b);
        let high = 9.0 + hash(b + n * 3.0) * 13.0;
        let house = [x + b * 7.4, 48.0 - high, 7.0, high];
        rect(c, house, Mat::House, 0.4 + hash(b + n) * 0.25);
    }
    let cloud = [x + 6.0 + n * 3.0, 17.0 + f64::from(i % 2) * 5.0, 5.0, 2.0];
    oval(c, cloud, Mat::White, 0.92);
    rect(c, [x + 10.4, 10.0, 1.4, 38.0], Mat::White, 0.8);
    rect(c, [x, 28.0, 22.0, 1.0], Mat::White, 0.8);
}

// Drawings pinned up, bags on their hooks and the door.
fn pupils_wall(c: &mut Canvas) {
    wainscot(c, 110.0);
    rect(c, [0.0, 51.0, 110.0, 1.6], Mat::Wood, 0.76);
    rect(c, [6.0, 6.0, 50.0, 30.0], Mat::Wood, 0.5);
    rect(c, [7.6, 7.6, 46.8, 26.8], Mat::Leaf, 0.5);
    for i in 0..8 {
        drawing(c, i);
    }
    rect(c, [4.0, 39.0, 54.0, 2.0], Mat::Wood, 0.5);
    let bags = [Mat::Red, Mat::Navy, Mat::Red, Mat::Purple, Mat::Teal];
    for (i, mat) in bags.into_iter().enumerate() {
        let x = 7.0 + i as f64 * 10.4;
        rect(c, [x, 41.0, 8.0, 10.0], mat, 0.5);
        rect(c, [x, 41.0, 8.0, 5.0], mat, 0.62);
        rect(c, [x + 3.0, 46.0, 2.0, 1.4], Mat::Yellow, 0.8);
    }
    rect(c, [64.0, 4.0, 34.0, 68.0], Mat::Wood, 0.46);
    rect(c, [66.0, 6.0, 30.0, 66.0], Mat::Wood, 0.66);
    rect(c, [69.0, 12.0, 24.0, 22.0], Mat::Glass, 0.8);
    rect(c, [80.0, 12.0, 1.2, 22.0], Mat::Wood, 0.5);
    rect(c, [90.0, 40.0, 2.0, 7.0], Mat::Dark, 0.4);
}

// A sheet of paper with a flower, a house or a face.
fn drawing(c: &mut Canvas, i: usize) {
    let x = 10.0 + (i % 4) as f64 * 11.4;
    let y = 9.6 + (i / 4) as f64 * 12.4;
    let colour = GOODS[(i * 3) % 7];
    rect(c, [x, y, 9.0, 10.0], Mat::White, 0.96);
    match i % 3 {
        0 => {
            oval(c, [x + 4.5, y + 4.0, 2.4, 2.4], colour, 0.6);
            rect(c, [x + 1.0, y + 7.4, 7.0, 1.6], Mat::Leaf, 0.6);
        }
        1 => {
            rect(c, [x + 2.4, y + 4.4, 4.4, 4.0], colour, 0.6);
            let roof = [x + 1.4, y + 4.4, x + 4.6, y + 1.6, x + 7.8, y + 4.4];
            area(c, &roof, Mat::Red, 0.5);
        }
        _ => {
            oval(c, [x + 4.5, y + 4.6, 1.8, 2.0], Mat::Skin, 0.7);
            rect(c, [x + 2.6, y + 6.6, 4.0, 2.4], colour, 0.6);
        }
    }
    point(c, x + 4.5, y, Mat::Red, 0.6);
}

// The floor's boards.
fn boards(u: f64, v: f64, _: f64) -> (Mat, f64) {
    let x = u * 126.0;
    let row = (x / 7.0).floor();
    let gap = if (x / 7.0) % 1.0 < 0.07 { 0.16 } else { 0.0 };
    let end = (v * 1.6 * 30.0 + hash(row) * 20.0) % 17.0 < 0.5;
    let light = 0.6 + hash(row) * 0.1 - gap - if end { 0.14 } else { 0.0 };
    (Mat::Wood, light)
}

// Sunlight falls from the windows across the floor.
fn sunlight(c: &mut Canvas) {
    if c.light().night {
        return;
    }
    for i in 0..3 {
        let z0 = 0.92 - f64::from(i) * 0.17;
        let z1 = z0 - 0.1;
        let at = |x, z| CAM.project([x, 78.0, z]);
        let (a, b) = (at(186.0, z0), at(186.0, z1));
        let (far, near) = (at(140.0, z1 - 0.03), at(140.0, z0 - 0.03));
        let area = [near.0.min(far.0), a.1, a.0.max(b.0), far.1 + 4.0];
        c.glow(area, |_, y| {
            let t = (y - a.1) / (b.1 - a.1);
            if t > 0.0 && t < 1.0 { 0.7 } else { 0.0 }
        });
    }
}

// The globe spins, faster after a poke.
fn tick(scene: &mut Scene, dt: f64) {
    const FRAMES_PER_S: f64 = 30.0;
    let since = scene.since("globe");
    let speed = if since < 5.0 {
        14.0 * (-since * 0.6).exp()
    } else {
        0.6
    };
    scene.own[0] += speed * 0.03 * (dt * FRAMES_PER_S);
}

// One place in the class.
#[derive(Clone, Copy)]
struct Seat {
    id: &'static str,
    who: &'static str,
    x: f64,
    z: f64,
}

const fn seat(id: &'static str, who: &'static str, x: f64, z: f64) -> Seat {
    Seat { id, who, x, z }
}

const SEATS: [Seat; 5] = [
    seat("a", "sakura", 108.0, 0.95),
    seat("b", "daiki", 137.0, 0.95),
    seat("c", "tanaka-yui", 158.0, 0.95),
    seat("d", "kenta", 126.0, 0.67),
    seat("e", "yui", 160.0, 0.67),
];
const WRITER: &str = "a";

fn pupil(seat: Seat) -> Folk {
    Folk {
        stance: Stance::Sitting(SEAT),
        eyes: Some(PUPIL_EYES),
        ..Folk::new(seat.id, seat.who, [seat.x, seat.z])
    }
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let [a, b, c, d, e] = SEATS.map(pupil);
    let dozing = t % 13.0 > 8.0;
    // A hand goes up now and then.
    let hand =
        (scene.event("hand") >= 0.0).then(|| [96.0, 330.0, 104.0 + (t * 8.0).sin() * 6.0, 190.0]);
    let joy = |yes: bool| if yes { Joy::Delighted } else { Joy::Calm };
    vec![
        Folk {
            look: [0.0, 0.8],
            ..a
        },
        Folk {
            lids: if dozing { Lids::Shut } else { Lids::Blinking },
            roll: dozing.then(|| (t * 0.8).sin() * 0.06),
            ..b
        },
        Folk {
            look: [-0.5, 0.0],
            ..c
        },
        Folk {
            arms: [d.arms[0], hand.map_or(d.arms[1], Arm::front)],
            talk: if hand.is_some() {
                Talk::Chatting
            } else {
                Talk::Silent
            },
            joy: joy(hand.is_none() && t % 9.0 < 1.4),
            ..d
        },
        Folk {
            yaw: Some(-0.2),
            look: [-0.6, 0.1],
            joy: joy(t % 7.0 > 5.0),
            ..e
        },
    ]
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    CAM.wall(c, 1.0, |c| {
        chalk(c, scene);
        wall_clock(c, scene);
    });
    let mut list = DrawList::default();
    list.add(0.99, |c| {
        let cupboard = Cuboid::new([174.0, 188.0], [55.0, 78.0], [0.88, 0.97], Mat::Wood, 0.5);
        CAM.cuboid(c, &cupboard.edged());
    });
    list.add(0.9, |c| globe(c, scene));
    list.add(0.57, |c| curtain(c, scene));
    for seat in SEATS {
        let t = scene.t;
        list.add(seat.z + 0.03, move |c| chair(c, seat));
        list.add(seat.z, move |c| {
            crowd.draw(c, seat.id);
        });
        list.add(seat.z - 0.02, move |c| desk(c, seat, t));
    }
    list.add(0.6, |c| beetle(c, scene));
    list.paint(c);
}

// Chalk writes letter by letter; praise when the board is poked.
fn chalk(c: &mut Canvas, scene: &Scene) {
    const PRAISE: [&str; 7] = ["よ", "く", "で", "き", "ま", "し", "た"];
    const KANA: [&str; 5] = ["あ", "い", "う", "え", "お"];
    const STEP: f64 = 14.0;
    const PER_LINE: usize = 5;
    // All of it stands there once the writing is over.
    const DONE: f64 = 12.0;
    let t = scene.t;
    let poked = scene.since("board");
    let writing = scene.event("chalk");
    let (word, written): (&[&str], f64) = if poked < 8.0 {
        (&PRAISE, poked * 4.0)
    } else {
        (&KANA, if writing < 0.0 { DONE } else { writing })
    };
    let n = written.floor() as usize;
    let cell = |i: usize| ((i % PER_LINE) as f64 * STEP, (i / PER_LINE) as f64 * STEP);
    for (i, letter) in word.iter().take(n).enumerate() {
        let (x, y) = cell(i);
        let white = paint(Mat::White, 0.84);
        c.text(letter, 93.0 + x, 15.0 + y, 13.0, white);
    }
    if n >= word.len() {
        return;
    }

    // The chalk and its dust.
    let (cx, cy) = cell(n);
    let x = 97.0 + cx + (t * 14.0).sin() * 3.0;
    let y = 22.0 + cy + (t * 11.0).cos() * 3.0;
    rect(c, [x, y, 3.0, 1.4], Mat::White, 1.0);
    for k in 0..3 {
        let k = f64::from(k);
        let across = x + hash(k + (t * 9.0).floor()) * 4.0;
        let down = y + 3.0 + (t * 14.0 + k * 4.0) % 10.0;
        point(c, across, down, Mat::White, 0.7);
    }
}

fn wall_clock(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("clock");
    let spun = (e < 5.0).then(|| e * 1.6 % 1.0);
    clock_face(c, [181.0, 13.0, 5.0], scene.clock, spun);
    if e < 4.0 {
        c.say("キンコン", 176.0 + (e * 50.0).sin() * 0.5, 20.0);
    }
}

fn globe(c: &mut Canvas, scene: &Scene) {
    let turn = scene.own[0];
    let (x, y) = CAM.project([185.0, 46.6, 0.9]);
    line(c, &[x, y + 7.0, x, y + 5.0], 1.2, Mat::Metal, 0.5);
    oval(c, [x, y + 7.6, 4.0, 1.2], Mat::Metal, 0.5);
    let sea = move |u: f64, v: f64| 0.66 - (u - x) * 0.03 - (v - y) * 0.02;
    c.oval([x, y, 6.0, 6.0], paint(Mat::Cyan, sea), &flat);
    for i in 0..6 {
        let a = turn + f64::from(i) / 6.0 * std::f64::consts::TAU;
        let front = a.cos();
        if front > 0.1 {
            let land = [
                x + a.sin() * 4.6,
                y - 2.0 + f64::from((i * 5) % 7) - 1.0,
                1.7 * front + 0.3,
                1.6,
            ];
            oval(c, land, Mat::Leaf, 0.55);
        }
    }
    #[rustfmt::skip]
    let arc = [
        x - 4.0, y - 6.0, x + 2.0, y - 7.4, x + 6.6, y - 2.0, x + 5.0, y + 5.0,
    ];
    line(c, &arc, 0.7, Mat::Yellow, 0.6);
}

// Curtain at the near end of the window wall, swelling into the room.
fn curtain(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x);
    let at = |y, z| CAM.project([188.0, y, z]);
    let a = at(2.0, 0.62);
    let hem = at(58.0, 0.62).1;
    let mut outline = vec![a.0, a.1];
    for k in 0..=6 {
        let k = f64::from(k);
        let swell = sway.abs() * k * 1.6 + wave(k, t, 0.5);
        outline.extend([a.0 - swell, a.1 + k * (hem - a.1) / 6.0]);
    }
    for (x, y) in [at(60.0, 0.56), at(2.0, 0.56)] {
        outline.extend([x, y]);
    }
    let folds = move |x: f64, _| {
        let fold = (x * 0.6 + t.sin() * 0.3).floor() % 3.0;
        0.82 - if fold != 0.0 { 0.0 } else { 0.13 }
    };
    c.fill(&[outline], paint(Mat::Cream, folds), &flat);
}

fn chair(c: &mut Canvas, Seat { x, z, .. }: Seat) {
    let back = z + 0.03;
    let at = |x, y| CAM.project([x, y, back]);
    CAM.floor_shadow(c, x, z - 0.06, 16.0, 0.2);
    for s in [-1.0, 1.0] {
        let ((ax, ay), (bx, by)) = (at(x + s * 7.0, 52.0), at(x + s * 7.0, 78.0));
        line(c, &[ax, ay, bx, by], 1.0 / z, Mat::Metal, 0.5);
    }
    let (a, b) = (at(x - 8.0, 53.0), at(x + 8.0, 59.0));
    rect(c, [a.0, a.1, b.0 - a.0, b.1 - a.1], Mat::Wood, 0.5);
}

// The desk before a pupil, with an open book.
fn desk(c: &mut Canvas, seat: Seat, t: f64) {
    const TOP: f64 = 61.0;
    let Seat { id, x, z, .. } = seat;
    let (near, far) = (z - 0.15, z - 0.015);
    for s in [-1.0, 1.0] {
        for (depth, light) in [(far, 0.36), (near + 0.01, 0.54)] {
            let (ax, ay) = CAM.project([x + s * 12.0, TOP + 2.0, depth]);
            let (bx, by) = CAM.project([x + s * 12.0, 78.0, depth]);
            line(c, &[ax, ay, bx, by], 1.0 / depth, Mat::Metal, light);
        }
    }
    let drawer = Cuboid::new(
        [x - 11.4, x + 11.4],
        [TOP + 2.0, TOP + 6.4],
        [near + 0.01, far - 0.02],
        Mat::Metal,
        0.46,
    );
    CAM.cuboid(c, &drawer);
    let board = Cuboid::new(
        [x - 13.4, x + 13.4],
        [TOP, TOP + 1.8],
        [near, far],
        Mat::Wood,
        0.66,
    );
    CAM.cuboid(c, &board.edged());

    let middle = (near + far) / 2.0;
    let k = 1.0 / middle;
    let book = CAM.project([x - 3.0, TOP, middle]);
    open_book(c, book, k);

    // A box of crayons.
    let (qx, qy) = CAM.project([x + 9.0, TOP, middle]);
    let case = [qx - 2.4 * k, qy - 1.4 * k, 5.0 * k, 1.7 * k];
    rect(c, case, GOODS[x as usize % 9], 0.55);
    point(c, qx - 1.6 * k, qy - 1.0 * k, Mat::White, 0.9);
    if id == WRITER {
        writing(c, book, k, (t * 7.0).sin() * 1.2);
    }
}

fn open_book(c: &mut Canvas, (x, y): (f64, f64), k: f64) {
    #[rustfmt::skip]
    let pages = [
        x - 6.0 * k, y + 1.2 * k, x - 4.6 * k, y - 1.2 * k, x, y - 0.8 * k,
        x + 4.6 * k, y - 1.2 * k, x + 6.0 * k, y + 1.2 * k, x, y + 1.6 * k,
    ];
    area(c, &pages, Mat::White, 0.96);
    let fold = [x, y - 0.8 * k, x, y + 1.5 * k];
    line(c, &fold, 0.5, Mat::Metal, 0.5);
    for s in [-1.0, 1.0] {
        let text = [x + s * 1.6 * k, y + 0.3 * k, x + s * 4.0 * k, y + 0.1 * k];
        line(c, &text, 0.5, Mat::Metal, 0.4);
    }
}

// A pencil and the hand that moves it.
fn writing(c: &mut Canvas, (x, y): (f64, f64), k: f64, u: f64) {
    let pencil = [x + 3.0 * k + u, y + 0.6 * k, x + 4.6 * k + u, y - 3.0 * k];
    line(c, &pencil, 0.7, Mat::Yellow, 0.7);
    let hand = [x + 4.4 * k + u, y - 1.4 * k, 1.4 * k, 1.2 * k];
    oval(c, hand, Mat::Skin, 0.6);
}

// The beetle box on the sill; poked, the beetle flies a round.
fn beetle(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let e = scene.since("bug");
    let (x, y) = CAM.project([186.0, 56.0, 0.66]);
    rect(c, [x - 9.0, y - 7.0, 15.0, 8.0], Mat::Glass, 0.85);
    rect(c, [x - 9.0, y - 8.0, 15.0, 1.6], Mat::Green, 0.6);
    rect(c, [x - 9.0, y - 0.6, 15.0, 2.4], Mat::Wood, 0.4);

    let fly = e < 5.0;
    let p = if fly { e / 5.0 } else { 0.0 };
    let (dx, dy) = if fly {
        (
            (p * 9.0).sin() * 60.0 * p * (1.0 - p),
            (p * std::f64::consts::PI).sin() * 34.0,
        )
    } else {
        ((t * 0.5).sin() * 3.0, 0.0)
    };
    let (bx, by) = (x - 3.0 + dx, y - 1.6 - dy);
    oval(c, [bx, by, 3.0, 1.9], Mat::Ink, 0.5);
    let horn = [bx + 2.6, by - 0.6, bx + 5.4, by - 3.2];
    line(c, &horn, 0.9, Mat::Ink, 0.5);
    if fly && (t * 20.0).floor() % 2.0 != 0.0 {
        oval(c, [bx - 1.0, by - 3.0, 3.4, 1.4], Mat::White, 0.9);
    }
}
