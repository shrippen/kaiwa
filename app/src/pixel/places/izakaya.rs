//! An izakaya on a rainy night: the last seat at the counter, the grill before us, the
//! lane behind the door.

mod counter;
mod house;

use super::props::{gust, lantern, sized, wave};
use super::*;
use crate::pixel::canvas::inside;
use crate::pixel::crowd::{Arm, Joy, Stance, Talk};
use crate::pixel::math::hypot;
use crate::pixel::space::DrawList;

const CAM: Camera = Camera::new([162.0, 34.0], [44.0, 220.0], [-4.0, 84.0]).near(0.22);
// The open door to the lane.
const DOOR: [f64; 4] = [91.0, 17.0, 131.0, 84.0];
// Where the guest's stool stands.
const STOOL_X: f64 = 128.0;
const GUEST_Z: f64 = 0.92;
const FLAME_S: f64 = 5.0;
const GUEST_S: f64 = 12.0;
const PI: f64 = std::f64::consts::PI;

pub(in crate::pixel) const IZAKAYA: Place = Place {
    host: "kenta",
    secrets: &[
        Secret::new("neko", [170.0, 54.0, 20.0, 30.0]),
        Secret::new("beer", [108.0, 64.0, 26.0, 28.0]),
        Secret::new("lamp", [136.0, 0.0, 22.0, 26.0]),
        Secret::new("grill", [140.0, 46.0, 30.0, 20.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("flame", FLAME_S), Event::new("guest", GUEST_S)],
    wind: |scene| gust(scene.t, 10.0, 5.0, 2.0) * 0.4,
    still: house::still,
    people,
    live,
    ..PLAIN
};

fn delighted(happy: bool) -> Joy {
    if happy { Joy::Delighted } else { Joy::Calm }
}

// Who sits at the counter.
fn regular(t: f64) -> Folk {
    // From the hips down to the soles, on the back wall.
    const HIPS_UP: f64 = (752.0 - 500.0) * 0.3 * 48.0 / (752.0 * 0.3 - 192.0 * 0.3);
    let folk = Folk {
        stance: Stance::Sitting(0.0),
        trousers: Some(Mat::Navy),
        yaw: Some(0.3),
        look: [0.5, 0.3],
        talk: Talk::Chatting,
        joy: delighted(t % 23.0 > 18.0),
        arms: [Arm::default(), Arm::front([112.0, 400.0, 150.0, 390.0])],
        ..Folk::new("a", "kimura", [0.0, 0.0])
    };
    sized(folk, &CAM, [STOOL_X, 66.0 + HIPS_UP, GUEST_Z])
}

// The cook turns the skewers.
fn cook(scene: &Scene) -> Folk {
    let t = scene.t;
    let hand = 390.0 + (t * 1.6).sin() * 14.0;
    let folk = Folk {
        yaw: Some(-0.5),
        look: [-0.6, 0.7],
        sleeve: Some(Mat::Navy),
        joy: delighted(t % 29.0 > 25.0 || scene.since("grill") < 4.0),
        arms: [
            Arm::front([-112.0, 410.0, -150.0, hand]),
            Arm::front([104.0, 430.0, 40.0, 420.0]),
        ],
        ..Folk::new("cook", "daiki", [0.0, 0.0])
    };
    sized(folk, &CAM, [188.0, 84.0, 0.7])
}

// Somebody comes in from the rain, `since` seconds ago, looks around and leaves again.
// He starts and ends beside the door, where nobody sees him.
fn newcomer(t: f64, since: f64) -> Folk {
    // Eyes to soles of a figure at scale 1.
    const FIGURE_HIGH: f64 = 752.0 * 0.3 - 192.0 * 0.3;
    const WALK_S: f64 = 4.0;
    let way = (since.min(GUEST_S - since) / WALK_S).clamp(0.0, 1.0);
    let leaves = since > GUEST_S - WALK_S;
    let stride = if way < 1.0 {
        (t * 4.0).sin() * 0.5
    } else {
        0.0
    };
    Folk {
        screen: Some([78.0 + way * 26.0, 84.0, 44.0 / FIGURE_HIGH]),
        trousers: Some(Mat::Dark),
        stride,
        look: [if leaves { -0.5 } else { 0.5 }, 0.3],
        joy: delighted(since > 6.0),
        arms: [Arm::default(), Arm::front([104.0, 380.0, 60.0, 250.0])],
        ..Folk::new("g", "sato-ken", [0.0, 1.0])
    }
}

fn people(scene: &Scene) -> Vec<Folk> {
    let mut people = vec![regular(scene.t), cook(scene)];
    let since = scene.event("guest");
    if since >= 0.0 {
        people.push(newcomer(scene.t, since));
    }
    people
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    c.through(inside(DOOR), |c| {
        if scene.event("guest") >= 0.0 {
            crowd.draw(c, "g");
        }
        rain(c, scene.t);
    });
    noren(c, scene);

    let mut list = DrawList::default();
    list.add(GUEST_Z + 0.001, move |c| on_stool(c, crowd));
    list.add(0.66, move |c| {
        crowd.draw(c, "cook");
    });
    list.add(0.6, counter::board);
    list.add(0.599, move |c| counter::dishes(c, scene));
    list.add(0.46, counter::barrel);
    list.paint(c);
    lanterns(c, scene);
}

// Drops in the lane and their rings on the ground.
fn rain(c: &mut Canvas, t: f64) {
    for i in 0..26 {
        let i = f64::from(i);
        let p = (t * 1.7 + hash(i)) % 1.0;
        let x = 90.0 + hash(i + 30.0) * 42.0 - p * 3.0;
        let y = 14.0 + p * 66.0;
        line(c, &[x, y, x - 0.5, y + 4.0], 0.5, Mat::Glass, 0.7);
    }
    for i in 0..5 {
        let i = f64::from(i);
        let p = (t * 0.8 + hash(i + 4.0)) % 1.0;
        let x = 95.0 + hash(i + (t * 0.8 + hash(i + 4.0)).floor() * 7.0) * 32.0;
        let ring = [x, 80.0 - hash(i) * 3.0, 1.0 + p * 3.0, 0.4 + p * 0.6];
        oval(c, ring, Mat::Glass, 0.8 - p * 0.4);
    }
}

// The split curtain over the door, the bar's name on it.
fn noren(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x);
    for (i, letter) in ["居", "酒", "屋"].into_iter().enumerate() {
        let n = i as f64;
        let x = 91.0 + n * 13.4;
        let edge = |from: f64, k: i32| {
            let k = f64::from(k);
            [from + sway * k * 0.8 + wave(k + n, t, 0.2), 16.0 + k * 6.0]
        };
        let mut flap = vec![x, 16.0, x + 12.8, 16.0];
        flap.extend((1..=3).flat_map(|k| edge(x + 12.8, k)));
        flap.extend((1..=3).rev().flat_map(|k| edge(x, k)));
        area(c, &flap, Mat::Navy, 0.56);
        let ink = paint(Mat::White, 0.95);
        c.text(letter, x + 2.0 + sway * 1.2, 20.0, 9.0, ink);
    }
    rect(c, [88.0, 14.6, 46.0, 1.8], Mat::Wood, 0.66);
}

// The guest on a stool, with legs to the foot rest.
fn on_stool(c: &mut Canvas, crowd: &Crowd) {
    let (x, z) = (STOOL_X, GUEST_Z);
    CAM.floor_shadow(c, x, z, 9.0, 0.3);
    let (ax, ay) = CAM.project([x, 66.0, z]);
    let (bx, by) = CAM.project([x, 84.0, z]);
    rect(c, [ax - 1.2 / z, ay, 2.4 / z, by - ay], Mat::Metal, 0.4);
    oval(c, [bx, by, 6.0 / z, 1.6 / z], Mat::Metal, 0.34);
    oval(c, [ax, ay + 1.6 / z, 7.0 / z, 2.4 / z], Mat::Red, 0.44);
    crowd.draw(c, "a");

    let s = 1.0 / z;
    let (hx, hy) = CAM.project([x + 9.0, 68.0, z]);
    let (fx, fy) = CAM.project([x + 10.0, 80.0, z]);
    line(c, &[ax, ay, hx, hy], 7.0 * s, Mat::Navy, 0.5);
    line(c, &[hx, hy, fx, fy], 5.0 * s, Mat::Navy, 0.42);
    let shoe = [fx + 1.6 * s, fy + 1.6 * s, 4.0 * s, 1.8 * s];
    oval(c, shoe, Mat::Dark, 0.34);
}

// Lanterns along the counter; the near one is large and bears the bar's letter.
fn lanterns(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("lamp");
    for (i, at) in [[190.0, 6.0, 0.8], [155.0, 19.0, 0.4]]
        .into_iter()
        .enumerate()
    {
        let (x, y) = CAM.project(at);
        let near = i == 1;
        let knock = if since < 5.0 && near {
            (since * 5.0).sin() * (5.0 - since) * 0.1
        } else {
            0.0
        };
        let swing = scene.springs.lamp[i].x * 0.1 + (scene.t * 0.9 + i as f64).sin() * 0.04;
        let r = 4.2 / at[2];
        let [u, v] = lantern(c, [x, y - 4.0], swing + knock, r, Mat::Red, "");
        if near {
            c.text("酒", u - 7.0, v - 6.0, 14.0, paint(Mat::Ink, 0.5));
        }
        let round = [u - r * 3.0, v - r * 3.0, u + r * 3.0, v + r * 4.0];
        c.glow(round, |p, q| {
            (0.34 - hypot(p - u, q - v) / (r * 3.0) * 0.34).clamp(0.0, 0.34)
        });
    }
}
