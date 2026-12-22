//! The clinic: an aquarium and an eye chart on the back wall, a child on the couch, the
//! nurse with her clipboard and a skeleton in front of a screen.

use super::props::{gust, pane, wave};
use super::*;
use crate::pixel::Mood;
use crate::pixel::crowd::{Arm, Skirt, Stance, Talk};
use crate::pixel::space::{Cuboid, DrawList, Room, Surface};

const CAM: Camera = Camera::new([172.0, 26.0], [64.0, 196.0], [6.0, 78.0])
    .center([190.0, 30.0])
    .eye(34.0);
const WALL_H: i32 = 72;
const TAU: f64 = std::f64::consts::TAU;
// The child on the couch is drawn smaller than its distance says.
const PATIENT_SCALE: f64 = 0.27;

pub(in crate::pixel) const KLINIK: Place = Place {
    host: "ishikawa",
    secrets: &[
        Secret::new("skel", [196.0, 24.0, 26.0, 86.0]),
        Secret::new("fish", [178.0, 46.0, 20.0, 20.0]),
        Secret::new("eye", [172.0, 14.0, 22.0, 30.0]),
        Secret::new("scale", [164.0, 88.0, 24.0, 28.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    wind: |scene| gust(scene.t, 10.0, 6.0, 2.6),
    still,
    people,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([132, WALL_H], back_wall);
    let right = c.sheet([110, WALL_H], cupboard_wall);
    let left = c.sheet([100, WALL_H], door_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::Sheet(&left)),
        floor: Some(Surface::tiles(132.0, 11.0, Mat::Cream, 0.7, -0.09)),
        ceiling: Some(Surface::dots(|u, v, _| {
            let lamp = ((v * 3.0) % 1.0 - 0.5).abs() < 0.2 && (u - 0.6).abs() < 0.16;
            (Mat::White, if lamp { 1.0 } else { 0.64 })
        })),
    };
    CAM.room(c, &room);
    CAM.sun_floor(c, [100.0, 142.0], &[0.9], 0.3);
    Vec::new()
}

// White above, tiles up to the hip and a skirting board.
fn panelled(c: &mut Canvas, width: f64, light: f64) {
    rect(c, [0.0, 0.0, width, 72.0], Mat::White, light);
    rect(c, [0.0, 44.0, width, 28.0], Mat::Cyan, light);
    rect(c, [0.0, 43.0, width, 1.6], Mat::Teal, 0.6);
    rect(c, [0.0, 69.0, width, 3.0], Mat::Teal, 0.5);
}

// A window with its sill and the light box.
fn back_wall(c: &mut Canvas) {
    panelled(c, 132.0, 0.72);
    pane(c, [32.0, 7.0, 44.0, 32.0], 9.0);
    rect(c, [28.0, 41.0, 52.0, 2.4], Mat::Wood, 0.66);
    rect(c, [53.0, 7.0, 1.6, 32.0], Mat::White, 0.8);
    rect(c, [93.0, 5.0, 19.0, 28.0], Mat::White, 1.0);
    for y in [4.0, 33.0] {
        rect(c, [92.0, y, 21.0, 1.2], Mat::Metal, 0.5);
    }
}

// The medicine cabinet, a poster and a door.
fn cupboard_wall(c: &mut Canvas) {
    const PACKS: [Mat; 6] = [
        Mat::Wood,
        Mat::White,
        Mat::Blue,
        Mat::Red,
        Mat::Green,
        Mat::White,
    ];
    panelled(c, 110.0, 0.66);
    rect(c, [4.0, 6.0, 30.0, 38.0], Mat::Metal, 0.6);
    for r in 0..3usize {
        let row = r as f64 * 12.0;
        rect(c, [5.4, 8.0 + row, 27.0, 10.6], Mat::Glass, 0.72);
        for i in 0..6usize {
            let x = 7.0 + i as f64 * 4.2;
            rect(c, [x, 12.6 + row, 3.0, 6.0], PACKS[(i + r) % 6], 0.6);
            rect(c, [x, 11.4 + row, 3.0, 1.4], Mat::White, 0.9);
        }
    }

    rect(c, [42.0, 8.0, 20.0, 28.0], Mat::Yellow, 0.7);
    rect(c, [44.0, 11.0, 16.0, 1.6], Mat::Ink, 0.5);
    oval(c, [52.0, 23.0, 5.0, 6.0], Mat::Red, 0.5);
    rect(c, [44.0, 31.0, 16.0, 1.2], Mat::Ink, 0.5);

    rect(c, [72.0, 4.0, 36.0, 68.0], Mat::Teal, 0.5);
    rect(c, [74.0, 6.0, 32.0, 64.0], Mat::Teal, 0.64);
    rect(c, [77.0, 38.0, 2.0, 6.0], Mat::Metal, 0.8);
}

// A door, and the chart to measure how tall one is with a giraffe on it.
fn door_wall(c: &mut Canvas) {
    panelled(c, 100.0, 0.7);
    rect(c, [34.0, 8.0, 30.0, 64.0], Mat::Wood, 0.5);
    rect(c, [36.0, 10.0, 26.0, 62.0], Mat::Wood, 0.72);
    rect(c, [41.0, 16.0, 12.0, 18.0], Mat::Glass, 0.8);
    rect(c, [39.0, 38.0, 2.0, 8.0], Mat::Metal, 0.8);

    #[rustfmt::skip]
    let neck = [
        7.0, 68.0, 17.0, 68.0, 17.0, 48.0, 15.0, 44.0, 14.0, 20.0, 10.0, 20.0, 10.0, 46.0, 7.0,
        50.0,
    ];
    area(c, &neck, Mat::Yellow, 0.66);
    let head = [9.0, 21.0, 8.0, 13.0, 16.0, 13.0, 21.0, 18.0, 15.0, 21.0];
    area(c, &head, Mat::Yellow, 0.7);
    point(c, 14.0, 16.0, Mat::Ink, 0.5);
    for x in [10.0, 14.0] {
        line(c, &[x, 13.0, x, 9.0], 0.8, Mat::Wood, 0.5);
    }
    for i in 0..9 {
        let n = f64::from(i);
        let spot = [9.4 + hash(n) * 5.0, 24.0 + n * 5.0, 1.5, 1.7];
        oval(c, spot, Mat::Wood, 0.55);
    }
    for i in 0..11 {
        let long = if i % 2 != 0 { 2.4 } else { 4.0 };
        let mark = [19.0, 14.0 + f64::from(i) * 5.0, long, 0.8];
        rect(c, mark, Mat::Ink, 0.5);
    }
}

fn people(_: &Scene) -> Vec<Folk> {
    let (x, y) = CAM.project([126.0, CAM.floor(), 0.7]);
    vec![
        Folk {
            stance: Stance::Sitting(6.0),
            look: [0.6, 0.0],
            mood: Mood::Thinking,
            screen: Some([x, y, PATIENT_SCALE]),
            trousers: Some(Mat::Navy),
            ..Folk::new("pat", "daiki", [126.0, 0.7])
        },
        Folk {
            skirt: Skirt::Of(Mat::Cyan),
            talk: Talk::Chatting,
            look: [-0.7, 0.0],
            yaw: Some(-0.25),
            arms: [Arm::front([-104.0, 420.0, -66.0, 440.0]), Arm::default()],
            ..Folk::new("nurse", "uketsuke", [148.0, 0.7])
        },
    ]
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    CAM.wall(c, 1.0, |c| {
        c.placed([120.0, 12.0], [118.0, 12.0], 0.84, |c| curtains(c, scene));
        c.placed([175.0, 12.0], [164.0, 11.0], 0.9, |c| chart(c, scene));
    });
    let mut list = DrawList::default();
    list.add(0.82, stool);
    list.add(0.9, medicine_chest);
    list.add(0.88, |c| {
        let at = [174.0, 58.0, 0.88];
        CAM.stand(c, [169.0, 79.0], at, 0.74, |c| aquarium(c, scene));
    });
    list.add(0.74, |c| couch(c, scene, crowd));
    list.add(0.66, |c| nurse(c, crowd));
    list.add(0.62, |c| screen(c, scene));
    list.add(0.61, |c| {
        CAM.floor_shadow(c, 164.0, 0.62, 8.0, 0.2);
        let at = [163.0, 78.0, 0.62];
        CAM.stand(c, [142.0, 114.0], at, 0.6, |c| teddy(c, scene));
    });
    list.paint(c);
}

// A line between two positions in the room.
fn strut(c: &mut Canvas, from: [f64; 3], to: [f64; 3], width: f64, light: f64) {
    let ((ax, ay), (bx, by)) = (CAM.project(from), CAM.project(to));
    line(c, &[ax, ay, bx, by], width, Mat::Metal, light);
}

// Curtains swell at both sides of the window.
fn curtains(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x.abs());
    for (x, inward) in [(95.0, 1.0), (146.0, -1.0)] {
        let mut outline = vec![x, 13.0];
        for k in 0..=6 {
            let k = f64::from(k);
            let swell = 9.0 + sway * k * 1.5 + wave(k, t, 0.4);
            outline.extend([x + inward * swell, 13.0 + k * 7.6]);
        }
        outline.extend([x, 59.0]);
        let folds = |x: f64, y: f64| {
            let fold = (x * 0.8 + (y * 0.1).sin()).floor() % 3.0;
            0.74 - if fold != 0.0 { 0.0 } else { 0.12 }
        };
        c.fill(&[outline], paint(Mat::Cyan, folds), &flat);
    }
    rect(c, [92.0, 12.0, 57.0, 1.6], Mat::Metal, 0.5);
}

// The eye chart: rings, or a word for good eyes.
fn chart(c: &mut Canvas, scene: &Scene) {
    if scene.since("eye") < 7.0 {
        let ink = paint(Mat::Ink, 0.5);
        c.text("よ", 170.0, 13.0, 9.0, ink);
        c.text("くみ", 167.0, 24.0, 8.0, ink);
        c.text("えた", 167.0, 34.0, 8.0, ink);
        return;
    }

    for r in 0..4 {
        for i in 0..=r {
            let (row, n) = (f64::from(r), f64::from(i));
            let size = 3.4 - row * 0.65;
            let x = 175.0 + (n - row / 2.0) * (size * 2.0 + 1.4);
            let gap = f64::from((r * 3 + i * 5 + 1) % 4);
            ring(c, [x, 17.0 + row * 7.6, size], gap);
        }
    }
}

// A ring with its opening turned `gap` quarters.
fn ring(c: &mut Canvas, [x, y, r]: [f64; 3], gap: f64) {
    let arc: Vec<f64> = (3..=21)
        .flat_map(|k| {
            let a = f64::from(k) / 24.0 * TAU + gap * std::f64::consts::PI / 2.0;
            [x + a.cos() * r, y + a.sin() * r]
        })
        .collect();
    line(c, &arc, 0.9, Mat::Ink, 0.5);
}

// A stool with folded towels.
fn stool(c: &mut Canvas) {
    CAM.floor_shadow(c, 74.0, 0.8, 12.0, 0.22);
    let seat = Cuboid::new([67.0, 80.0], [65.0, 68.0], [0.77, 0.96], Mat::Orange, 0.6);
    CAM.cuboid(c, &seat.edged());
    for z in [0.78, 0.94] {
        strut(c, [79.0, 68.0, z], [79.0, 78.0, z], 1.4, 0.5);
    }
    let rest = Cuboid::new([67.0, 69.0], [52.0, 64.0], [0.77, 0.96], Mat::Orange, 0.5);
    CAM.cuboid(c, &rest);
    let (x, y) = CAM.project([74.0, 65.0, 0.88]);
    rect(c, [x - 5.0, y - 1.6, 9.0, 1.8], Mat::Cyan, 0.7);
    rect(c, [x - 4.0, y - 3.2, 9.0, 1.8], Mat::Red, 0.6);
}

// The white chest with the red cross, under the aquarium.
fn medicine_chest(c: &mut Canvas) {
    let chest = Cuboid::new([158.0, 192.0], [58.0, 78.0], [0.8, 0.97], Mat::White, 0.62);
    CAM.cuboid(c, &chest.edged());
    strut(c, [175.0, 59.0, 0.8], [175.0, 77.0, 0.8], 0.7, 0.4);
    let (x, y) = CAM.project([166.0, 67.0, 0.8]);
    rect(c, [x - 3.6, y - 1.2, 7.0, 2.2], Mat::Red, 0.55);
    rect(c, [x - 1.2, y - 3.6, 2.2, 7.0], Mat::Red, 0.55);
}

fn aquarium(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    rect(c, [150.0, 57.0, 38.0, 22.0], Mat::Glass, 0.8);
    let water =
        |x: f64, y: f64| 0.74 - (y - 60.0) * 0.016 + (x * 0.5 + t * 2.0 + y * 0.3).sin() * 0.03;
    c.rect([151.4, 60.0, 35.2, 18.0], paint(Mat::Cyan, water));
    rect(c, [151.4, 75.4, 35.2, 2.6], Mat::Cream, 0.6);
    for i in 0..4 {
        let n = f64::from(i);
        let weed: Vec<f64> = (0..=4)
            .flat_map(|k| {
                let k = f64::from(k);
                let bend = (t * 1.4 + k * 0.9 + n).sin() * k * 0.45;
                [155.0 + n * 9.0 + bend, 76.0 - k * 2.6]
            })
            .collect();
        line(c, &weed, 1.1, Mat::Leaf, 0.45);
    }

    fishes(c, scene);
    for i in 0..5 {
        let n = f64::from(i);
        let p = (t * 0.5 + n / 5.0) % 1.0;
        let x = 182.0 + (p * 9.0 + n).sin();
        point(c, x, 75.0 - p * 14.0, Mat::White, 0.95);
    }
    rect(c, [150.0, 57.0, 38.0, 1.4], Mat::Dark, 0.4);
}

// They swim to and fro; poked, they chase each other in a circle.
fn fishes(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    let startled = scene.since("fish") < 5.0;
    let colours = [Mat::Orange, Mat::Red, Mat::Yellow, Mat::Orange];
    for (i, mat) in colours.into_iter().enumerate() {
        let n = i as f64;
        let p = t * (0.5 + n * 0.13) + n * 2.0;
        let way = if p.cos() > 0.0 { 1.0 } else { -1.0 };
        let (x, y) = if startled {
            let q = n / 4.0 * TAU + t * 3.0;
            (169.0 + q.cos() * 9.0, 68.0 + q.sin() * 4.6)
        } else {
            let bob = (t * 2.0 + n).sin() * 0.7;
            (169.0 + p.sin() * 13.0, 64.5 + n * 3.0 + bob)
        };
        oval(c, [x, y, 2.5, 1.5], mat, 0.58);
        let flick = (t * 12.0 + n).sin() * 0.7;
        let end = x - way * 4.6;
        let tail = [x - way * 2.0, y, end, y - 1.7 + flick, end, y + 1.7 + flick];
        area(c, &tail, Mat::Orange, 0.66);
        point(c, x + way * 1.4, y - 0.4, Mat::Ink, 0.5);
    }
}

// The child sits on the couch and swings its legs.
fn couch(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    CAM.floor_shadow(c, 118.0, 0.72, 20.0, 0.2);
    let seat = Cuboid::new([98.0, 138.0], [62.0, 66.0], [0.62, 0.8], Mat::Teal, 0.56);
    CAM.cuboid(c, &seat.top(Mat::White));
    for x in [100.0, 136.0] {
        strut(c, [x, 66.0, 0.63], [x, 78.0, 0.63], 1.4, 0.5);
    }
    crowd.draw(c, "pat");

    let (x, y) = CAM.project([126.0, 65.0, 0.66]);
    for side in [-1.0, 1.0] {
        let kick = if side > 0.0 {
            (scene.t * 2.4).sin() * 1.4
        } else {
            0.0
        };
        let leg = [x + side * 4.0, y - 2.0, x + side * 4.6, y + 13.0 + kick];
        line(c, &leg, 5.0, Mat::Navy, 0.5);
        let shoe = [x + side * 4.8, y + 14.0 + kick, 3.6, 2.0];
        oval(c, shoe, Mat::White, 0.9);
    }
}

fn nurse(c: &mut Canvas, crowd: &Crowd) {
    CAM.floor_shadow(c, 148.0, 0.7, 9.0, 0.22);
    crowd.draw(c, "nurse");

    // Her clipboard.
    let (x, y) = CAM.project([143.0, 62.0, 0.7]);
    #[rustfmt::skip]
    let board = [
        x - 4.0, y - 5.0, x + 4.0, y - 6.0, x + 4.6, y + 3.0, x - 3.4, y + 4.0,
    ];
    area(c, &board, Mat::Wood, 0.62);
    #[rustfmt::skip]
    let sheet = [
        x - 3.0, y - 4.0, x + 3.0, y - 4.8, x + 3.6, y + 2.0, x - 2.4, y + 3.0,
    ];
    area(c, &sheet, Mat::White, 0.95);
}

// The folding screen, the drip stand and the skeleton before them.
fn screen(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 183.0, 0.62, 11.0, 0.24);
    let (ax, ay) = CAM.project([178.0, 14.0, 0.66]);
    let (bx, by) = CAM.project([197.0, 72.0, 0.66]);
    let w = (bx - ax) / 9.0;
    for i in 0..9 {
        let n = f64::from(i);
        let q = scene.springs.cloth.x * 0.3 + (n * 1.4).sin() * 0.5;
        let (left, right) = (ax + n * w, ax + (n + 1.0) * w);
        let hem = by + (n * 2.0).sin() * 0.8;
        let fold = [left, ay, right, ay, right + q, hem, left + q, hem];
        area(c, &fold, Mat::Teal, if i % 2 != 0 { 0.5 } else { 0.38 });
    }
    rect(c, [ax - 2.0, ay - 1.6, bx - ax + 4.0, 1.8], Mat::Metal, 0.7);

    let (x, y) = CAM.project([183.0, 78.0, 0.62]);
    let pole = [x + 7.0, y, x + 7.0, y - 88.0, x, y - 88.0];
    line(c, &pole, 1.6, Mat::Metal, 0.6);
    line(c, &[x - 9.0, y, x + 14.0, y], 2.4, Mat::Metal, 0.46);
    let at = [182.0, 77.0, 0.62];
    CAM.stand(c, [206.0, 88.0], at, 0.72, |c| skeleton(c, scene));
}

fn bone(c: &mut Canvas, points: &[f64], width: f64) {
    line(c, points, width, Mat::Cream, 0.92);
}

// It hangs, and dances when poked.
fn skeleton(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("skel");
    let dancing = e < 6.0;
    let a = if dancing {
        (e * 7.0).sin()
    } else {
        scene.springs.sign.x * 0.08
    };
    let x = 206.0 + a * if dancing { 2.4 } else { 1.0 };
    let jump = if dancing {
        (e * 7.0).sin().abs() * -2.0
    } else {
        0.0
    };
    let y = 26.0 + jump;

    skull(c, x, y);
    bone(c, &[x, y + 6.0, 206.0, 56.0], 1.0);
    for i in 0..4 {
        let n = f64::from(i);
        let (out, down) = (5.0 - n * 0.6, y + n * 3.6);
        #[rustfmt::skip]
        let rib = [x - out, down + 11.0, x, down + 9.6, x + out, down + 11.0];
        bone(c, &rib, 1.0);
    }
    let pelvis = [201.0, 54.0, 211.0, 54.0, 209.0, 59.0, 203.0, 59.0];
    area(c, &pelvis, Mat::Cream, 0.84);

    for s in [-1.0, 1.0] {
        let u = if dancing {
            (e * 7.0 + s).sin() * 1.1 + 1.3
        } else {
            0.12 + a * s * 0.3
        };
        let (ex, ey) = (x + s * (5.0 + u.sin() * 8.0), y + 9.0 + u.cos() * 9.0);
        let hand = [
            ex + s * if dancing { 3.0 } else { 0.6 },
            ey + if dancing { -8.0 } else { 10.0 },
        ];
        bone(c, &[x + s * 5.0, y + 9.0, ex, ey, hand[0], hand[1]], 1.0);

        let k = if dancing {
            (e * 7.0 + s * 1.5).sin() * 3.0
        } else {
            a
        };
        let hip = 206.0 + s * 4.0;
        bone(c, &[206.0 + s * 3.0, 58.0, hip + k, 71.0, hip, 84.0], 1.2);
        bone(c, &[hip, 84.0, 206.0 + s * 7.0, 85.0], 1.0);
    }
    if dancing {
        c.say("カタカタ", 150.0, 2.0);
    }
}

fn skull(c: &mut Canvas, x: f64, y: f64) {
    oval(c, [x, y, 4.8, 5.0], Mat::Cream, 0.9);
    rect(c, [x - 2.4, y + 3.6, 5.0, 2.6], Mat::Cream, 0.84);
    for side in [-1.8, 1.8] {
        oval(c, [x + side, y, 1.2, 1.4], Mat::Ink, 0.5);
    }
    point(c, x, y + 2.4, Mat::Ink, 0.5);
    for i in 0..3 {
        let tooth = [x - 1.8 + f64::from(i) * 1.5, y + 4.4, 0.5, 1.4];
        rect(c, tooth, Mat::Ink, 0.5);
    }
}

// Waits on his stool with a plaster; poked, he hops and waves.
fn teddy(c: &mut Canvas, scene: &Scene) {
    let e = scene.since("scale");
    let hop = if e < 1.0 {
        (e * std::f64::consts::PI).sin() * 5.0
    } else {
        0.0
    };
    let y = 90.0 - hop;
    let waving = e < 4.0;
    let wave = if waving { (e * 12.0).sin() * 2.0 } else { 0.0 };

    rect(c, [132.0, 98.0, 20.0, 2.0], Mat::Teal, 0.5);
    for x in [135.0, 147.0] {
        rect(c, [x, 100.0, 2.0, 14.0], Mat::Metal, 0.5);
    }
    oval(c, [142.0, y + 3.0, 5.6, 5.6], Mat::Wood, 0.66);
    oval(c, [142.0, y - 5.0, 5.0, 4.6], Mat::Wood, 0.72);
    for s in [-1.0, 1.0] {
        let ear = [142.0 + s * 4.0, y - 9.0, 1.9, 1.9];
        oval(c, ear, Mat::Wood, 0.62);
        let paw = [142.0 + s * 5.0, y + 7.4, 2.4, 1.8];
        oval(c, paw, Mat::Wood, 0.6);
        point(c, 142.0 + s * 1.9, y - 5.6, Mat::Ink, 0.5);
    }
    oval(c, [142.0, y - 3.4, 2.0, 1.5], Mat::Cream, 0.8);
    point(c, 142.0, y - 4.0, Mat::Ink, 0.5);

    oval(c, [136.6, y + 2.0, 1.7, 3.0], Mat::Wood, 0.6);
    let raised = y + if waving { -2.0 } else { 2.0 } - wave.abs();
    oval(c, [148.0, raised, 1.7, 3.0], Mat::Wood, 0.6);
    let plaster = [143.0, y - 8.6, 146.0, y - 6.6];
    line(c, &plaster, 1.6, Mat::Cream, 0.95);
    if e < 3.0 {
        c.say("いたい", 146.0, 68.0);
    }
}
