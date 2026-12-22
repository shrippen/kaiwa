//! The greengrocer's: from the cool shop out into the bright street, along steps full of
//! fruit.
//!
//! ```text
//!   left wall     the open front: awning, street, shops across     right wall
//!   two steps     drum   customer   melon, cat     three steps     shelves
//! ```

mod goods;
mod shop;

use super::props::{cat_with_coat, gust, lamp, wave};
use super::*;
use crate::pixel::canvas::inside;
use crate::pixel::crowd::{Arm, Joy, Skirt};
use crate::pixel::space::{Cuboid, DrawList};

const CAM: Camera = Camera::new([108.0, 44.0], [40.0, 180.0], [10.0, 86.0])
    .eye(41.0)
    .near(0.2);
// Slot of `scene.springs.own`: the spring the scale's pan hangs on.
const PAN: usize = 0;

pub(in crate::pixel) const LADEN: Place = Place {
    host: "verkaeufer",
    secrets: &[
        Secret::new("fruit", [116.0, 68.0, 22.0, 20.0]),
        Secret::new("cat", [118.0, 92.0, 26.0, 24.0]),
        Secret::new("balance", [156.0, 10.0, 18.0, 32.0]),
        Secret::new("wheel", [86.0, 52.0, 20.0, 30.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("pass", 12.0)],
    wind: |scene| gust(scene.t, 9.0, 5.0, 2.4),
    still: shop::still,
    people,
    tick,
    live,
    ..PLAIN
};

// The pan jumps when the person in front does, and trembles in the wind.
fn tick(scene: &mut Scene, dt: f64) {
    let jolt = if scene.hop.abs() > 0.4 {
        scene.hop * 0.12
    } else {
        0.0
    };
    let target = jolt + scene.wind * 3.0 * (scene.t * 14.0).sin();
    scene.springs.own[PAN].to(target, dt, 260.0, 5.0);
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let glad = if t % 23.0 > 19.0 {
        Joy::Delighted
    } else {
        Joy::Calm
    };
    let paying = [104.0, 400.0, 116.0, 372.0 + (t * 0.8).sin() * 8.0];
    let mut people = vec![Folk {
        skirt: Skirt::Of(Mat::Purple),
        look: [0.7, 0.4],
        yaw: Some(0.45),
        arms: [Arm::default(), Arm::front(paying)],
        joy: glad,
        ..Folk::new("cust", "matsumoto", [116.0, 0.8])
    }];

    let passing = scene.event("pass");
    if passing >= 0.0 {
        people.push(Folk {
            yaw: Some(0.5),
            look: [0.8, 0.0],
            skirt: Skirt::Of(Mat::Red),
            stride: (t * 4.0).sin(),
            ..Folk::new("pass", "misaki", [52.0 + passing * 8.0, 1.16])
        });
    }
    people
}

fn live(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    if scene.event("pass") >= 0.0 {
        // Only where the open front shows the street.
        c.through(inside([63.0, 19.0, 132.0, 74.0]), |c| {
            crowd.draw(c, "pass");
        });
    }
    awning(c, scene);
    floor_things(c, scene, crowd);
    bulbs(c, scene);
    hanging_fruit(c, scene);
    let x = CAM.project([143.0, 0.0, 0.62]).0;
    let pan = scene.springs.own[PAN].x;
    c.placed([156.0, 9.0], [x, -30.0], 0.9, |c| {
        goods::scale(c, scene, pan)
    });
}

// The striped cloth over the front, with the shop's name.
fn awning(c: &mut Canvas, scene: &Scene) {
    let sway = scene.springs.cloth.x;
    for i in 0..11 {
        let n = f64::from(i);
        let x = 44.0 + n * 12.2;
        let a = sway * 0.9 + wave(n, scene.t, 0.3);
        let flap = [x, 17.0, x + 11.4, 17.0, x + 11.4 + a, 25.0, x + a, 25.0];
        let mat = if i % 2 != 0 { Mat::Navy } else { Mat::Blue };
        area(c, &flap, mat, 0.44);
    }
    for (i, letter) in ["や", "お", "や"].into_iter().enumerate() {
        let x = 95.0 + i as f64 * 12.2 + sway * 0.5;
        c.text(letter, x, 17.0, 7.0, paint(Mat::White, 0.95));
    }
}

// The customer deciding, the lot drum, the melon on its cushion and the cat.
fn floor_things(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    let mut list = DrawList::default();
    list.add(0.8, |c| customer(c, crowd));
    list.add(0.9, |c| drum_stand(c, scene));
    list.add(0.6, |c| melon_stand(c, scene));
    list.add(0.47, |c| cat_crate(c, scene));
    list.paint(c);
}

// A crate or box standing on the floor, its top edge lit.
fn stand_box(c: &mut Canvas, x: [f64; 2], y: f64, z: [f64; 2], mat: Mat) {
    let body = Cuboid::new(x, [y, 86.0], z, mat, 0.5);
    CAM.cuboid(c, &body.edged());
}

fn customer(c: &mut Canvas, crowd: &Crowd) {
    CAM.floor_shadow(c, 116.0, 0.8, 9.0, 0.26);
    crowd.draw(c, "cust");

    // Her basket.
    let (x, y) = CAM.project([108.0, 66.0, 0.8]);
    rect(c, [x - 5.0, y - 2.0, 10.0, 7.0], Mat::Yellow, 0.56);
    let handle = [x - 4.0, y - 2.0, x, y - 8.0, x + 4.0, y - 2.0];
    line(c, &handle, 0.9, Mat::Wood, 0.5);
    oval(c, [x - 2.0, y - 3.0, 2.0, 2.0], Mat::Leaf, 0.6);
    oval(c, [x + 2.0, y - 2.6, 1.8, 1.8], Mat::Red, 0.6);
}

fn drum_stand(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 91.0, 0.9, 8.0, 0.24);
    stand_box(c, [84.0, 98.0], 72.0, [0.84, 0.94], Mat::Red);
    let (x, y) = CAM.project([91.0, 80.0, 0.84]);
    rect(c, [x - 6.0, y - 3.4, 12.0, 6.4], Mat::White, 0.9);
    for (i, mat) in [Mat::Red, Mat::Yellow, Mat::Green].into_iter().enumerate() {
        let ball = [x - 3.6 + i as f64 * 3.6, y - 0.2, 1.2, 1.2];
        oval(c, ball, mat, 0.56);
    }
    let at = [91.0, 72.0, 0.88];
    CAM.stand(c, [221.0, 88.0], at, 0.6, |c| goods::drum(c, scene));
}

fn melon_stand(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 119.0, 0.6, 9.0, 0.26);
    stand_box(c, [112.0, 126.0], 74.0, [0.55, 0.65], Mat::Wood);
    let (x, y) = CAM.project([119.0, 74.0, 0.6]);
    oval(c, [x, y - 0.6, 9.0, 2.4], Mat::Purple, 0.5);
    let at = [119.0, 73.6, 0.6];
    CAM.stand(c, [129.0, 83.0], at, 0.62, |c| goods::melon(c, scene));
}

fn cat_crate(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 119.0, 0.46, 8.0, 0.26);
    stand_box(c, [112.0, 126.0], 80.0, [0.42, 0.5], Mat::Orange);
    let (x, y) = CAM.project([119.0, 80.0, 0.46]);
    cat_with_coat(c, scene, [x, y - 1.0], Mat::Dark);
}

// Bulbs in a row over the fruit.
fn bulbs(c: &mut Canvas, scene: &Scene) {
    for (i, z) in [0.9, 0.66, 0.46].into_iter().enumerate() {
        let (x, y) = CAM.project([146.0, 14.0, z]);
        let swing = scene.springs.lamp[i % 2].x * 0.05;
        c.placed([0.0, 0.0], [x, y], 1.0 / z * 0.74, |c| bulb(c, swing));
    }
}

// A lamp hanging from `(0, -8)` and the light it throws.
fn bulb(c: &mut Canvas, swing: f64) {
    let [u, v] = lamp(c, [0.0, -8.0], swing, 10.0, Mat::Orange);
    oval(c, [u, v + 1.0, 1.8, 1.8], Mat::White, 1.0);
    c.glow([u - 18.0, v, u + 18.0, v + 34.0], |a, b| {
        (0.36 - (a - u).abs() / (7.0 + (b - v) * 0.6) * 0.3).clamp(0.0, 0.3)
    });
}

// What hangs on strings from the beam.
#[derive(Clone, Copy)]
enum Bunch {
    Bananas,
    Onions,
}

fn hanging_fruit(c: &mut Canvas, scene: &Scene) {
    let sway = scene.springs.cloth.x;
    for (x, z, bunch) in [
        (128.0, 0.8, Bunch::Onions),
        (160.0, 0.54, Bunch::Bananas),
        (172.0, 0.72, Bunch::Onions),
    ] {
        let (at_x, y) = CAM.project([x, 11.0, z]);
        let k = 1.0 / z;
        let a = sway * 0.3 + (scene.t * 0.9 + x).sin() * 0.3;
        let string = [at_x, y.min(0.0), at_x + a, y + 5.0 * k];
        line(c, &string, 0.7, Mat::Wood, 0.6);
        match bunch {
            Bunch::Bananas => bananas(c, [at_x + a, y], k),
            Bunch::Onions => onions(c, [at_x + a, y], k),
        }
    }
}

fn bananas(c: &mut Canvas, [x, y]: [f64; 2], k: f64) {
    for i in 0..5 {
        let n = f64::from(i);
        #[rustfmt::skip]
        let banana = [
            x, y + 5.0 * k, x - 4.0 * k + n * 2.0 * k, y + 9.0 * k,
            x - 3.0 * k + n * 1.6 * k, y + 13.0 * k,
        ];
        line(c, &banana, 1.7 * k, Mat::Yellow, 0.6 + n * 0.03);
    }
}

fn onions(c: &mut Canvas, [x, y]: [f64; 2], k: f64) {
    for i in 0..6 {
        let side = if i % 2 != 0 { 1.6 } else { -1.4 };
        let at = [x + side * k, y + (6.0 + f64::from(i) * 1.7) * k];
        goods::round(c, at, 1.7 * k, Mat::Orange, 0.56);
    }
}
