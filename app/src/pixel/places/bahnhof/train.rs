//! The train: when it comes and goes, its long picture, and who rides it.
//!
//! ```text
//!   where it is, as `phase`:  0 ..... 3.4 ......... 12 ..... 15.6 ..... 17
//!                             coming   standing      leaving   gone
//!   One event brings it in, the next takes it away again.
//! ```

use super::CAM;
use crate::pixel::STAGE_W;
use crate::pixel::canvas::{Canvas, Sheet, paint};
use crate::pixel::look::{Mat, fade_order};
use crate::pixel::places::{oval, point, rect};
use crate::pixel::scene::Scene;

pub(super) const RUN_S: f64 = 14.0;
const SIZE: [i32; 2] = [760, 108];
// Owner of the dots where one can see into the train, and of the rest of it.
pub(super) const WINDOW: u8 = 7;
const PANEL: u8 = 8;
// Phases: where it starts to stand, to leave, and is gone.
const STANDING: f64 = 3.4;
const LEAVING: f64 = 12.0;
// How near its face comes before it halts, already outside the picture.
const HALT_NEAR: f64 = 0.08;
const GONE: f64 = 15.6;
// Resting phases: at the platform, and far away.
const AT_PLATFORM: f64 = 8.0;
const AWAY: f64 = 17.0;
// Slots of `scene.own`: whether it is away, and the event that last moved it.
const IS_AWAY: usize = 0;
const MOVED_BY: usize = 1;

/// Every run of the event turns "here" into "away" and back.
pub(super) fn tick(scene: &mut Scene, _: f64) {
    let turn = scene.turn() as f64;
    if scene.event("train") < 0.0 || scene.own[MOVED_BY] == turn {
        return;
    }
    scene.own[MOVED_BY] = turn;
    scene.own[IS_AWAY] = 1.0 - scene.own[IS_AWAY];
}

/// How the train is right now.
#[derive(Clone, Copy)]
pub(super) struct Train {
    pub(super) phase: f64,
    /// The nearest and farthest depth it covers.
    near: f64,
    far: f64,
}

impl Train {
    pub(super) fn of(scene: &Scene) -> Self {
        let e = scene.event("train");
        let away = scene.own[IS_AWAY] != 0.0;
        let phase = match (away, e < 0.0) {
            (true, true) => AWAY,
            (false, true) => AT_PLATFORM,
            // The doors close.
            (true, false) if e < 1.2 => 10.6 + e / 1.2 * 0.8,
            (true, false) => (11.4 + (e - 1.2) * 0.5).min(AWAY),
            (false, false) if e < 7.0 => e * 0.5,
            (false, false) => (3.5 + (e - 7.0) * 0.6).min(AT_PLATFORM),
        };
        let near = if phase < STANDING {
            1.0 - (1.0 - HALT_NEAR) * (1.0 - (1.0 - phase / STANDING).powi(2))
        } else {
            0.02
        };
        let far = if phase < LEAVING {
            1.0
        } else {
            1.0 - ((phase - LEAVING) / 3.6).powi(2) * 1.1
        };
        Self { phase, near, far }
    }

    pub(super) fn here(&self) -> bool {
        self.phase < GONE
    }

    /// How far its doors stand open, 0..1.
    pub(super) fn open(&self) -> f64 {
        let (opening, closing) = ((self.phase - 4.2) / 0.5, (11.4 - self.phase) / 0.8);
        opening.min(closing).clamp(0.0, 1.0)
    }

    // How far its picture has moved along.
    pub(super) fn run(&self) -> f64 {
        if self.phase < STANDING {
            return self.near - HALT_NEAR;
        }
        if self.phase > LEAVING {
            return self.far - 1.0;
        }
        0.0
    }

    /// Its side, seen along the platform.
    pub(super) fn side(&self, c: &mut Canvas, picture: &Sheet) {
        let run = self.run();
        for cell in c.cells([125.0, 0.0, 240.0, 120.0]) {
            let z = 22.0 / (cell.x - 104.0);
            let y = 54.0 + (cell.y - 50.0) * z;
            let outside = z > 1.0 || z < self.near || z > self.far;
            if outside || !(34.0..=71.0).contains(&y) {
                continue;
            }
            let u = ((1.0 - z + run) * 1.06 + 2.0) % 1.0;
            let dot = picture.at(u, (y - 34.0) / 37.0);
            let owner = if picture.owner(dot) == WINDOW {
                WINDOW
            } else {
                PANEL
            };
            c.paste(cell.k, picture, dot, -0.03, owner);
        }
    }

    /// Its face while it is coming in.
    pub(super) fn front(&self, c: &mut Canvas) {
        if self.phase >= STANDING || self.near <= 0.13 {
            return;
        }
        // Out of the distance: more and more of its dots show.
        let shown = self.phase / 0.5;
        c.through(
            |_, k| fade_order(k, STAGE_W as usize) < shown,
            |c| self.face(c),
        );
    }

    fn face(&self, c: &mut Canvas) {
        let (ax, ay) = CAM.project([156.0, 34.0, self.near]);
        let (bx, by) = CAM.project([178.0, 71.0, self.near]);
        let (w, h) = (bx - ax, by - ay);
        rect(c, [ax, ay, w, h], Mat::Body, 0.74);
        rect(c, [ax, ay, w, h * 0.06], Mat::Metal, 0.5);
        let windscreen = [ax + w * 0.08, ay + h * 0.16, w * 0.84, h * 0.36];
        rect(c, windscreen, Mat::Dark, 0.3);
        let destination = [ax + w * 0.3, ay + h * 0.08, w * 0.4, h * 0.07];
        rect(c, destination, Mat::Orange, 0.7);
        rect(c, [ax, ay + h * 0.62, w, h * 0.1], Mat::Teal, 0.5);
        for side in [0.18, 0.82] {
            let lamp = [ax + w * side, ay + h * 0.8, w * 0.09, w * 0.09];
            oval(c, lamp, Mat::White, 1.0);
        }
        rect(c, [ax, ay + h * 0.92, w, h * 0.08], Mat::Dark, 0.3);
    }

    /// Everybody sitting behind a window that shows, car by car. With a guest aboard
    /// somebody special takes a seat in the middle distance.
    pub(super) fn riders(&self, guest: Guest) -> impl Iterator<Item = Rider> + use<> {
        let (run, near, far) = (self.run(), self.near.max(0.13), self.far.min(0.9));
        let seats = [1.0, 0.0, -1.0].into_iter().flat_map(|car| {
            (0..8).flat_map(move |i| [Row::Window, Row::Aisle].map(|row| (car, i, row)))
        });
        seats.filter_map(move |(car, i, row)| {
            let shift = match row {
                Row::Window => 0.02,
                Row::Aisle => -0.02,
            };
            let along = (f64::from(i) * 95.0 + 33.0) / 760.0 + car;
            let z = 1.0 + run - along / 1.06 + shift;
            if z < near || z > far {
                return None;
            }
            let special = guest == Guest::Aboard && row == Row::Aisle && z < 0.42 && z > 0.2;
            if special {
                return Some(Rider::Guest(z));
            }
            // Some seats stay empty.
            let taken = (i * 2 + u32::from(row == Row::Window)) % 5 != 1;
            taken.then_some(Rider::Passenger { i, row, z })
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Guest {
    Aboard,
    Absent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Window,
    Aisle,
}

pub(super) enum Rider {
    Passenger { i: u32, row: Row, z: f64 },
    Guest(f64),
}

/// The name the crowd knows the one in seat `i` of a row by, and who that is.
pub(super) fn passenger(i: u32, row: Row) -> (String, &'static str) {
    const CREW: [&str; 8] = [
        "misaki",
        "hayashi",
        "kimura",
        "takeda",
        "sakura",
        "nishida",
        "aoi",
        "matsumoto",
    ];
    let window = row == Row::Window;
    let who = CREW[(i as usize + if window { 3 } else { 0 }) % 8];
    (format!("t{i}{window}"), who)
}

/// A guest of honour with a mandarin on the head.
pub(super) fn capybara(c: &mut Canvas, z: f64) {
    let (x, y) = CAM.project([159.0, 53.6, z]);
    let q = 0.13 / z;
    let body = [x, y + 24.0 * q, 26.0 * q, 20.0 * q];
    oval(c, body, Mat::Wood, 0.5);
    oval(c, [x, y, 16.0 * q, 15.0 * q], Mat::Wood, 0.6);
    let snout = [x - 9.0 * q, y, 18.0 * q, 13.0 * q];
    rect(c, snout, Mat::Wood, 0.46);
    for s in [-1.0, 1.0] {
        let eye = [x + s * 9.0 * q, y - 3.0 * q, 1.8 * q, 2.2 * q];
        oval(c, eye, Mat::Ink, 0.5);
        let ear = [x + s * 13.0 * q, y - 12.0 * q, 4.0 * q, 4.0 * q];
        oval(c, ear, Mat::Wood, 0.4);
        point(c, x + s * 3.0 * q, y + 5.0 * q, Mat::Ink, 0.5);
    }
    let fruit = [x, y - 18.0 * q, 6.0 * q, 5.4 * q];
    oval(c, fruit, Mat::Orange, 0.7);
    let leaf = [x, y - 23.0 * q, 2.4 * q, 1.4 * q];
    oval(c, leaf, Mat::Leaf, 0.5);
}

/// The train as a long picture, its doors `open` 0..1.
pub(super) fn picture(c: &mut Canvas, open: f64) -> Sheet {
    c.sheet(SIZE, |c| {
        let width = f64::from(SIZE[0]);
        let body = paint(Mat::Body, |_, y| 0.74 - y * 0.001);
        c.rect([0.0, 0.0, width, f64::from(SIZE[1])], body);
        for (y, h, mat, light) in [
            (0.0, 5.0, Mat::Metal, 0.5),
            (24.0, 1.4, Mat::Metal, 0.6),
            (78.0, 9.0, Mat::Teal, 0.5),
            (87.0, 3.0, Mat::Yellow, 0.6),
            (98.0, 10.0, Mat::Dark, 0.4),
        ] {
            rect(c, [0.0, y, width, h], mat, light);
        }
        for i in 0..8 {
            car_part(c, f64::from(i) * 95.0 + 6.0, open);
        }
    })
}

// A window and the door beside it.
fn car_part(c: &mut Canvas, x: f64, open: f64) {
    rect(c, [x, 36.0, 54.0, 36.0], Mat::Dark, 0.4);
    c.rect(
        [x + 2.0, 38.0, 50.0, 32.0],
        paint(Mat::Lit, 0.84).on(WINDOW),
    );

    let d = x + 60.0;
    rect(c, [d - 1.0, 26.0, 30.0, 74.0], Mat::Metal, 0.5);
    if open > 0.0 {
        c.rect([d, 28.0, 28.0, 70.0], paint(Mat::Lit, 0.86).on(WINDOW));
        rect(c, [d, 90.0, 28.0, 8.0], Mat::Metal, 0.6);
    }
    if open < 1.0 {
        door_leaves(c, d, open);
    }
    let lamp = if open > 0.0 { Mat::Red } else { Mat::Metal };
    rect(c, [d + 11.0, 20.0, 6.0, 3.0], lamp, 0.8);
}

// The two halves slide apart into the wall on both sides of the opening at `d`.
fn door_leaves(c: &mut Canvas, d: f64, open: f64) {
    const LEAF_W: f64 = 13.4;
    let gone = LEAF_W * open;
    for (leaf, slide) in [(d, -gone), (d + 14.6, gone)] {
        let mut part = |x: f64, y: f64, w: f64, h: f64, mat, light| {
            let from = (leaf + x + slide).max(leaf);
            let to = (leaf + x + w + slide).min(leaf + LEAF_W);
            if to > from {
                rect(c, [from, y, to - from, h], mat, light);
            }
        };
        part(0.0, 28.0, LEAF_W, 70.0, Mat::Body, 0.66);
        part(3.0, 37.0, 7.4, 30.0, Mat::Glass, 0.74);
        part(0.0, 78.0, LEAF_W, 9.0, Mat::Teal, 0.5);
    }
}
