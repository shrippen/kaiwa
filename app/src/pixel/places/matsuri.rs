//! A festival night: from the foot of the stairs up to the lit shrine, stalls to both
//! sides, a drum, and a basin of goldfish at our feet.

mod stalls;
mod things;

use super::props::{gust, lantern, seat_scale};
use super::*;
use crate::pixel::canvas::{inside, on_sky};
use crate::pixel::crowd::{Arm, Facing, Joy, Skirt, Stance};
use crate::pixel::math::hypot;
use crate::pixel::space::{DrawList, quad};

use stalls::STALLS;

// Units of a tenth of a metre, the ground at 0, as on the street.
const CAM: Camera = Camera::new([0.0, -15.0], [-200.0, 200.0], [-200.0, 0.0])
    .focal(190.0)
    .center([158.0, 92.0]);
const PI: f64 = std::f64::consts::PI;
const TAU: f64 = std::f64::consts::TAU;
// The couple climbs and comes down again for this long.
const WALK_S: f64 = 22.0;
// The stairs start this far away, each step this deep and high, in metres.
const STAIRS_AT: f64 = 16.0;
const STEP_DEEP: f64 = 0.82;
const STEP_HIGH: f64 = 0.44;
const STEPS: u32 = 17;
// Eye height of the drummer and of the visitors, on the back wall.
const DRUMMER_EYES: f64 = 16.5;
const VISITOR_EYES: f64 = 15.0;
// The place in the middle of the stairs, where the picture's axis lies.
const AXIS: f64 = 158.0;

pub(in crate::pixel) const MATSURI: Place = Place {
    host: "aoi",
    secrets: &[
        Secret::new("boom", [90.0, 0.0, 50.0, 26.0]),
        Secret::new("fish", [128.0, 100.0, 48.0, 18.0]),
        Secret::new("mask", [204.0, 70.0, 36.0, 20.0]),
        Secret::new("taiko", [190.0, 74.0, 18.0, 24.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("fire", 7.0), Event::new("walk", WALK_S)],
    wind: |scene| gust(scene.t, 8.0, 4.6, 2.8),
    still,
    people,
    live,
    ..PLAIN
};

// Where something `x` across, `h` high and `d` away shows, all in metres.
fn spot(x: f64, h: f64, d: f64) -> (f64, f64) {
    CAM.project([x * 10.0, -h * 10.0, CAM.met(d)])
}

// How high the stairs are `d` metres away.
fn stairs_height(d: f64) -> f64 {
    ((d - STAIRS_AT) / STEP_DEEP).clamp(0.0, f64::from(STEPS)) * STEP_HIGH
}

fn still(c: &mut Canvas) -> Vec<Sheet> {
    sky(c, 100.0);
    moon(c);
    wooded_hill(c);
    shrine_hall(c);
    ground(c);
    stairs(c);
    gate(c);
    lights(c);
    Vec::new()
}

fn moon(c: &mut Canvas) {
    oval(c, [206.0, 17.0, 8.0, 8.0], Mat::Moon, 0.85);
    oval(c, [203.0, 15.0, 1.8, 1.4], Mat::Moon, 0.6);
    oval(c, [209.0, 20.0, 2.2, 1.6], Mat::Moon, 0.6);
}

// Far trees blue, near ones dark.
fn wooded_hill(c: &mut Canvas) {
    for r in 0..3 {
        let r = f64::from(r);
        for i in 0..34 {
            let i = f64::from(i);
            let x = -6.0 + i * 7.6 + r * 3.0;
            let off = (x - AXIS).abs();
            let y = 40.0 + r * 13.0 + off * (0.16 - r * 0.03) - hash(i + r * 40.0) * 9.0;
            let crown = [x - 9.0, y + 22.0, x, y - 9.0, x + 9.0, y + 22.0];
            let light = 0.2 - r * 0.035 + hash(i * 3.0 + r) * 0.05;
            area(c, &crown, Mat::Leaf, light);
            rect(
                c,
                [x - 9.0, y + 20.0, 18.0, 60.0],
                Mat::Leaf,
                0.15 - r * 0.03,
            );
        }
    }
}

// The shrine hall above the stairs, lit from within.
fn shrine_hall(c: &mut Canvas) {
    let k = 190.0 / 37.0;
    let (x, y) = spot(0.0, 7.4, 37.0);
    let front = [x - 4.4 * k, y - 3.6 * k, 8.8 * k, 3.6 * k];
    rect(c, front, Mat::Lit, 0.7);
    for i in 0..7 {
        let at = x - 4.4 * k + f64::from(i) * 1.42 * k;
        rect(c, [at, y - 3.6 * k, 1.6, 3.6 * k], Mat::Wood, 0.4);
    }
    #[rustfmt::skip]
    let roof = [
        x - 7.0 * k, y - 3.2 * k, x - 4.6 * k, y - 4.6 * k, x - 2.4 * k, y - 6.6 * k,
        x + 2.4 * k, y - 6.6 * k, x + 4.6 * k, y - 4.6 * k, x + 7.0 * k, y - 3.2 * k,
    ];
    area(c, &roof, Mat::Teal, 0.3);
    rect(
        c,
        [x - 7.0 * k, y - 3.4 * k, 14.0 * k, 1.4],
        Mat::Yellow,
        0.5,
    );
}

// Earth with a paved way to the stairs.
fn ground(c: &mut Canvas) {
    for cell in c.cells([0.0, 92.0, 240.0, 120.0]) {
        let z = 15.0 / (cell.y - 92.0 + 0.01);
        let (x, d) = ((cell.x - AXIS) * z, z * 19.0);
        let (mat, light) = if x.abs() < 26.0 {
            let odd = (((x + 60.0) / 7.0).floor() + (d * 1.6).floor()) % 2.0;
            (Mat::Road, 0.6 - odd * 0.06)
        } else {
            let grit = hash((x / 2.0).floor() * 7.0 + (d * 4.0).floor() * 31.0) > 0.88;
            (Mat::Wood, 0.34 + if grit { 0.05 } else { 0.0 })
        };
        c.stamp(cell.k, paint(mat, light).on(0), cell.x, cell.y);
    }
}

// Far steps first, each with its tread, riser and the cheeks to both sides.
fn stairs(c: &mut Canvas) {
    for i in (0..STEPS).rev() {
        let i = f64::from(i);
        let (near, low) = (STAIRS_AT + i * STEP_DEEP, i * STEP_HIGH);
        let (high, far) = (low + STEP_HIGH, near + STEP_DEEP);
        let a = spot(-2.6, low, near);
        let b = spot(2.6, low, near);
        let left = spot(-2.6, high, near);
        let right = spot(2.6, high, near);
        let back_left = spot(-2.6, high, far);
        let back_right = spot(2.6, high, far);

        if back_left.1 < left.1 {
            quad(c, [back_left, back_right, right, left], Mat::Metal, 0.74);
        }
        quad(c, [left, right, b, a], Mat::Metal, 0.4);
        let edge = [left.0, left.1 + 0.5, right.0, right.1 + 0.5];
        line(c, &edge, 1.0, Mat::Metal, 0.72);
        for s in [-1.0, 1.0] {
            let p = spot(s * 2.6, low, near);
            let q = spot(s * 3.1, low + 0.7, near);
            let cheek = [p.0.min(q.0), q.1, (q.0 - p.0).abs(), p.1 - q.1 + 1.0];
            rect(c, cheek, Mat::Metal, 0.3);
        }
    }
}

// The red gate at the top with its board.
fn gate(c: &mut Canvas) {
    let d = 30.4;
    let a = spot(-2.5, 7.4, d);
    let b = spot(2.5, 7.4, d);
    let high = 5.4 * (190.0 / d);
    for p in [a, b] {
        rect(c, [p.0 - 1.6, p.1 - high, 3.4, high], Mat::Red, 0.56);
    }
    let tie = [a.0 - 3.0, a.1 - high * 0.74, b.0 - a.0 + 6.0, 2.4];
    rect(c, tie, Mat::Red, 0.5);
    #[rustfmt::skip]
    let beam = [
        a.0 - 9.0, a.1 - high - 4.0, b.0 + 9.0, a.1 - high - 4.0,
        b.0 + 6.0, a.1 - high + 1.0, a.0 - 6.0, a.1 - high + 1.0,
    ];
    area(c, &beam, Mat::Red, 0.64);
    let cap = [a.0 - 9.0, a.1 - high - 5.6, b.0 - a.0 + 18.0, 2.0];
    rect(c, cap, Mat::Dark, 0.4);
    rect(c, [156.0, a.1 - high + 1.0, 4.6, 8.0], Mat::Dark, 0.3);
    rect(c, [157.0, a.1 - high + 2.0, 2.6, 6.0], Mat::Yellow, 0.7);
}

// The shine of the shrine down the stairs and of the lanterns on the ground.
fn lights(c: &mut Canvas) {
    if !c.light().night {
        return;
    }
    c.glow([90.0, 20.0, 226.0, 120.0], |x, y| {
        (0.5 - (x - AXIS).abs() / (30.0 + (y - 40.0) * 0.9) * 0.5).clamp(0.0, 0.34)
    });
    c.glow([0.0, 92.0, 240.0, 120.0], |x, y| {
        let lamp = (x - 108.0)
            .abs()
            .min((x - 224.0).abs())
            .min((x - 30.0).abs());
        (0.7 - lamp / 40.0 - (y - 100.0) / 60.0).clamp(0.0, 0.6)
    });
}

#[derive(Clone, Copy, PartialEq)]
enum Fan {
    None,
    Held,
}

// Where a visitor in a summer kimono is, and what they wear with it.
struct Visit {
    // Metres across and away.
    at: [f64; 2],
    obi: Mat,
    fan: Fan,
}

impl Visit {
    // The visit and the person making it.
    fn of(id: &'static str, who: &'static str, at: [f64; 2], obi: Mat, tall: f64) -> (Self, Folk) {
        let [x, d] = at;
        let (foot_x, foot_y) = spot(x, stairs_height(d), d);
        let k = seat_scale(VISITOR_EYES, CAM.met(d)) * tall;
        let folk = Folk {
            skirt: Skirt::Shirt,
            tall,
            screen: Some([foot_x, foot_y, k]),
            ..Folk::new(id, who, [0.0, 1.0])
        };
        let visit = Visit {
            at,
            obi,
            fan: Fan::None,
        };
        (visit, folk)
    }
}

// A couple climbs, one with a fan stands higher up, a mother and child below.
fn visitors(scene: &Scene) -> Vec<(Visit, Folk)> {
    let t = scene.t;
    let since = scene.event("walk");
    let up = if since < 0.0 {
        0.0
    } else {
        (since / WALK_S * PI).sin() * 8.0
    };
    let climb = |beat: f64| {
        if since < 0.0 {
            0.0
        } else {
            (t * 4.0 + beat).sin() * 0.5
        }
    };
    let couple = [
        ("u1", "misaki", -0.9, Mat::Orange, 0.0),
        ("u2", "hayashi", 0.4, Mat::Yellow, 2.0),
    ];
    let mut all: Vec<(Visit, Folk)> = couple
        .into_iter()
        .map(|(id, who, x, obi, beat)| {
            let (visit, folk) = Visit::of(id, who, [x, 18.6 + up], obi, 1.0);
            let folk = Folk {
                facing: Facing::Away,
                stride: climb(beat),
                ..folk
            };
            (visit, folk)
        })
        .collect();

    let (mut visit, folk) = Visit::of("u3", "yamada-yui", [1.5, 22.6], Mat::Red, 1.0);
    visit.fan = Fan::Held;
    all.push((
        visit,
        Folk {
            look: [-0.3, 0.4],
            ..folk
        },
    ));

    let (visit, folk) = Visit::of("u5", "yamada-yui", [-6.9, 13.8], Mat::Red, 1.0);
    let folk = Folk {
        look: [0.5, 0.2],
        yaw: Some(0.3),
        ..folk
    };
    all.push((visit, folk));
    let (visit, folk) = Visit::of("u6", "yui", [-6.1, 13.4], Mat::Cyan, 0.7);
    let folk = Folk {
        look: [-0.4, -0.4],
        joy: Joy::Delighted,
        ..folk
    };
    all.push((visit, folk));
    all
}

// The drummer, and the two at the goldfish.
fn drummer_and_fishing(scene: &Scene) -> [Folk; 3] {
    let t = scene.t;
    let beat = (t * 2.2).sin().max(0.0);
    let (x, y) = spot(2.35, 0.8, 15.3);
    let drum = Folk {
        screen: Some([x, y, seat_scale(DRUMMER_EYES, CAM.met(15.3))]),
        sleeve: Some(Mat::Navy),
        trousers: Some(Mat::White),
        yaw: Some(0.4),
        look: [0.6, 0.2],
        arms: [
            Arm {
                pose: Some([-80.0, 420.0, -20.0, 400.0]),
                ..Arm::default()
            },
            Arm::front([104.0, 380.0, 120.0, 380.0 - beat * 120.0]),
        ],
        joy: if t % 15.0 > 11.0 {
            Joy::Delighted
        } else {
            Joy::Calm
        },
        ..Folk::new("drum", "daiki", [0.0, 1.0])
    };
    let keeper = Folk {
        screen: Some([138.0, 119.0, 0.19]),
        stance: Stance::Sitting(40.0),
        sleeve: Some(Mat::Blue),
        look: [0.5, 0.5],
        ..Folk::new("fishman", "matsumoto", [0.0, 1.0])
    };
    let child = Folk {
        screen: Some([187.0, 128.0, 0.19]),
        stance: Stance::Sitting(40.0),
        facing: Facing::Away,
        sleeve: Some(Mat::Red),
        roll: Some(-0.08),
        ..Folk::new("scoop", "sakura", [0.0, 1.0])
    };
    [drum, keeper, child]
}

fn people(scene: &Scene) -> Vec<Folk> {
    let mut people: Vec<Folk> = STALLS.iter().map(stalls::Stall::keeper).collect();
    people.extend(visitors(scene).into_iter().map(|(_, folk)| folk));
    people.extend(drummer_and_fishing(scene));
    people
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    c.through(on_sky, |c| {
        clouds(c, scene.t);
        c.placed([0.0, 0.0], [-14.0, 3.0], 1.0, |c| {
            things::fireworks(c, scene)
        });
    });
    let mut list = DrawList::default();
    lantern_posts(&mut list, scene);
    for stall in &STALLS {
        list.add(CAM.met(stall.d), move |c| stall.draw(c, scene, crowd));
    }
    mask_stand(&mut list, scene);
    drum_corner(&mut list, scene, crowd);
    visitors_list(&mut list, scene, crowd);
    goldfish(&mut list, scene, crowd);
    list.paint(c);
    lantern_strings(c, scene);
}

// Lanterns on posts beside the stairs, the near ones large.
fn lantern_posts<'a>(list: &mut DrawList<'a>, scene: &'a Scene) {
    for i in 0..7 {
        for s in [-1.0, 1.0] {
            let n = f64::from(i);
            let d = 16.4 + n * 2.0;
            let paper = if (i + i32::from(s > 0.0)) % 2 != 0 {
                Mat::White
            } else {
                Mat::Red
            };
            list.add(CAM.met(d), move |c| {
                let (x, y) = spot(s * 3.3, stairs_height(d), d);
                let k = 190.0 / d;
                rect(c, [x - 0.5, y - 2.1 * k, 1.1, 2.1 * k], Mat::Wood, 0.4);
                let swing = (scene.t * 1.4 + n).sin() * 0.03;
                let at = [x, y - 2.6 * k - 3.0];
                let [u, v] = lantern(c, at, swing, 0.21 * k, paper, "");
                if c.light().night {
                    c.glow([u - 9.0, v - 9.0, u + 9.0, v + 9.0], |a, b| {
                        (0.4 - hypot(a - u, b - v) / 18.0).clamp(0.0, 0.4)
                    });
                }
            });
        }
    }
}

// The masks on their stand, before the stall that sells them.
fn mask_stand<'a>(list: &mut DrawList<'a>, scene: &'a Scene) {
    list.add(CAM.met(11.9), move |c| {
        let (x, y) = spot(4.15, 0.0, 12.0);
        let k = 19.0 / 12.0;
        c.placed([216.0, 62.0], [x + 0.5, y - 19.6 * k], 0.74, |c| {
            things::masks(c, scene);
        });
    });
}

// The big drum beside the stairs and who beats it.
fn drum_corner<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd) {
    let at = CAM.met(15.2);
    list.add(at, move |c| {
        CAM.foot(c, [29.0, at], 9.0, |c| drum(c, scene));
    });
    list.add(CAM.met(15.3), move |c| {
        crowd.draw(c, "drum");
    });
}

// Around its foot; poked, it booms in rings.
fn drum(c: &mut Canvas, scene: &Scene) {
    rect(c, [-9.0, -10.0, 18.0, 10.0], Mat::Wood, 0.4);
    for i in 0..6 {
        let mat = if i % 2 != 0 { Mat::White } else { Mat::Red };
        let stripe = [-9.0 + f64::from(i) * 3.0, -8.6, 3.0, 8.6];
        rect(c, stripe, mat, 0.56);
    }
    rect(c, [-10.0, -10.4, 20.0, 1.6], Mat::Wood, 0.66);

    // The drum itself sits on top of the box.
    c.placed([0.0, 0.0], [0.0, -10.0], 1.0, |c| {
        let since = scene.since("taiko");
        oval(c, [4.0, -9.6, 6.4, 6.4], Mat::Wood, 0.5);
        oval(c, [4.0, -9.6, 5.2, 5.2], Mat::Cream, 0.92);
        oval(c, [4.0, -9.6, 1.6, 1.6], Mat::Red, 0.5);
        if since >= 5.0 {
            return;
        }
        for i in 0..2 {
            let p = (since * 1.6 + f64::from(i) / 2.0) % 1.0;
            for q in 0..12 {
                let a = f64::from(q) / 12.0 * TAU;
                let x = 4.0 + a.cos() * (7.0 + p * 9.0);
                let y = -9.6 + a.sin() * (7.0 + p * 9.0);
                point(c, x, y, Mat::Yellow, 0.9 - p * 0.3);
            }
        }
        c.say("ドン", 0.0, -34.0);
    });
}

// The sash around a kimono, `k` the figure's scale and `(x, y)` its feet.
fn sash(c: &mut Canvas, k: f64, (x, y): (f64, f64), mat: Mat) {
    let k = k * 0.3;
    let band = [x - 74.0 * k, y - 330.0 * k, 148.0 * k, 40.0 * k];
    rect(c, band, mat, 0.6);
}

// A round paper fan at the side.
fn fan(c: &mut Canvas, k: f64, (x, y): (f64, f64)) {
    let q = k * 0.3;
    let (x, mid) = (x - 96.0 * q, y - 420.0 * q);
    oval(c, [x, mid, 40.0 * q, 40.0 * q], Mat::Cream, 0.8);
    oval(c, [x, mid, 20.0 * q, 20.0 * q], Mat::Red, 0.55);
    let handle = [x, y - 384.0 * q, x, y - 330.0 * q];
    line(c, &handle, 0.8, Mat::Wood, 0.6);
}

fn visitors_list<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd) {
    for (visit, folk) in visitors(scene) {
        let [x, d] = visit.at;
        let (z, high) = (CAM.met(d), stairs_height(d));
        list.add(z - 0.001, move |c| {
            if high == 0.0 {
                CAM.floor_shadow(c, x * 10.0, z, 3.0, 0.26);
            }
            let foot = spot(x, high, d);
            let Some(placed) = crowd.draw(c, &folk.id) else {
                return;
            };
            sash(c, placed.k, foot, visit.obi);
            if visit.fan == Fan::Held {
                fan(c, placed.k, foot);
            }
        });
    }

    // The child's cotton candy.
    list.add(CAM.met(13.3), |c| {
        let (x, y) = spot(-5.7, 0.0, 13.3);
        line(c, &[x, y - 11.0, x, y - 16.0], 0.8, Mat::Wood, 0.7);
        oval(c, [x, y - 19.0, 3.6, 3.4], Mat::Purple, 0.82);
    });
}

// The basin at our feet: its keeper watches, a child scoops.
fn goldfish<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd) {
    list.add(CAM.met(10.9), move |c| {
        crowd.draw(c, "fishman");
    });
    list.add(CAM.met(10.4), move |c| {
        let (x, y) = (152.0, 112.0);
        let rim = [
            (x - 24.0, y - 7.0),
            (x + 22.0, y - 7.0),
            (x + 26.0, y + 3.0),
            (x - 28.0, y + 3.0),
        ];
        quad(c, rim, Mat::White, 0.9);
        c.through(inside([100.0, y - 8.0, 220.0, y + 6.0]), |c| {
            c.placed([114.6, 90.6], [x - 1.0, y - 2.0], 1.24, |c| {
                things::basin(c, scene);
            });
        });
        rect(c, [x - 28.0, y + 3.0, 54.0, 5.0], Mat::Blue, 0.5);
        rect(c, [x - 28.0, y + 3.0, 54.0, 1.0], Mat::White, 0.9);
    });
    list.add(CAM.met(10.1), move |c| {
        if let Some(placed) = crowd.draw(c, "scoop") {
            sash(c, placed.k, (187.0, 121.0), Mat::Yellow);
        }
        let dip = (scene.t * 0.9).sin() * 2.0;
        let arm = [180.0, 108.0, 172.0 + dip, 106.0];
        line(c, &arm, 2.4, Mat::Skin, 0.6);
        oval(c, [169.0 + dip, 106.0, 2.6, 1.6], Mat::White, 0.9);
    });
}

// Two strings of lanterns run from above us to the gate.
fn lantern_strings(c: &mut Canvas, scene: &Scene) {
    const LINKS: u32 = 12;
    let springs = &scene.springs;
    for s in [-1.0, 1.0] {
        let along = |i: u32| {
            let p = f64::from(i) / f64::from(LINKS);
            let x = if s < 0.0 {
                86.0 + p * 58.0
            } else {
                246.0 - p * 74.0
            };
            let y = 2.0 + p * 16.0 + (p * PI).sin() * (8.0 + springs.wire.x * 0.6);
            [x, y]
        };
        let string: Vec<f64> = (0..=LINKS).flat_map(along).collect();
        line(c, &string, 0.5, Mat::Ink, 0.5);

        for i in (1..LINKS).step_by(2) {
            let [x, y] = along(i);
            let paper = if (i >> 1) % 2 != 0 {
                Mat::White
            } else {
                Mat::Red
            };
            let n = f64::from(i);
            let swing = springs.lamp[1].x * 0.1 + (scene.t * 1.2 - n).sin() * 0.04;
            lantern(c, [x, y - 3.0], swing, 3.4 - n * 0.18, paper, "");
        }
    }
}
