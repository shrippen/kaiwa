//! The classroom: a wall of tall windows, two pupils at the board on their platform, the
//! organ with the globe, and the teacher's own desk in front.
//!
//! ```text
//!   left wall      back wall                        right wall
//!   windows        board, clock, two pupils         open door, drawings
//!                  lectern          organ
//!   curtain        ------------ our desk ------------------------
//! ```

use super::props::{clock_face, gust, wave};
use super::*;
use crate::pixel::canvas::inside;
use crate::pixel::crowd::{Arm, Facing, Joy, Skirt, Talk};
use crate::pixel::space::{Cuboid, DrawList, Room, Surface, Wall};

const CAM: Camera = Camera::new([120.0, 62.0], [4.0, 218.0], [-4.0, 101.0])
    .turned(0.2)
    .center([148.0, 62.0])
    .eye(48.0)
    .near(0.1);
const WALL_H: i32 = 105;
const TAU: f64 = std::f64::consts::TAU;
// How long a classmate looks in.
const PEEK_S: f64 = 7.0;
// The two stand on the platform, not on the floor, and are a little smaller.
const PLATFORM: f64 = 95.0;
const PUPIL_Z: f64 = 0.9;
// Head units from the soles to the eyes.
const EYES_UP: f64 = (752.0 - 192.0) * 0.3;

pub(in crate::pixel) const KLASSENZIMMER: Place = Place {
    host: "tanaka-sensei",
    secrets: &[
        Secret::new("board", [88.0, 24.0, 50.0, 32.0]),
        Secret::new("clock", [168.0, 10.0, 14.0, 16.0]),
        Secret::new("globe", [191.0, 48.0, 16.0, 20.0]),
        Secret::new("bug", [206.0, 104.0, 26.0, 14.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("chalk", 9.0), Event::new("peek", PEEK_S)],
    wind: |scene| gust(scene.t, 8.0, 4.6, 2.8),
    still,
    people,
    tick,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([214, WALL_H], board_wall);
    let right = c.sheet([150, WALL_H], door_wall);
    let left = c.sheet([150, WALL_H], window_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::Sheet(&left)),
        floor: Some(Surface::dots(boards)),
        ceiling: Some(Surface::dots(|u, v, _| {
            let lamp = ((v * 4.0) % 1.0 - 0.5).abs() < 0.16 && (u % 0.5 - 0.25).abs() < 0.12;
            (Mat::White, if lamp { 1.0 } else { 0.64 })
        })),
    };
    CAM.room(c, &room);
    sunlight(c);
    Vec::new()
}

// A cream wall, `width` wide, with wooden panelling below in stripes around `light`.
fn panelled(c: &mut Canvas, width: f64, [cream, wood]: [f64; 2]) {
    rect(c, [0.0, 0.0, width, 105.0], Mat::Cream, cream);
    let stripes = move |x: f64, _| wood - ((x / 6.0).floor() % 2.0) * 0.04;
    c.rect([0.0, 72.0, width, 33.0], paint(Mat::Wood, stripes));
}

// The board with its chalk, the class motto and the timetable.
fn board_wall(c: &mut Canvas) {
    panelled(c, 214.0, [0.68, 0.56]);
    rect(c, [0.0, 71.0, 214.0, 1.8], Mat::Wood, 0.74);
    rect(c, [34.0, 30.0, 138.0, 47.0], Mat::Wood, 0.5);
    let wiped = |x: f64, y: f64| 0.27 + hash((x / 5.0).floor() + (y / 4.0).floor() * 31.0) * 0.035;
    c.rect([36.0, 32.0, 134.0, 42.0], paint(Mat::Teal, wiped));
    rect(c, [34.0, 75.0, 138.0, 2.6], Mat::Wood, 0.76);
    let chalk = [
        Mat::White,
        Mat::Yellow,
        Mat::Red,
        Mat::White,
        Mat::Cyan,
        Mat::White,
    ];
    for (i, mat) in chalk.into_iter().enumerate() {
        rect(c, [60.0 + i as f64 * 9.0, 74.0, 5.0, 1.2], mat, 0.85);
    }
    rect(c, [150.0, 72.6, 9.0, 3.0], Mat::Blue, 0.5);

    rect(c, [78.0, 12.0, 50.0, 13.0], Mat::Wood, 0.44);
    rect(c, [79.4, 13.4, 47.0, 10.2], Mat::White, 0.94);
    c.text("なかよく", 82.0, 13.0, 10.0, paint(Mat::Ink, 0.5));
    timetable(c);
}

fn timetable(c: &mut Canvas) {
    rect(c, [176.0, 32.0, 22.0, 30.0], Mat::Wood, 0.5);
    rect(c, [177.4, 33.4, 19.0, 27.0], Mat::Cream, 0.85);
    for i in 0..5usize {
        for j in 0..4usize {
            let cell = [178.6 + i as f64 * 3.6, 36.0 + j as f64 * 6.0, 3.0, 4.6];
            rect(c, cell, GOODS[(i * 3 + j * 2) % 9], 0.66);
        }
    }
}

// The door stands open to the garden; the pupils' drawings are pinned up beside it.
fn door_wall(c: &mut Canvas) {
    panelled(c, 150.0, [0.62, 0.5]);
    rect(c, [0.0, 71.0, 150.0, 1.8], Mat::Wood, 0.7);
    rect(c, [14.0, 22.0, 42.0, 83.0], Mat::Wood, 0.46);
    rect(c, [17.0, 25.0, 36.0, 80.0], Mat::Lit, 0.66);
    rect(c, [17.0, 60.0, 36.0, 45.0], Mat::Green, 0.3);
    c.rect(
        [17.0, 25.0, 36.0, 34.0],
        paint(Mat::Sky, |_, y| 0.3 + y / 100.0),
    );
    for i in 0..6 {
        let n = f64::from(i);
        let bush = [20.0 + n * 6.0, 58.0 - hash(n) * 4.0, 5.0, 5.0];
        oval(c, bush, Mat::Leaf, 0.44 + hash(n + 2.0) * 0.2);
    }
    rect(c, [17.0, 60.0, 36.0, 2.4], Mat::Wood, 0.7);
    rect(c, [17.0, 86.0, 36.0, 19.0], Mat::Metal, 0.7);
    rect(c, [54.0, 25.0, 14.0, 80.0], Mat::Wood, 0.6);
    rect(c, [57.0, 32.0, 8.0, 26.0], Mat::Glass, 0.8);

    rect(c, [76.0, 28.0, 60.0, 34.0], Mat::Wood, 0.5);
    rect(c, [77.6, 29.6, 56.8, 30.8], Mat::Leaf, 0.5);
    for i in 0..8 {
        drawing(c, i);
    }
}

// A sheet of paper with a flower, a house or a face.
fn drawing(c: &mut Canvas, i: usize) {
    let x = 80.0 + (i % 4) as f64 * 13.4;
    let y = 32.0 + (i / 4) as f64 * 14.0;
    let colour = GOODS[(i * 3) % 7];
    rect(c, [x, y, 11.0, 12.0], Mat::White, 0.96);
    match i % 3 {
        0 => {
            oval(c, [x + 5.5, y + 5.0, 3.0, 3.0], colour, 0.6);
            rect(c, [x + 1.6, y + 9.0, 8.0, 1.8], Mat::Leaf, 0.6);
        }
        1 => {
            rect(c, [x + 3.0, y + 5.4, 5.0, 5.0], colour, 0.6);
            let roof = [x + 1.6, y + 5.4, x + 5.5, y + 2.0, x + 9.4, y + 5.4];
            area(c, &roof, Mat::Red, 0.5);
        }
        _ => {
            oval(c, [x + 5.5, y + 5.4, 2.2, 2.4], Mat::Skin, 0.7);
            rect(c, [x + 3.0, y + 8.0, 5.0, 2.8], colour, 0.6);
        }
    }
}

fn window_wall(c: &mut Canvas) {
    panelled(c, 150.0, [0.66, 0.54]);
    for i in 0..4 {
        window(c, i);
    }
    rect(c, [0.0, 68.0, 150.0, 3.0], Mat::Wood, 0.8);
}

fn window(c: &mut Canvas, i: i32) {
    let n = f64::from(i);
    let x = 6.0 + n * 37.0;
    rect(c, [x, 12.0, 33.0, 56.0], Mat::Wood, 0.52);
    c.rect(
        [x + 1.6, 13.6, 30.0, 53.0],
        paint(Mat::Sky, |_, v| v / 90.0),
    );
    for j in 0..5 {
        let j = f64::from(j);
        let tree = [x + 4.0 + j * 6.0, 62.0 - hash(j + n * 5.0) * 9.0, 5.0, 8.0];
        oval(c, tree, Mat::Leaf, 0.44 + hash(j + n) * 0.2);
    }
    oval(c, [x + 10.0 + n * 3.0, 25.0, 7.0, 3.0], Mat::White, 0.95);
    rect(c, [x + 15.6, 13.0, 1.8, 54.0], Mat::White, 0.85);
    rect(c, [x, 34.0, 33.0, 1.4], Mat::White, 0.85);
}

// The floor's boards.
fn boards(u: f64, v: f64, _: f64) -> (Mat, f64) {
    let (x, d) = (u * 214.0, v * 70.0);
    let row = (x / 9.0).floor();
    let gap = if (x / 9.0) % 1.0 < 0.07 { 0.16 } else { 0.0 };
    let end = (d + hash(row) * 20.0) % 21.0 < 0.5;
    let light = 0.6 + hash(row) * 0.08 - gap - if end { 0.14 } else { 0.0 };
    (Mat::Wood, light)
}

// Sun from the left: three broad bands over board and floor.
fn sunlight(c: &mut Canvas) {
    if c.light().night {
        return;
    }
    c.glow([0.0, 0.0, 240.0, 120.0], |x, y| {
        let q = x - y * 0.62;
        let bands = [(60.0, 78.0), (90.0, 108.0), (120.0, 134.0)];
        let lit = bands.iter().any(|&(from, to)| q > from && q < to);
        if lit && y > 12.0 { 0.42 } else { 0.0 }
    });
}

// The globe spins, faster after a poke.
fn tick(scene: &mut Scene, dt: f64) {
    const FRAMES_PER_S: f64 = 30.0;
    let since = scene.since("globe");
    let speed = if since < 5.0 {
        14.0 * (-since * 0.6).exp()
    } else {
        0.3
    };
    scene.own[0] += speed * 0.03 * (dt * FRAMES_PER_S);
}

// Somebody `tall` standing on the platform at `x`.
fn on_platform(id: &'static str, who: &'static str, x: f64, tall: f64) -> Folk {
    let (at_x, at_y) = CAM.project([x, PLATFORM, PUPIL_Z]);
    let k = CAM.eye_height() / CAM.depth(x, PUPIL_Z) / EYES_UP * tall;
    Folk {
        screen: Some([at_x, at_y, k]),
        ..Folk::new(id, who, [x, PUPIL_Z])
    }
}

// How far the classmate has come into the door, 0..1; `None` while nobody is there.
fn peeking(scene: &Scene) -> Option<f64> {
    let since = scene.event("peek");
    (since >= 0.0).then(|| (since.min(PEEK_S - since) / 1.6).min(1.0))
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let writes = scene.event("chalk") >= 0.0;
    let (swing, lift) = if writes {
        ((t * 9.0).sin() * 8.0, (t * 7.0).cos() * 10.0)
    } else {
        (0.0, 0.0)
    };
    let writing = [104.0, 330.0, 92.0 + swing, 214.0 + lift];
    let glad = if t % 17.0 > 13.0 {
        Joy::Delighted
    } else {
        Joy::Calm
    };
    let mut people = vec![
        Folk {
            facing: Facing::Away,
            skirt: Skirt::Of(Mat::Navy),
            arms: [Arm::default(), Arm::behind(writing)],
            ..on_platform("girl", "sakura", 140.0, 0.84)
        },
        Folk {
            trousers: Some(Mat::Navy),
            look: [-0.5, 0.1],
            yaw: Some(-0.25),
            talk: Talk::Chatting,
            joy: glad,
            arms: [Arm::front([-106.0, 410.0, -84.0, 330.0]), Arm::default()],
            ..on_platform("boy", "kenta", 168.0, 0.86)
        },
    ];
    if let Some(p) = peeking(scene) {
        people.push(Folk {
            yaw: Some(-0.4),
            look: [-0.7, 0.0],
            tall: 0.86,
            joy: Joy::Delighted,
            ..Folk::new("peek", "aoi", [242.0 - p * 22.0, 0.75])
        });
    }
    people
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    let back = Wall::Back(1.0);
    CAM.hang(c, back, [40.0, 174.0], [28.0, 70.0], [134, 42], |c| {
        chalk(c, scene)
    });
    CAM.hang(c, back, [176.0, 190.0], [8.0, 22.0], [14, 14], |c| {
        let e = scene.since("clock");
        let spun = (e < 5.0).then(|| e * 1.6 % 1.0);
        clock_face(c, [7.0, 7.0, 5.4], scene.clock, spun);
    });
    if scene.since("clock") < 4.0 {
        c.say("キンコン", 182.0, 12.0);
    }
    room_things(c, scene, crowd);
    curtain(c, scene);
    our_desk(c);
    beetle(c, scene);
}

// The platform with the two at the board, organ, door and lectern.
fn room_things<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    let mut list = DrawList::default();
    list.add(CAM.depth(150.0, 0.99), platform);
    list.add(CAM.depth(140.0, 0.93), move |c| girl(c, scene, crowd));
    list.add(CAM.depth(168.0, 0.92), move |c| boy(c, crowd));
    list.add(CAM.depth(204.0, 0.8), |c| organ(c, scene));
    if peeking(scene).is_some() {
        list.add(CAM.depth(217.0, 0.72), move |c| classmate(c, crowd));
    }
    list.add(CAM.depth(102.0, 0.7), lectern);
    list.paint(c);
}

fn platform(c: &mut Canvas) {
    let step = Cuboid::new([30.0, 178.0], [95.0, 101.0], [0.8, 0.995], Mat::Wood, 0.56);
    CAM.cuboid(c, &step.edged());
}

// She writes the next sign; chalk dust falls.
fn girl(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    let Some(at) = crowd.draw(c, "girl") else {
        return;
    };
    if scene.event("chalk") < 0.0 {
        return;
    }

    let t = scene.t;
    for i in 0..4 {
        let i = f64::from(i);
        let x = at.x + 9.0 + hash(i + (t * 6.0).floor()) * 4.0;
        let y = at.y - 40.0 + (t * 12.0 + i * 5.0) % 16.0;
        point(c, x, y, Mat::White, 0.8);
    }
}

// He holds the sponge's box.
fn boy(c: &mut Canvas, crowd: &Crowd) {
    let Some(at) = crowd.draw(c, "boy") else {
        return;
    };
    let q = at.k * 0.3;
    let x = at.x - 104.0 * q;
    rect(c, [x, at.y - 450.0 * q, 44.0 * q, 24.0 * q], Mat::Blue, 0.5);
    rect(c, [x, at.y - 428.0 * q, 44.0 * q, 9.0 * q], Mat::White, 0.9);
}

// Only what shows in the doorway.
fn classmate(c: &mut Canvas, crowd: &Crowd) {
    let edge = |z| CAM.project([217.0, 0.0, z]).0;
    // Whole columns strictly between the door's two edges.
    let (left, right) = (edge(0.88).floor() + 1.0, edge(0.66));
    c.through(inside([left, 0.0, right, 120.0]), |c| {
        crowd.draw(c, "peek");
    });
}

// The organ with the globe and a jug of flowers.
fn organ(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 204.0, 0.8, 14.0, 0.24);
    let case = Cuboid::new([190.0, 215.0], [68.0, 101.0], [0.74, 0.96], Mat::Wood, 0.42);
    CAM.cuboid(c, &case.edged());

    let (ax, ay) = CAM.project([191.0, 76.0, 0.74]);
    let (bx, by) = CAM.project([214.0, 80.0, 0.74]);
    let (w, h) = (bx - ax, by - ay);
    rect(c, [ax, ay, w, h], Mat::White, 0.95);
    for i in 0..9 {
        if i % 7 == 2 || i % 7 == 6 {
            continue;
        }
        let key = [ax + 1.6 + f64::from(i) * w / 9.0, ay, 1.3, h * 0.6];
        rect(c, key, Mat::Ink, 0.5);
    }

    globe(c, scene);
    flowers(c, scene);
}

fn globe(c: &mut Canvas, scene: &Scene) {
    let turn = scene.own[0];
    let (x, top) = CAM.project([197.0, 68.0, 0.85]);
    let y = top - 10.0;
    line(c, &[x, y + 7.0, x, y + 9.0], 1.2, Mat::Metal, 0.5);
    oval(c, [x, y + 9.4, 4.0, 1.2], Mat::Metal, 0.5);
    let sea = move |u: f64, v: f64| 0.66 - (u - x) * 0.03 - (v - y) * 0.02;
    c.oval([x, y, 6.4, 6.4], paint(Mat::Cyan, sea), &flat);
    for i in 0..6 {
        let a = turn + f64::from(i) / 6.0 * TAU;
        let front = a.cos();
        if front > 0.1 {
            let land = [
                x + a.sin() * 4.8,
                y - 2.0 + f64::from((i * 5) % 7) - 1.0,
                1.8 * front + 0.3,
                1.7,
            ];
            oval(c, land, Mat::Leaf, 0.55);
        }
    }
    #[rustfmt::skip]
    let arc = [
        x - 4.0, y - 6.4, x + 2.0, y - 7.8, x + 7.0, y - 2.0, x + 5.0, y + 6.0,
    ];
    line(c, &arc, 0.7, Mat::Yellow, 0.6);
}

fn flowers(c: &mut Canvas, scene: &Scene) {
    let (u, r) = CAM.project([210.0, 68.0, 0.82]);
    rect(c, [u - 2.0, r - 7.0, 4.6, 7.0], Mat::White, 0.85);
    let blooms = [Mat::Yellow, Mat::Red, Mat::Yellow, Mat::White, Mat::Orange];
    for (i, mat) in blooms.into_iter().enumerate() {
        let x = u - 5.0 + i as f64 * 2.6 + scene.springs.cloth.x * 0.3;
        let y = r - 13.0 - (i % 2) as f64 * 4.0;
        line(c, &[u, r - 6.0, x, y], 0.7, Mat::Leaf, 0.5);
        oval(c, [x, y, 2.2, 2.2], mat, 0.7);
    }
}

// The teacher's lectern with books.
fn lectern(c: &mut Canvas) {
    CAM.floor_shadow(c, 102.0, 0.7, 13.0, 0.26);
    let body = Cuboid::new([88.0, 116.0], [66.0, 101.0], [0.66, 0.8], Mat::Wood, 0.5);
    CAM.cuboid(c, &body.edged());
    let (ax, ay) = CAM.project([91.0, 71.0, 0.66]);
    let (bx, by) = CAM.project([113.0, 97.0, 0.66]);
    rect(c, [ax, ay, bx - ax, by - ay], Mat::Wood, 0.6);
    let (x, y) = CAM.project([104.0, 66.0, 0.73]);
    rect(c, [x - 7.0, y - 2.6, 13.0, 2.6], Mat::Red, 0.5);
    rect(c, [x - 6.0, y - 4.6, 12.0, 2.2], Mat::White, 0.92);
    rect(c, [x - 7.0, y - 7.0, 11.0, 2.6], Mat::Blue, 0.56);
}

// What is on the board: the next sign as it is written, praise when poked.
fn chalk(c: &mut Canvas, scene: &Scene) {
    const PRAISE: [&str; 7] = ["よ", "く", "で", "き", "ま", "し", "た"];
    const KANA: [&str; 7] = ["あ", "い", "う", "え", "お", "か", "き"];
    let e = scene.since("board");
    let writing = scene.event("chalk");
    let (word, written) = if e < 8.0 {
        (&PRAISE, (e * 3.0).floor())
    } else if writing < 0.0 {
        (&KANA, 5.0)
    } else {
        (&KANA, 5.0 + (writing / 4.5).floor())
    };
    for (i, letter) in word.iter().take(written as usize).enumerate() {
        let white = paint(Mat::White, 0.86);
        c.text(letter, 38.0 + i as f64 * 13.0, 6.0, 13.0, white);
    }
    if e >= 8.0 {
        line(c, &[40.0, 26.0, 104.0, 26.0], 0.8, Mat::Yellow, 0.7);
    }
}

// The curtain at the left edge swells in the draught.
fn curtain(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x.abs());
    let mut outline = vec![-2.0, 0.0, 9.0, 0.0];
    for i in 1..=8 {
        let n = f64::from(i);
        let tied = if i > 6 { (n - 6.0) * 2.0 } else { 0.0 };
        let swell = sway * n * 1.2 + wave(n, t * 0.5, 0.5);
        outline.extend([9.0 + n * 0.5 + swell - tied, n * 11.0]);
    }
    outline.extend([-2.0, 88.0]);
    let folds = move |x: f64, _| {
        let fold = (x * 0.5 + (t * 0.6).sin() * 0.3).floor() % 2.0;
        0.84 - if fold != 0.0 { 0.0 } else { 0.2 }
    };
    c.fill(&[outline], paint(Mat::Cream, folds), &flat);
}

// Our own desk with an open book, a pencil and the eraser.
fn our_desk(c: &mut Canvas) {
    let top = [70.0, 106.0, 236.0, 106.0, 246.0, 122.0, 54.0, 122.0];
    let grain = |x: f64, y: f64| 0.68 + (y * 1.8 + (x * 0.05).sin() * 2.0).sin() * 0.025;
    c.fill(&[top], paint(Mat::Wood, grain), &flat);
    line(c, &[70.0, 106.0, 236.0, 106.0], 1.0, Mat::Wood, 0.84);

    #[rustfmt::skip]
    let pages = [
        122.0, 109.0, 146.0, 108.0, 169.0, 109.0, 174.0, 120.0, 146.0, 119.0, 116.0, 120.0,
    ];
    area(c, &pages, Mat::White, 0.96);
    line(c, &[146.0, 108.4, 146.0, 119.0], 0.8, Mat::Metal, 0.6);
    for i in 0..3 {
        let n = f64::from(i);
        let y = 111.0 + n * 2.6;
        let left = [125.0 - n, y + 0.4, 142.0, y];
        line(c, &left, 0.5, Mat::Cyan, 0.7);
        let right = [150.0, y, 168.0 + n, y + 0.4];
        line(c, &right, 0.5, Mat::Cyan, 0.7);
    }

    line(c, &[178.0, 117.0, 196.0, 110.0], 1.6, Mat::Yellow, 0.62);
    line(c, &[195.0, 110.4, 198.0, 109.2], 1.6, Mat::Skin, 0.7);
    rect(c, [181.0, 109.0, 7.0, 4.0], Mat::White, 0.92);
    rect(c, [184.6, 109.0, 3.4, 4.0], Mat::Blue, 0.5);
}

// The beetle box on the desk; poked, the beetle flies a round.
fn beetle(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let e = scene.since("bug");
    let (x, y) = (218.0, 115.0);
    rect(c, [x - 11.0, y - 10.0, 22.0, 11.0], Mat::Glass, 0.85);
    rect(c, [x - 11.0, y - 11.0, 22.0, 2.0], Mat::Green, 0.6);
    rect(c, [x - 11.0, y - 1.0, 22.0, 2.4], Mat::Wood, 0.4);
    let twig = [x - 7.0, y - 1.0, x - 3.0, y - 6.0, x + 6.0, y - 3.0];
    line(c, &twig, 1.0, Mat::Wood, 0.5);

    let fly = e < 5.0;
    let p = if fly { e / 5.0 } else { 0.0 };
    let (dx, dy) = if fly {
        (
            (p * 9.0).sin() * 70.0 * p * (1.0 - p),
            (p * std::f64::consts::PI).sin() * 44.0,
        )
    } else {
        ((t * 0.3).sin() * 3.0, 0.0)
    };
    let (bx, by) = (x + 2.0 + dx, y - 3.0 - dy);
    oval(c, [bx, by, 3.4, 2.2], Mat::Ink, 0.5);
    let horn = [bx + 3.0, by - 0.6, bx + 6.4, by - 4.0];
    line(c, &horn, 1.0, Mat::Ink, 0.5);
    if fly && (t * 20.0).floor() % 2.0 != 0.0 {
        oval(c, [bx - 1.0, by - 3.6, 4.0, 1.6], Mat::White, 0.9);
    }
}
