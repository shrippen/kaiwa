//! Home in the morning: from the floor, through the open sliding doors, into the garden.
//! The father and the child at the round table, the cat on the veranda.

mod things;

use super::props::{ball, bowl, cat_of, gust, steam, wave};
use super::*;
use crate::pixel::canvas::flat;
use crate::pixel::crowd::{Arm, Joy, Stance, Talk};
use crate::pixel::math::hypot;
use crate::pixel::space::{Cuboid, DrawList, Room, Surface, quad};

const CAM: Camera = Camera::new([146.0, 56.0], [40.0, 222.0], [9.0, 87.0]).eye(49.0);
// The mats under the family.
const MATS: f64 = 87.0;

pub(in crate::pixel) const ZUHAUSE: Place = Place {
    host: "suzuki-mother",
    secrets: &[
        Secret::new("cat", [144.0, 62.0, 26.0, 20.0]),
        Secret::new("tv", [206.0, 36.0, 32.0, 26.0]),
        Secret::new("daruma", [216.0, 26.0, 14.0, 14.0]),
        Secret::new("bell", [127.0, 25.0, 12.0, 20.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    wind: |scene| gust(scene.t, 9.0, 5.0, 3.0),
    still,
    people,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    morning_sky(c);
    neighbourhood(c);
    garden(c);
    persimmon(c);
    stone_lantern(c);
    hydrangeas(c);
    veranda(c);
    room(c);
    door_light(c);
    Vec::new()
}

fn morning_sky(c: &mut Canvas) {
    sky(c, 60.0);
    oval(c, [120.0, 40.0, 7.0, 7.0], Mat::Moon, 1.0);
    c.glow([84.0, 8.0, 156.0, 72.0], |x, y| {
        (0.8 - hypot(x - 120.0, y - 40.0) / 32.0).clamp(0.0, 0.5)
    });
}

// Hills and the roofs across the hedge.
fn neighbourhood(c: &mut Canvas) {
    #[rustfmt::skip]
    let hills = [
        40.0, 56.0, 62.0, 47.0, 80.0, 51.0, 104.0, 42.0, 128.0, 50.0, 160.0, 44.0, 190.0, 51.0,
        222.0, 46.0, 222.0, 60.0, 40.0, 60.0,
    ];
    area(c, &hills, Mat::Purple, 0.56);
    for [x, w, h] in [[62.0, 30.0, 8.0], [150.0, 26.0, 7.0], [184.0, 34.0, 10.0]] {
        rect(c, [x, 54.0 - h, w, h + 2.0], Mat::Cream, 0.56);
        #[rustfmt::skip]
        let roof = [
            x - 3.0, 54.0 - h, x + 4.0, 48.0 - h, x + w - 4.0, 48.0 - h, x + w + 3.0, 54.0 - h,
        ];
        area(c, &roof, Mat::Blue, 0.46);
        rect(c, [x + 6.0, 56.0 - h, 5.0, 4.0], Mat::Glass, 0.7);
    }
}

// Hedge, lawn and stepping stones.
fn garden(c: &mut Canvas) {
    rect(c, [40.0, 53.0, 182.0, 20.0], Mat::Leaf, 0.4);
    for i in 0..60 {
        let i = f64::from(i);
        let bush = [40.0 + i * 3.1, 54.0 + hash(i) * 14.0, 3.0, 2.6];
        oval(c, bush, Mat::Leaf, 0.36 + hash(i + 7.0) * 0.24);
    }
    rect(c, [40.0, 70.0, 182.0, 12.0], Mat::Green, 0.58);
    for i in 0..90 {
        let i = f64::from(i);
        let x = 40.0 + hash(i) * 182.0;
        point(c, x, 71.0 + hash(i + 50.0) * 9.0, Mat::Leaf, 0.6);
    }
    for [x, y, r] in [[118.0, 79.0, 6.0], [134.0, 77.0, 5.0], [148.0, 75.0, 4.0]] {
        oval(c, [x, y, r, r * 0.3], Mat::Metal, 0.76);
    }
}

fn persimmon(c: &mut Canvas) {
    #[rustfmt::skip]
    let trunk = [94.0, 78.0, 96.0, 62.0, 90.0, 48.0, 98.0, 34.0, 112.0, 27.0];
    line(c, &trunk, 3.0, Mat::Wood, 0.36);
    let bough = [92.0, 50.0, 80.0, 40.0, 74.0, 32.0];
    line(c, &bough, 2.0, Mat::Wood, 0.36);
    line(c, &[97.0, 38.0, 90.0, 30.0], 1.6, Mat::Wood, 0.36);
    for i in 0..26 {
        let i = f64::from(i);
        let crown = [74.0 + hash(i) * 44.0, 22.0 + hash(i + 9.0) * 14.0, 5.0, 3.6];
        oval(c, crown, Mat::Leaf, 0.4 + hash(i + 3.0) * 0.24);
    }
    for i in 0..9 {
        let i = f64::from(i);
        let x = 78.0 + hash(i + 20.0) * 38.0;
        let fruit = [x, 28.0 + hash(i + 30.0) * 12.0, 2.0, 2.0];
        oval(c, fruit, Mat::Orange, 0.66);
    }
}

fn stone_lantern(c: &mut Canvas) {
    let (x, y) = (194.0, 78.0);
    rect(c, [x - 3.0, y - 12.0, 6.0, 12.0], Mat::Metal, 0.62);
    rect(c, [x - 6.0, y - 2.0, 12.0, 3.0], Mat::Metal, 0.54);
    rect(c, [x - 5.0, y - 21.0, 10.0, 8.0], Mat::Metal, 0.66);
    rect(c, [x - 2.4, y - 19.6, 4.8, 5.0], Mat::Lit, 0.9);
    #[rustfmt::skip]
    let cap = [x - 9.0, y - 21.0, x - 3.0, y - 26.0, x + 3.0, y - 26.0, x + 9.0, y - 21.0];
    area(c, &cap, Mat::Metal, 0.5);
    oval(c, [x, y - 27.0, 1.6, 1.8], Mat::Metal, 0.6);
}

fn hydrangeas(c: &mut Canvas) {
    for i in 0..9 {
        let mat = if i % 2 != 0 { Mat::Purple } else { Mat::Cyan };
        let i = f64::from(i);
        let head = [202.0 + hash(i) * 20.0, 70.0 + hash(i + 4.0) * 8.0, 4.0, 3.4];
        oval(c, head, mat, 0.64);
    }
}

// Boards in front of the opening.
fn veranda(c: &mut Canvas) {
    for cell in c.cells([40.0, 80.0, 222.0, 87.4]) {
        let z = 31.0 / (cell.y - 56.0);
        let x = (cell.x - 146.0) * z;
        let gap = if x.abs() % 9.0 < 0.7 { 0.14 } else { 0.0 };
        let near = if z < 1.26 { 0.0 } else { -0.14 };
        let boards = paint(Mat::Wood, 0.66 - gap + near).on(0);
        c.stamp(cell.k, boards, cell.x, cell.y);
    }
}

// The room around the opening.
fn room(c: &mut Canvas) {
    let back = c.sheet([182, 78], back_wall);
    let left = c.sheet([110, 78], |c| {
        side_wall(c);
        cupboard_doors(c);
    });
    let right = c.sheet([110, 78], side_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        left: Some(Surface::Sheet(&left)),
        right: Some(Surface::Sheet(&right)),
        floor: Some(CAM.tatami(182.0, 8.0)),
        ceiling: Some(Surface::dots(|u, v, _| {
            let beam = if (u * 14.0) % 1.0 < 0.07 { 0.16 } else { 0.0 };
            let joint = if (v * 5.0) % 1.0 < 0.05 { 0.12 } else { 0.0 };
            (Mat::Wood, 0.5 - beam - joint)
        })),
    };
    CAM.room(c, &room);
}

// The beam with its openwork and the paper doors pushed to both sides.
fn back_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 182.0, 16.0], Mat::Cream, 0.56);
    for i in 0..30 {
        let slat = [30.0 + f64::from(i) * 4.2, 3.0, 1.0, 10.0];
        rect(c, slat, Mat::Wood, 0.5);
    }
    rect(c, [28.0, 2.0, 128.0, 1.2], Mat::Wood, 0.44);
    rect(c, [0.0, 14.0, 182.0, 3.4], Mat::Wood, 0.42);
    rect(c, [0.0, 0.0, 182.0, 1.6], Mat::Wood, 0.4);
    for x in [0.0, 154.0] {
        paper_door(c, x);
    }
    rect(c, [28.0, 17.0, 2.0, 61.0], Mat::Wood, 0.4);
    rect(c, [152.0, 17.0, 2.0, 61.0], Mat::Wood, 0.4);
}

fn paper_door(c: &mut Canvas, x: f64) {
    rect(c, [x, 17.0, 28.0, 61.0], Mat::Wood, 0.48);
    for r in 0..4 {
        let r = f64::from(r);
        for column in 0..3 {
            let at = x + 1.4 + f64::from(column) * 8.8;
            let pane = [at, 18.4 + r * 12.0, 7.8, 11.0];
            rect(c, pane, Mat::White, 0.84 - r * 0.02);
        }
    }
    rect(c, [x + 1.4, 67.0, 25.2, 10.0], Mat::Wood, 0.58);
}

fn side_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 110.0, 78.0], Mat::Cream, 0.5);
    rect(c, [0.0, 14.0, 110.0, 3.0], Mat::Wood, 0.42);
    rect(c, [0.0, 0.0, 110.0, 1.6], Mat::Wood, 0.4);
}

// Sliding doors of the cupboard, painted with sun, mountain and birds.
fn cupboard_doors(c: &mut Canvas) {
    for i in 0..3 {
        let x = 2.0 + f64::from(i) * 36.0;
        rect(c, [x, 17.0, 34.0, 61.0], Mat::Wood, 0.36);
        rect(c, [x + 1.2, 18.0, 31.6, 59.0], Mat::Cream, 0.7);
        let pull = if i % 2 != 0 { 4.0 } else { 30.0 };
        oval(c, [x + pull, 50.0, 1.7, 1.7], Mat::Dark, 0.4);
    }
    oval(c, [22.0, 32.0, 7.0, 7.0], Mat::Red, 0.54);
    #[rustfmt::skip]
    let hill = [
        3.0, 76.0, 16.0, 58.0, 28.0, 66.0, 40.0, 54.0, 58.0, 70.0, 70.0, 60.0, 70.0, 77.0, 3.0,
        77.0,
    ];
    area(c, &hill, Mat::Teal, 0.54);
    for [a, b] in [[36.0, 28.0], [46.0, 24.0], [54.0, 30.0]] {
        let bird = [a - 4.0, b - 1.8, a, b, a + 4.0, b - 1.8];
        line(c, &bird, 1.0, Mat::Dark, 0.4);
    }
}

// The low sun throws the shape of the doors onto the mats.
fn door_light(c: &mut Canvas) {
    const BRIGHTER: f64 = 0.15;
    const WARMTH: u8 = 2;
    if c.light().night {
        return;
    }
    for [a, b] in [[72.0, 108.0], [112.0, 148.0], [152.0, 188.0]] {
        let at = |x, z| CAM.project([x, MATS, z]);
        let (far_left, far_right) = (at(a, 0.97), at(b, 0.97));
        let (near_right, near_left) = (at(b + 10.0, 0.52), at(a + 10.0, 0.52));
        for cell in c.cells([0.0, far_left.1, 240.0, 120.0]) {
            let p = (cell.y - far_left.1) / (near_left.1 - far_left.1);
            if p > 1.0 {
                continue;
            }
            let x0 = far_left.0 + (near_left.0 - far_left.0) * p;
            let x1 = far_right.0 + (near_right.0 - far_right.0) * p;
            if cell.x > x0 && cell.x < x1 {
                c.brighten(cell.k, BRIGHTER);
                c.warm(cell.k, WARMTH);
            }
        }
    }
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let wave = (t * 0.8).sin().max(0.0);
    vec![
        Folk {
            stance: Stance::Sitting(66.0),
            yaw: Some(0.35),
            look: [0.5, 0.5],
            arms: [
                Arm {
                    pose: Some([-100.0, 430.0, -30.0, 440.0]),
                    ..Arm::default()
                },
                Arm::front([104.0, 430.0, 92.0, 420.0]),
            ],
            sleeve: Some(Mat::Green),
            joy: if t % 27.0 > 23.0 {
                Joy::Delighted
            } else {
                Joy::Calm
            },
            ..Folk::new("dad", "suzuki-father", [114.0, 0.72])
        },
        Folk {
            stance: Stance::Sitting(66.0),
            yaw: Some(-0.4),
            look: [-0.7, 0.3],
            tall: 0.82,
            talk: Talk::Chatting,
            sleeve: Some(Mat::Yellow),
            arms: [
                Arm::front([-108.0, 400.0, -120.0, 360.0 + wave * 40.0]),
                Arm::default(),
            ],
            ..Folk::new("kid", "yui", [183.0, 0.7])
        },
    ]
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    washing(c, scene);
    c.placed([136.0, 11.0], [133.0, 26.0], 0.84, |c| {
        things::chime(c, scene)
    });
    let mut list = DrawList::default();
    list.add(1.1, move |c| sunning_cat(c, scene));
    list.add(0.95, move |c| chest(c, scene));
    for (id, x, z) in [("dad", 114.0, 0.72), ("kid", 183.0, 0.7)] {
        list.add(z, move |c| on_cushion(c, crowd, id, [x, z]));
    }
    list.add(0.62, move |c| round_table(c, scene));
    list.add(0.52, toys);
    list.paint(c);
    paper_lamp(c, scene);
    leaves(c, scene, Mat::Purple, 3);
}

// The washing on its line in the garden.
fn washing(c: &mut Canvas, scene: &Scene) {
    let (t, cloth) = (scene.t, scene.springs.cloth.x);
    line(c, &[136.0, 36.0, 190.0, 35.0], 0.9, Mat::Wood, 0.6);
    for x in [137.0, 189.0] {
        line(c, &[x, 35.0, x, 74.0], 1.0, Mat::Wood, 0.5);
    }
    let things = [
        (141.0, Mat::White, 13.0, 20.0),
        (156.0, Mat::Cyan, 9.0, 14.0),
        (167.0, Mat::Red, 8.0, 11.0),
        (177.0, Mat::Yellow, 9.0, 15.0),
    ];
    for (i, (x, mat, w, h)) in things.into_iter().enumerate() {
        let a = cloth * 1.6 + wave(i as f64, t, 0.4);
        #[rustfmt::skip]
        let hung = [
            x, 36.0, x + w, 36.0, x + w + a, 36.0 + h, x + w / 2.0 + a * 1.1, 36.0 + h + 1.0,
            x + a, 36.0 + h,
        ];
        let folds = move |u: f64, _| 0.74 - ((u - x) * 0.9 + t).sin() * 0.05;
        c.fill(&[hung], paint(mat, folds), &flat);
    }
}

// The cat in the sun on the veranda.
fn sunning_cat(c: &mut Canvas, scene: &Scene) {
    let (x, y) = CAM.project([160.0, MATS, 1.12]);
    oval(c, [x, y + 1.0, 8.0, 1.6], Mat::Wood, 0.4);
    cat_of(c, scene, [x, y - 1.0], Mat::White);
}

// Chest with the television and the daruma.
fn chest(c: &mut Canvas, scene: &Scene) {
    let body = Cuboid::new([194.0, 222.0], [63.0, MATS], [0.7, 0.97], Mat::Wood, 0.46);
    CAM.cuboid(c, &body.edged());
    for i in 0..2 {
        let i = f64::from(i);
        let a = CAM.project([195.4, 66.0 + i * 10.0, 0.7]);
        let b = CAM.project([220.0, 74.0 + i * 10.0, 0.7]);
        rect(c, [a.0, a.1, b.0 - a.0, b.1 - a.1], Mat::Wood, 0.58);
        let knob = [(a.0 + b.0) / 2.0 - 4.0, (a.1 + b.1) / 2.0, 1.6, 1.2];
        oval(c, knob, Mat::Yellow, 0.7);
    }

    let (x, y) = CAM.project([213.0, 63.0, 0.84]);
    rect(c, [x - 15.0, y - 24.0, 32.0, 23.0], Mat::RedD, 0.56);
    rect(c, [x - 13.0, y - 22.0, 21.0, 17.0], Mat::Dark, 0.3);
    c.placed([213.0, 62.5], [x - 2.5, y - 13.5], 0.62, |c| {
        things::tv(c, scene);
    });
    for i in 0..2 {
        let dial = [x + 12.4, y - 18.0 + f64::from(i) * 6.0, 1.7, 1.7];
        oval(c, dial, Mat::Cream, 0.8);
    }
    c.placed([214.0, 97.0], [x - 3.0, y - 24.0], 0.8, |c| {
        things::daruma(c, scene);
    });
}

// Somebody on a flat cushion on the mats.
fn on_cushion(c: &mut Canvas, crowd: &Crowd, id: &str, [x, z]: [f64; 2]) {
    CAM.floor_shadow(c, x, z, 15.0, 0.24);
    let (u, v) = CAM.project([x, MATS, z]);
    let cushion = [
        (u - 17.0, v - 3.0),
        (u + 17.0, v - 3.0),
        (u + 21.0, v + 3.0),
        (u - 21.0, v + 3.0),
    ];
    quad(c, cushion, Mat::Red, 0.44);
    crowd.draw(c, id);
}

// The round table with breakfast.
fn round_table(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 151.0, 0.62, 24.0, 0.3);
    let (x, y) = CAM.project([151.0, 76.0, 0.64]);
    let (rx, ry) = (33.0, 7.6);
    for s in [-1.0, 1.0] {
        let leg = [x + s * 20.0, y + 3.0, x + s * 23.0, y + 17.0];
        line(c, &leg, 2.4, Mat::Wood, 0.3);
    }
    oval(c, [x, y + 2.2, rx, ry], Mat::Wood, 0.34);
    let grain = |_, v: f64| 0.62 + (v * 2.4).sin() * 0.02;
    c.oval([x, y, rx, ry], paint(Mat::Wood, grain), &flat);
    bowls(c, scene, [x, y]);
    fish_plate(c, [x, y]);
    teapot(c, [x - 3.0, y - 4.6]);
}

// Rice and soup, steaming.
fn bowls(c: &mut Canvas, scene: &Scene, [x, y]: [f64; 2]) {
    let meal = [
        (-20.0, 1.0, 1.2, Mat::Navy, Mat::White),
        (-11.0, 4.4, 1.1, Mat::Red, Mat::Orange),
        (20.0, 1.0, 1.1, Mat::Yellow, Mat::White),
        (12.0, 4.6, 1.0, Mat::Red, Mat::Orange),
    ];
    for (dx, dy, k, china, fill) in meal {
        bowl(c, [x + dx, y + dy], k, china, fill);
        let above = [x + dx, y + dy - 4.0 * k];
        steam(c, scene.t + dx, above, scene.wind, 2);
    }
}

// The grilled fish and the rolled egg.
fn fish_plate(c: &mut Canvas, [x, y]: [f64; 2]) {
    oval(c, [x, y + 0.6, 9.0, 2.6], Mat::Cyan, 0.74);
    #[rustfmt::skip]
    let fish = [
        x - 7.0, y + 0.4, x - 3.0, y - 1.8, x + 3.0, y - 1.2, x + 7.0, y - 2.6, x + 7.0, y + 1.8,
        x + 2.0, y + 1.6,
    ];
    area(c, &fish, Mat::Orange, 0.6);
    oval(c, [x + 1.0, y - 4.4, 3.4, 1.6], Mat::White, 0.9);
    for i in 0..4 {
        let egg = [x - 1.0 + f64::from(i) * 1.6, y - 5.0, 1.2, 1.0];
        oval(c, egg, Mat::Yellow, 0.72);
    }
}

fn teapot(c: &mut Canvas, [u, v]: [f64; 2]) {
    oval(c, [u - 8.0, v + 0.4, 3.6, 3.4], Mat::Teal, 0.46);
    let spout = [u - 4.6, v, u - 1.8, v - 2.0];
    line(c, &spout, 1.2, Mat::Teal, 0.46);
    oval(c, [u - 8.0, v - 3.0, 1.2, 0.8], Mat::Teal, 0.6);
}

// A ball and blocks in the light at the front.
fn toys(c: &mut Canvas) {
    let (x, y) = CAM.project([192.0, MATS, 0.54]);
    CAM.floor_shadow(c, 192.0, 0.54, 5.0, 0.26);
    ball(c, [x, y - 6.0, 7.0], Mat::Red, 0.6);
    let band = [x - 6.0, y - 8.0, x, y - 5.0, x + 6.0, y - 9.0];
    line(c, &band, 1.2, Mat::Yellow, 0.7);
    let seam = [x - 3.0, y - 12.0, x - 1.0, y - 6.0, x - 3.0, y];
    line(c, &seam, 1.2, Mat::White, 0.9);

    let (u, v) = CAM.project([110.0, MATS, 0.56]);
    for (a, b, mat) in [
        (0.0, 0.0, Mat::Cyan),
        (9.0, 0.0, Mat::Yellow),
        (4.0, -8.0, Mat::Orange),
    ] {
        rect(c, [u + a, v + b - 8.0, 8.0, 8.0], mat, 0.6);
        rect(c, [u + a, v + b - 8.0, 8.0, 1.4], mat, 0.8);
    }
}

// Paper lamp above the table.
fn paper_lamp(c: &mut Canvas, scene: &Scene) {
    let x = 151.0 + scene.springs.lamp[0].x * 0.5;
    line(c, &[151.0, 0.0, x, 7.0], 0.7, Mat::Ink, 0.5);
    let shade = |_, v: f64| 0.9 - (v - 8.0) * 0.02;
    c.oval([x, 13.0, 12.0, 6.6], paint(Mat::White, shade), &flat);
    for i in 0..4 {
        let i = f64::from(i);
        let inset = (i - 1.5).abs() * 1.4;
        let y = 9.0 + i * 2.6;
        line(
            c,
            &[x - 11.0 + inset, y, x + 11.0 - inset, y],
            0.5,
            Mat::Metal,
            0.7,
        );
    }
    rect(c, [x - 2.0, 6.0, 4.0, 1.6], Mat::Wood, 0.4);
    if c.light().night {
        c.glow([80.0, 10.0, 222.0, 120.0], |a, b| {
            let away = hypot(a - 151.0, (b - 40.0) * 0.8);
            (0.7 - away / 80.0).clamp(0.0, 0.5)
        });
    }
}
