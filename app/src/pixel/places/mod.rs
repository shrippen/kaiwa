//! The places. Each is one file with a [`Place`]: a table of functions the stage calls.
//!
//! ```text
//!   new      still(canvas)            what never moves; returns sheets to keep
//!   step     events -> wind -> springs -> tick(scene) -> people(scene)
//!   draw     still + live(canvas, scene, crowd) + person in front + over + bubbles
//! ```
//!
//! Coordinates are dots of the 240 x 120 stage; the person in front covers about
//! `x 34..86`. Paint with [`Canvas`] or the short helpers here; [`Camera`] adds depth
//! ([`space`]), [`Folk`] the people around ([`crowd`]), [`props`] the things places
//! share. A place with depth:
//!
//! ```text
//! // Vanishing point, back wall; seen off the middle and from above.
//! const CAM: Camera = Camera::new([122.0, 6.0], [62.0, 188.0], [-14.0, 78.0])
//!     .center([126.0, 3.0])
//!     .eye(42.0);
//!
//! pub(in crate::pixel) const DOJO: Place = Place {
//!     host: "okada",                       // an id of the cast
//!     secrets: &[Secret::new("bell", [100.0, 10.0, 16.0, 16.0])],
//!     camera: CAM,                         // `.turned(0.3)`: two-point perspective
//!     events: &[Event::new("cart", 8.0)],
//!     people: |scene| vec![Folk {
//!         stance: Stance::Sitting(26.0),
//!         ..Folk::new("pupil", "yui", [120.0, 0.8])
//!     }],
//!     live: |c, scene, crowd| {
//!         let mut list = DrawList::default();
//!         list.add(CAM.depth(120.0, 0.8), |c| {
//!             CAM.floor_shadow(c, 120.0, 0.8, 9.0, 0.2);
//!             crowd.draw(c, "pupil");
//!         });
//!         let t = scene.event("cart");     // seconds since it started, -1 if not
//!         if t >= 0.0 {
//!             list.add(CAM.depth(70.0 + t * 12.0, 0.6), |c| { .. });
//!         }
//!         list.paint(c);
//!     },
//!     ..PLAIN
//! };
//! ```
//!
//! Then name it in `PlaceId::get`, its letters in `tools/pixel-glyphs.sh`.
//!
//! - **Sheets** ([`Canvas::sheet`]) are pictures of their own, transparent where nothing
//!   is painted: for walls at an angle ([`Surface::Sheet`]) or a train
//!   ([`Canvas::paste`]). `still` returns the ones to keep, `scene.sheets` has them.
//! - **Masks**: [`Canvas::through`] with `on_sky`, `inside` or an own test draws behind a
//!   window. [`Canvas::placed`] moves and scales a thing.
//! - **Walls**: [`Camera::wall`] draws in the back wall's coordinates wherever the
//!   camera shows it, [`Camera::hang`] a flat moving thing along a wall.
//! - **Grounded things**: in a place measured in tenths of a metre, [`Camera::met`] gives
//!   the `z` of a distance and [`Camera::foot`] stands a thing on the floor with its
//!   shadow, so nothing floats.
//! - **Events** are what is large: at most one runs, 26 to 52 s apart, none while the
//!   person speaks. Small movements may repeat with `scene.t`; pokes
//!   (`scene.since(id)`) react at once.
//! - **Own motion**: `tick` drives `scene.springs.own` and `scene.own`, once per step.
//! - **Bubbles**: [`Canvas::say`] queues one over everything.
//!
//! [`Camera`]: super::space::Camera
//! [`space`]: super::space
//! [`Camera::wall`]: super::space::Camera::wall
//! [`Camera::met`]: super::space::Camera::met
//! [`Camera::foot`]: super::space::Camera::foot
//! [`Camera::hang`]: super::space::Camera::hang
//! [`Surface::Sheet`]: super::space::Surface::Sheet
//! [`Folk`]: super::crowd::Folk
//! [`crowd`]: super::crowd
//! [`Canvas`]: super::canvas::Canvas
//! [`Canvas::sheet`]: super::canvas::Canvas::sheet
//! [`Canvas::paste`]: super::canvas::Canvas::paste
//! [`Canvas::through`]: super::canvas::Canvas::through
//! [`Canvas::placed`]: super::canvas::Canvas::placed
//! [`Canvas::say`]: super::canvas::Canvas::say

pub(super) mod bahnhof;
pub(super) mod buero;
pub(super) mod cafe;
pub(super) mod izakaya;
pub(super) mod klassenzimmer;
pub(super) mod kleidung;
pub(super) mod klinik;
pub(super) mod konbini;
pub(super) mod laden;
pub(super) mod matsuri;
pub(super) mod props;
pub(super) mod restaurant;
pub(super) mod strasse;
pub(super) mod unterkunft;
pub(super) mod zuhause;

use super::canvas::{Canvas, Shade, Sheet, flat, paint};
use super::crowd::{Crowd, Folk};
use super::director::Event;
use super::look::Mat;
use super::math::hash;
use super::scene::Scene;
use super::space::Camera;
use super::{STAGE_W, Secret};

/// A place as the stage uses it. Take what a place does not have from [`PLAIN`].
pub(super) struct Place {
    /// The person who works here.
    pub(super) host: &'static str,
    pub(super) secrets: &'static [Secret],
    /// Where the crowd is seen from.
    pub(super) camera: Camera,
    /// The large things that happen now and then, in turns.
    pub(super) events: &'static [Event],
    /// Wind now, what cloth and hair move with.
    pub(super) wind: fn(&Scene) -> f64,
    /// Everything that never moves; returns the sheets the other functions need.
    pub(super) still: fn(&mut Canvas) -> Vec<Sheet>,
    /// Who else is there now, and how.
    pub(super) people: fn(&Scene) -> Vec<Folk>,
    /// Motion of the place's own, after a step of `dt` seconds.
    pub(super) tick: fn(&mut Scene, f64),
    /// What moves behind the person in front.
    pub(super) live: fn(&mut Canvas, &Scene, &Crowd),
    /// What moves in front of the person.
    pub(super) over: Option<fn(&mut Canvas, &Scene)>,
}

/// A place without anything, head on.
pub(super) const PLAIN: Place = Place {
    host: "kasse",
    secrets: &[],
    camera: Camera::new([120.0, 48.0], [40.0, 200.0], [8.0, 90.0]),
    events: &[],
    wind: |_| 0.0,
    still: |_| Vec::new(),
    people: |_| Vec::new(),
    tick: |_, _| {},
    live: |_, _, _| {},
    over: None,
};

pub(super) const GOODS: [Mat; 10] = [
    Mat::Red,
    Mat::Green,
    Mat::Yellow,
    Mat::Cyan,
    Mat::Orange,
    Mat::Purple,
    Mat::White,
    Mat::Blue,
    Mat::Teal,
    Mat::Cream,
];

/// A rectangle in one material and light.
pub(super) fn rect<S: Shade>(c: &mut Canvas, area: [f64; 4], mat: Mat, light: S) {
    c.rect(area, paint(mat, light));
}

/// One outline, filled.
pub(super) fn area(c: &mut Canvas, points: &[f64], mat: Mat, light: f64) {
    c.fill(&[points], paint(mat, light), &flat);
}

/// A line through points.
pub(super) fn line(c: &mut Canvas, points: &[f64], width: f64, mat: Mat, light: f64) {
    c.stroke(points, width, paint(mat, light), &flat);
}

pub(super) fn oval(c: &mut Canvas, round: [f64; 4], mat: Mat, light: f64) {
    c.oval(round, paint(mat, light), &flat);
}

pub(super) fn point(c: &mut Canvas, x: f64, y: f64, mat: Mat, light: f64) {
    c.point(x, y, paint(mat, light));
}

/// Darkens a whole area of a still picture.
pub(super) fn darken(
    c: &mut Canvas,
    to: [f64; 4],
    by: f64,
    keep: impl Fn(&Canvas, usize, f64, f64) -> bool,
) {
    for cell in c.cells(to) {
        if !keep(c, cell.k, cell.x, cell.y) {
            c.brighten(cell.k, -by);
        }
    }
}

/// Sky down to `y1`, with stars at night.
pub(super) fn sky(c: &mut Canvas, y1: f64) {
    let width = f64::from(STAGE_W);
    rect(c, [0.0, 0.0, width, y1], Mat::Sky, |_, y| y / y1);
    if !(c.light().night && c.light().stars) {
        return;
    }
    for i in 0..34 {
        let i = f64::from(i);
        let y = hash(i + 40.0) * y1 * 0.5;
        point(c, hash(i) * width, y, Mat::White, 0.3 + hash(i + 9.0) * 0.4);
    }
}

pub(super) fn clouds(c: &mut Canvas, t: f64) {
    if c.light().night && c.light().stars {
        return;
    }
    // Puffs as offset and radius.
    const PUFFS: [[f64; 3]; 5] = [
        [0.0, 0.0, 6.0],
        [8.0, -3.0, 7.0],
        [16.0, 0.0, 6.0],
        [22.0, 2.0, 4.0],
        [-6.0, 2.0, 4.0],
    ];
    // A time of day without a cloud colour takes white.
    let mat = if c.light().repaints(Mat::Cloud) {
        Mat::Cloud
    } else {
        Mat::White
    };
    let width = f64::from(STAGE_W);
    for [x, y, s] in [[20.0, 12.0, 1.0], [92.0, 7.0, 0.7], [170.0, 10.0, 1.1]] {
        let x = (x + t * 0.7 * s) % (width + 50.0) - 25.0;
        for [a, b, r] in PUFFS {
            let puff = [x + a * s, y + b * s, r * s, r * s * 0.62];
            oval(c, puff, mat, 0.7 - if b > 0.0 { 0.15 } else { 0.0 });
        }
        let base = [x - 9.0 * s, y + 2.6 * s, 34.0 * s, 1.6 * s];
        rect(c, base, mat, 0.5);
    }
}

/// A row of houses with lit and dark windows, different for each `seed`.
pub(super) fn houses(c: &mut Canvas, [x0, x1]: [f64; 2], base: f64, seed: f64) {
    let mut x = x0;
    let mut i = 0;
    while x < x1 {
        let n = f64::from(i);
        let w = 17.0 + hash(n + seed) * 12.0;
        let h = 18.0 + hash(n * 3.0 + seed) * 20.0;
        let l = 0.34 + hash(n + seed * 2.0) * 0.3;
        house(c, [x, base - h, w, h], l, i, seed);
        roof_things(c, [x, base - h, w, h], i);
        x += w + 2.0;
        i += 1;
    }
}

fn house(c: &mut Canvas, [x, y, w, h]: [f64; 4], l: f64, i: u32, seed: f64) {
    let n = Mat::House;
    rect(c, [x, y, w, h], n, l);
    rect(c, [x - 1.0, y - 2.0, w + 2.0, 2.2], n, l - 0.16);
    if i % 3 == 1 {
        let gable = [x - 2.0, y - 1.0, x + w / 2.0, y - 8.0, x + w + 2.0, y - 1.0];
        area(c, &gable, n, l - 0.1);
    }

    let mut r = 0.0;
    while r < h / 9.0 - 1.0 {
        let mut column = 0.0;
        while column < w / 8.0 - 0.6 {
            let on = hash(f64::from(i) * 9.0 + r * 5.0 + column + seed) > 0.5;
            let wx = x + 2.5 + column * 7.4;
            let window = [wx, y + 4.0 + r * 9.0, 4.0, 4.4];
            if on {
                rect(c, window, Mat::Win, 0.5);
                let bar = [x + 4.3 + column * 7.4, y + 4.0 + r * 9.0, 0.6, 4.4];
                rect(c, bar, n, l);
            } else {
                rect(c, window, n, l - 0.2);
            }
            column += 1.0;
        }
        r += 1.0;
    }
}

// Antennas and tanks on every few roofs.
fn roof_things(c: &mut Canvas, [x, y, w, _]: [f64; 4], i: u32) {
    if i % 3 == 0 {
        for pole in [
            [x + w - 4.0, y - 2.0, x + w - 4.0, y - 9.0],
            [x + w - 7.0, y - 7.0, x + w - 1.0, y - 7.0],
            [x + w - 6.0, y - 5.0, x + w - 2.0, y - 5.0],
        ] {
            line(c, &pole, 0.6, Mat::Metal, 0.3);
        }
    }
    if i % 4 == 2 {
        rect(c, [x + 3.0, y - 6.0, 6.0, 4.0], Mat::Metal, 0.35);
        line(c, &[x + 4.0, y - 2.0, x + 4.0, y], 0.6, Mat::Metal, 0.3);
    }
}

/// Leaves, petals or embers on the wind.
pub(super) fn leaves(c: &mut Canvas, scene: &Scene, mat: Mat, n: usize) {
    for (i, p) in scene.drift.iter().flatten().take(n).enumerate() {
        let f = (scene.t * 5.0 + i as f64 * 2.0).sin();
        point(c, p[0], p[1], mat, 0.5 + f * 0.25);
        let (dx, dy) = if f > 0.0 { (1.0, 0.0) } else { (0.0, 1.0) };
        point(c, p[0] + dx, p[1] + dy, mat, 0.4);
    }
}
