//! The platform in the morning: the kiosk across the tracks, the station sign and clock,
//! a pigeon, people waiting and a train that comes and goes.

mod train;

use self::train::{Guest, Rider, Train, capybara, passenger, picture};
use super::*;
use crate::pixel::canvas::on_sky;
use crate::pixel::crowd::{Facing, Joy, Skirt, Talk};
use crate::pixel::space::DrawList;

// Looking along the platform, the vanishing point right of the person.
const CAM: Camera = Camera::new([134.0, 54.0], [108.0, 156.0], [24.0, 66.0]).center([104.0, 50.0]);
const TAU: f64 = std::f64::consts::TAU;
// The man who boards, and the phase from which he is inside.
const BOARDER: &str = "d";
const BOARDED: f64 = 7.4;

pub(in crate::pixel) const BAHNHOF: Place = Place {
    host: "schalter",
    secrets: &[
        Secret::new("train", [150.0, 34.0, 84.0, 56.0]),
        Secret::new("clock", [98.0, 16.0, 18.0, 22.0]),
        Secret::new("bird", [140.0, 94.0, 24.0, 16.0]),
        Secret::new("sign", [126.0, 8.0, 56.0, 26.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("train", train::RUN_S)],
    wind: |scene| 0.08 * scene.t.sin(),
    still,
    people,
    tick: train::tick,
    live,
    ..PLAIN
};

// The train's pictures, as `still` returns them.
// The first has its doors shut, the last open.
const DOOR_STEPS: usize = 4;

fn still(c: &mut Canvas) -> Vec<Sheet> {
    sky(c, 66.0);
    mountain(c);
    houses(c, [100.0, 246.0], 65.0, 12.0);
    ground(c);
    far_side(c);
    let open = |step| step as f64 / DOOR_STEPS as f64;
    (0..=DOOR_STEPS).map(|s| picture(c, open(s))).collect()
}

fn mountain(c: &mut Canvas) {
    #[rustfmt::skip]
    let slopes = [
        80.0, 62.0, 108.0, 46.0, 124.0, 40.0, 130.0, 36.0, 137.0, 40.0, 150.0, 48.0, 180.0, 56.0,
        240.0, 50.0, 240.0, 66.0, 80.0, 66.0,
    ];
    let haze = |_, y| 0.34 + (y - 40.0) * 0.01;
    c.fill(&[slopes], paint(Mat::Purple, haze), &flat);
    #[rustfmt::skip]
    let snow = [
        124.0, 40.0, 130.0, 36.0, 137.0, 40.0, 134.0, 42.0, 130.0, 40.0, 127.0, 43.0,
    ];
    area(c, &snow, Mat::White, 0.85);
}

// Platform and tracks below the horizon, the roof above it, dot by dot.
fn ground(c: &mut Canvas) {
    for cell in c.cells([0.0, 0.0, 240.0, 120.0]) {
        let (dx, dy) = (cell.x - 104.0, cell.y - 50.0);
        let found = if dy > 0.0 {
            platform(dx, dy).or_else(|| tracks(dx, dy))
        } else {
            roof(dx, dy)
        };
        if let Some((mat, light)) = found {
            c.recast(cell.k, mat, light);
        }
    }
}

// The floor one stands on, with its edge and the tactile strip.
fn platform(dx: f64, dy: f64) -> Option<(Mat, f64)> {
    let z = 12.0 / dy;
    let x = 134.0 + dx * z;
    if z >= 1.0 || x >= 156.0 {
        return None;
    }
    let (v, edge) = (1.0 - z, 156.0 - x);
    if edge < 1.6 {
        return Some((Mat::White, 0.8));
    }
    if edge > 4.0 && edge < 8.0 {
        let stud = (x * 1.6).floor() % 2.0 != 0.0 && (v * 160.0).floor() % 2.0 != 0.0;
        return Some((Mat::Yellow, 0.52 + if stud { 0.2 } else { 0.0 }));
    }
    let slab = ((x / 4.0).floor() + (v * 60.0).floor()) % 2.0;
    Some((Mat::Road, 0.66 - slab * 0.035))
}

// Lower than the platform: its flank, gravel, sleepers and rails.
fn tracks(dx: f64, dy: f64) -> Option<(Mat, f64)> {
    if dx <= 0.0 {
        return None;
    }
    let (low, flank) = (20.0 / dy, 22.0 / dx);
    if flank < 1.0 && dy * flank < 20.0 && dy * flank > 12.0 {
        return Some((Mat::Metal, 0.36));
    }
    if low >= 1.0 {
        return None;
    }
    let x = 134.0 + dx * low;
    let v = (1.0 - low) * 90.0;
    if (x - 162.0).abs() < 0.7 || (x - 174.0).abs() < 0.7 {
        return Some((Mat::Metal, 0.8));
    }
    if v % 2.0 < 0.9 && x > 159.0 && x < 177.0 {
        return Some((Mat::Wood, 0.36));
    }
    let grit = hash((x * 2.0).floor() + (v * 3.0).floor() * 7.0);
    Some((Mat::Dark, 0.4 + grit * 0.1))
}

// The platform's roof with its row of lamps.
fn roof(dx: f64, dy: f64) -> Option<(Mat, f64)> {
    let z = -30.0 / dy;
    let x = 134.0 + dx * z;
    if z >= 1.0 || x >= 158.0 || x <= 40.0 {
        return None;
    }
    let v = (1.0 - z) * 12.0;
    if v % 1.0 < 0.14 {
        return Some((Mat::Dark, 0.3));
    }
    if (x - 140.0).abs() < 1.6 && v % 1.0 > 0.3 && v % 1.0 < 0.8 {
        return Some((Mat::White, 1.0));
    }
    if x > 156.0 {
        return Some((Mat::Metal, 0.6));
    }
    Some((Mat::Dark, 0.46))
}

// The wall with posters, machines and the kiosk on the platform's other side.
fn far_side(c: &mut Canvas) {
    let wall = c.sheet([210, 42], |c| {
        rect(c, [0.0, 0.0, 210.0, 42.0], Mat::Cream, 0.6);
        rect(c, [0.0, 28.0, 210.0, 14.0], Mat::Teal, 0.5);
        rect(c, [0.0, 27.0, 210.0, 1.4], Mat::White, 0.8);
        posters(c);
        machine(c, 122.0, Mat::Red);
        machine(c, 136.0, Mat::Cyan);
        kiosk(c);
    });
    for cell in c.cells([0.0, 0.0, 103.0, 120.0]) {
        let z = -26.0 / (cell.x - 104.0);
        let y = 54.0 + (cell.y - 50.0) * z;
        if z < 1.0 && z > 0.0 && y > 24.0 && y < 66.0 {
            let u = ((1.0 - z) / 0.82).clamp(0.0, 0.999);
            c.paste(cell.k, &wall, wall.at(u, (y - 24.0) / 42.0), -0.06, 0);
        }
    }
}

fn posters(c: &mut Canvas) {
    for i in 0..9usize {
        let x = i as f64 * 23.0;
        rect(c, [6.0 + x, 8.0, 14.0, 17.0], Mat::Dark, 0.4);
        rect(c, [7.0 + x, 9.0, 12.0, 15.0], GOODS[(i * 3) % 7], 0.6);
        oval(c, [13.0 + x, 17.0, 4.0, 4.0], Mat::White, 0.8);
    }
}

// A drinks machine.
fn machine(c: &mut Canvas, x: f64, mat: Mat) {
    rect(c, [x, 9.0, 12.0, 33.0], mat, 0.56);
    rect(c, [x + 1.4, 11.0, 9.4, 15.0], Mat::Lit, 0.9);
    for r in 0..3usize {
        for i in 0..3usize {
            let can = [x + 2.4 + i as f64 * 2.8, 12.4 + r as f64 * 4.6, 1.9, 3.4];
            rect(c, can, GOODS[(i * 3 + r * 2) % 9], 0.56);
        }
    }
    rect(c, [x + 2.0, 34.0, 8.0, 4.0], Mat::Dark, 0.3);
}

fn kiosk(c: &mut Canvas) {
    rect(c, [154.0, 3.0, 50.0, 39.0], Mat::Teal, 0.4);
    rect(c, [156.0, 9.0, 46.0, 20.0], Mat::Lit, 0.8);
    c.text("キヨスク", 160.0, 2.4, 7.0, paint(Mat::White, 0.95));
    for r in 0..2usize {
        for i in 0..11usize {
            let item = [157.0 + i as f64 * 4.1, 12.0 + r as f64 * 9.0, 3.4, 6.0];
            rect(c, item, GOODS[(i * 3 + r) % 10], 0.6);
        }
    }
    rect(c, [154.0, 29.0, 50.0, 2.0], Mat::Wood, 0.7);
    for i in 0..9usize {
        let paper = if i % 2 != 0 { Mat::White } else { GOODS[i % 7] };
        let at = [156.0 + i as f64 * 5.2, 31.6, 4.6, 7.0];
        rect(c, at, paper, 0.8);
    }
}

// Poked a moment ago, the train brings a guest.
fn guest(scene: &Scene) -> Guest {
    if scene.since("train") < 8.0 {
        Guest::Aboard
    } else {
        Guest::Absent
    }
}

// The man who takes this train: he comes along the platform while it pulls in, waits,
// walks to the door and rides away.
#[derive(Clone, Copy)]
enum Boarder {
    Walking(f64),
    Waiting,
    Aboard(f64),
    Gone,
}

impl Boarder {
    // Hidden behind the person in front, where he waits, and at the door.
    const FROM: f64 = 116.0;
    const WAITS: f64 = 146.0;
    const DOOR: f64 = 155.0;
    const Z: f64 = 0.42;

    fn of(train: Train) -> Self {
        let (p, between) = (train.phase, |a: f64, b: f64, q: f64| a + (b - a) * q);
        let z = Self::Z + train.run();
        match p {
            _ if p < 3.2 => Self::Walking(between(Self::FROM, Self::WAITS, p / 3.2)),
            _ if p <= 5.0 => Self::Waiting,
            _ if p <= BOARDED => {
                let way = (p - 5.0) / (BOARDED - 5.0);
                Self::Walking(between(Self::WAITS, Self::DOOR, way))
            }
            _ if train.here() && z > 0.13 => Self::Aboard(z),
            _ => Self::Gone,
        }
    }

    // Where he stands, unless he is gone.
    fn at(self) -> Option<[f64; 2]> {
        match self {
            Self::Walking(x) => Some([x, Self::Z]),
            Self::Waiting => Some([Self::WAITS, Self::Z]),
            Self::Aboard(z) => Some([Self::DOOR + 2.0, z]),
            Self::Gone => None,
        }
    }
}

fn people(scene: &Scene) -> Vec<Folk> {
    let train = Train::of(scene);
    let mut people = waiting(scene, train);
    if !train.here() {
        return people;
    }
    for rider in train.riders(guest(scene)) {
        let Rider::Passenger { i, row, z } = rider else {
            continue;
        };
        let (id, who) = passenger(i, row);
        let talk = if i % 3 == 0 {
            Talk::Chatting
        } else {
            Talk::Silent
        };
        people.push(Folk {
            look: [-0.6, 0.2],
            yaw: Some(-0.3),
            talk,
            ..Folk::new(id, who, [159.5, z])
        });
    }
    people
}

// Those on the platform.
fn waiting(scene: &Scene, train: Train) -> Vec<Folk> {
    let t = scene.t;
    let glad = if t % 7.0 > 5.0 {
        Joy::Delighted
    } else {
        Joy::Calm
    };
    let mut people = vec![
        Folk {
            facing: Facing::Away,
            trousers: Some(Mat::Dark),
            ..Folk::new("a", "hayashi", [146.0, 0.84])
        },
        Folk {
            skirt: Skirt::Of(Mat::Navy),
            look: [0.8, 0.0],
            yaw: Some(0.4),
            talk: Talk::Chatting,
            ..Folk::new("b", "misaki", [142.0, 0.66])
        },
        Folk {
            look: [-0.7, 0.0],
            yaw: Some(-0.3),
            joy: glad,
            ..Folk::new("c", "kenta", [146.5, 0.64])
        },
        Folk {
            facing: Facing::Away,
            skirt: Skirt::Of(Mat::Red),
            ..Folk::new("e", "tanaka-yui", [128.0, 0.5])
        },
    ];
    let boarder = Boarder::of(train);
    if let Some(at) = boarder.at() {
        let walking = matches!(boarder, Boarder::Walking(_));
        people.push(Folk {
            yaw: Some(0.5),
            look: [0.8, 0.0],
            stride: if walking { (t * 7.0).sin() } else { 0.0 },
            trousers: Some(Mat::Dark),
            ..Folk::new(BOARDER, "sato-ken", at)
        });
    }
    people
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    let train = Train::of(scene);
    c.through(on_sky, |c| clouds(c, scene.t));
    if train.here() {
        arriving(c, scene, crowd, train);
    }
    platform_life(c, scene, crowd, train);

    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 66.0, 240.0, 120.0], dim * 0.5, |_, _, _, _| false);
    }
    leaves(c, scene, Mat::Purple, 10);
}

// The train with everybody in it.
fn arriving(c: &mut Canvas, scene: &Scene, crowd: &Crowd, train: Train) {
    let doors = (train.open() * DOOR_STEPS as f64).round() as usize;
    train.side(c, &scene.sheets[doors]);
    // Passengers sit behind the windows.
    c.through(
        |c, k| c.owner(k) == train::WINDOW,
        |c| {
            for rider in train.riders(guest(scene)) {
                match rider {
                    Rider::Guest(z) => capybara(c, z),
                    Rider::Passenger { i, row, .. } => {
                        crowd.draw(c, &passenger(i, row).0);
                    }
                }
            }
            if matches!(Boarder::of(train), Boarder::Aboard(_)) {
                crowd.draw(c, BOARDER);
            }
        },
    );
    train.front(c);
}

// Posts, people, bench, pigeon and the things hanging from the roof.
fn platform_life<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd, train: Train) {
    let mut list = DrawList::default();
    for z in [0.92, 0.62, 0.4] {
        list.add(z, move |c| post(c, z));
    }
    let mut standing = vec![
        ("a", 146.0, 0.84),
        ("b", 142.0, 0.66),
        ("c", 146.5, 0.64),
        ("e", 128.0, 0.5),
    ];
    // Who has boarded is drawn with the train.
    match Boarder::of(train) {
        Boarder::Walking(x) => standing.push((BOARDER, x, Boarder::Z)),
        Boarder::Waiting => standing.push((BOARDER, Boarder::WAITS, Boarder::Z)),
        Boarder::Aboard(_) | Boarder::Gone => {}
    }
    for (id, x, z) in standing {
        list.add(z, move |c| {
            CAM.floor_shadow(c, x, z, 2.0, 0.24);
            crowd.draw(c, id);
        });
    }
    list.add(0.3, |c| {
        CAM.stand(c, [225.0, 101.0], [121.0, 66.0, 0.36], 0.36, bench);
    });
    list.add(0.2, |c| {
        c.placed([203.0, 102.0], [148.0, 108.0], 1.2, |c| pigeon(c, scene));
    });
    list.add(0.46, |c| {
        c.placed([159.0, 10.0], [152.0, 0.0], 0.86, |c| name_board(c, scene));
    });
    list.add(0.45, |c| {
        c.placed([107.0, 10.0], [106.0, 6.0], 1.0, |c| {
            station_clock(c, scene)
        });
    });
    list.add(0.44, |c| {
        line(c, &[200.0, 0.0, 200.0, 8.0], 0.8, Mat::Metal, 0.5);
        c.placed([225.0, 14.0], [212.0, 8.0], 1.0, departures);
    });
    list.paint(c);
}

// A column holding the roof.
fn post(c: &mut Canvas, z: f64) {
    let (ax, ay) = CAM.project([116.0, 24.0, z]);
    let bottom = CAM.project([116.0, 66.0, z]).1;
    let w = 1.5 / z;
    let round = |x, _| 0.62 - (x - ax) / w * 0.12;
    c.rect([ax - w, ay, w * 2.0, bottom - ay], paint(Mat::Metal, round));
    let band = [ax - w, ay + (bottom - ay) * 0.5, w * 2.0, 3.0 / z];
    rect(c, band, Mat::Yellow, 0.55);
    let foot = [ax - w * 1.4, bottom - 1.4 / z, w * 2.8, 1.4 / z];
    rect(c, foot, Mat::Metal, 0.34);
}

// A bench with a forgotten umbrella.
fn bench(c: &mut Canvas) {
    let x = 212.0;
    rect(c, [x, 88.0, 26.0, 2.0], Mat::Orange, 0.56);
    rect(c, [x, 80.0, 26.0, 5.0], Mat::Orange, 0.5);
    for i in 1..3 {
        let gap = [x + f64::from(i) * 8.7, 80.0, 0.8, 10.0];
        rect(c, gap, Mat::Dark, 0.3);
    }
    for leg in [2.0, 22.0] {
        rect(c, [x + leg, 90.0, 1.4, 10.0], Mat::Metal, 0.4);
    }
    let umbrella = [x + 19.0, 99.0, x + 21.0, 84.0];
    line(c, &umbrella, 1.6, Mat::Cyan, 0.6);
    let handle = [x + 21.0, 84.0, x + 22.4, 81.0, x + 24.0, 82.6];
    line(c, &handle, 0.7, Mat::Wood, 0.7);
}

// It pecks, and flies off when poked, losing a feather.
fn pigeon(c: &mut Canvas, scene: &Scene) {
    let (t, f) = (scene.t, scene.since("bird"));
    let rest = 203.0 + (t * 0.4).sin() * 4.0;
    let (x, y) = if f < 5.0 {
        (rest - f * 26.0, 101.0 - f * 24.0 + (f * 3.0).sin() * 3.0)
    } else {
        (rest, 101.0)
    };
    if y > 8.0 {
        bird(c, scene, [x, y]);
    }
    if f < 4.0 {
        let across = (f * 4.0).sin() * 3.0;
        point(c, 200.0 + across, 90.0 + f * 3.0, Mat::White, 0.9);
        point(c, 200.6 + across, 90.6 + f * 3.0, Mat::White, 0.7);
    }
}

fn bird(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2]) {
    let (t, f) = (scene.t, scene.since("bird"));
    let flying = f < 5.0;
    let peck = if !flying && t % 7.0 < 0.6 { 2.6 } else { 0.0 };
    let bob = (t * 7.0).sin() * 0.5;
    oval(c, [x, y - 3.0, 3.8, 2.5], Mat::Dark, 0.62);
    let head = [x - 3.4 + bob * 0.4, y - 6.0 + peck, 1.7, 1.6];
    oval(c, head, Mat::Teal, 0.5);
    let eye = [x - 3.8 + bob * 0.4, y - 6.4 + peck];
    point(c, eye[0], eye[1], Mat::Orange, 0.8);
    let beak = [x - 6.0 + bob * 0.4, y - 5.8 + peck, 1.4, 0.8];
    rect(c, beak, Mat::Cream, 0.6);
    let tail = [x + 3.0, y - 3.0, x + 6.0, y - 2.0];
    line(c, &tail, 1.2, Mat::Dark, 0.5);

    if flying {
        let flap = (f * 24.0).sin() * 5.0;
        let wing = [x - 1.0, y - 4.0, x + 3.0, y - 4.0, x + 4.0, y - 5.0 - flap];
        area(c, &wing, Mat::Metal, 0.62);
        return;
    }
    line(c, &[x - 0.6, y - 1.0, x - 0.6, y + 1.0], 0.5, Mat::Red, 0.6);
    line(c, &[x + 1.0, y - 1.0, x + 1.4, y + 1.0], 0.5, Mat::Red, 0.6);
}

// The station's name swings in the wind; poked, it reads "conversation".
fn name_board(c: &mut Canvas, scene: &Scene) {
    let sway = scene.springs.sign.x;
    let (x, y) = (130.0, 15.0);
    for rod in [x + 8.0, x + 50.0] {
        let points = [rod, 10.0, rod + sway * 0.25, y];
        line(c, &points, 0.8, Mat::Metal, 0.5);
    }

    let swing = move |u: f64, v: f64| (u + (v - 10.0) * sway * 0.05, v);
    let mut band = |[left, right]: [f64; 2], [top, bottom]: [f64; 2], mat, light| {
        let outline = [left, top, right, top, right, bottom, left, bottom];
        c.fill(&[outline], paint(mat, light), &swing);
    };
    band([x, x + 58.0], [y, y + 25.0], Mat::White, 0.76);
    band([x, x + 58.0], [y + 14.6, y + 17.6], Mat::Teal, 0.5);
    band([x + 25.0, x + 33.0], [y + 14.6, y + 17.6], Mat::Red, 0.55);

    let shift = sway * 0.5;
    let ink = paint(Mat::Ink, 0.5);
    let name = if scene.since("sign") < 6.0 {
        "かいわ"
    } else {
        "あおば"
    };
    c.text(name, x + 10.0 + shift, y + 1.0, 12.6, ink);
    c.text("みどり", x + 2.0 + shift, y + 17.2, 4.6, ink);
    c.text("さくら", x + 34.0 + shift, y + 17.2, 4.6, ink);
}

// Shows the real time; the hands spin when poked.
fn station_clock(c: &mut Canvas, scene: &Scene) {
    let k = scene.since("clock");
    let spin = if k < 2.4 {
        (1.0 - (k / 2.4 * std::f64::consts::PI).cos()) * TAU * 3.0
    } else {
        0.0
    };
    let (x, y) = (107.0, 25.0);
    let clock = scene.clock;
    let minutes = f64::from(clock.minute) / 60.0;
    let h = (f64::from(clock.hour % 12) + minutes) / 12.0 * TAU + spin / 6.0;
    let m = minutes * TAU + spin;
    let s = f64::from(clock.second) / 60.0 * TAU;

    line(c, &[x, 10.0, x, 17.0], 1.0, Mat::Metal, 0.4);
    oval(c, [x, y, 8.0, 8.0], Mat::Dark, 0.4);
    oval(c, [x, y, 6.8, 6.8], Mat::White, 0.84);
    for i in 0..12 {
        let (sin, cos) = (f64::from(i) / 12.0 * TAU).sin_cos();
        point(c, x + sin * 5.6, y - cos * 5.6, Mat::Ink, 0.5);
    }
    for (turn, length, width, mat, light) in [
        (h, 3.2, 1.2, Mat::Ink, 0.5),
        (m, 5.0, 0.8, Mat::Ink, 0.5),
        (s, 5.0, 0.4, Mat::Red, 0.6),
    ] {
        let hand = [x, y, x + turn.sin() * length, y - turn.cos() * length];
        line(c, &hand, width, mat, light);
    }
}

// The departure board shows the word for the platform.
fn departures(c: &mut Canvas) {
    rect(c, [210.0, 14.0, 30.0, 16.0], Mat::Dark, 0.3);
    rect(c, [211.0, 15.4, 29.0, 13.0], Mat::Screen, 0.2);
    c.text("のりば", 212.0, 17.0, 8.0, paint(Mat::Green, 0.75));
}
