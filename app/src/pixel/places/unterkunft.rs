//! A room at an inn in the evening: the open screen to the garden with its pond, the
//! guest at his meal, the maid who serves it, a raccoon dog and paper doors.

mod things;

use super::props::{bowl, gust, lantern, steam};
use super::*;
use crate::pixel::canvas::flat;
use crate::pixel::crowd::{Arm, Stance};
use crate::pixel::math::hypot;
use crate::pixel::space::{Cuboid, DrawList, Room, Surface};

// Looked at from the side, from where one kneels.
const CAM: Camera = Camera::new([146.0, 50.0], [62.0, 190.0], [6.0, 76.0])
    .center([196.0, 50.0])
    .eye(32.0);
const PI: f64 = std::f64::consts::PI;

pub(in crate::pixel) const UNTERKUNFT: Place = Place {
    host: "ogawa",
    secrets: &[
        Secret::new("koi", [148.0, 58.0, 48.0, 14.0]),
        Secret::new("tanuki", [108.0, 66.0, 28.0, 40.0]),
        Secret::new("scroll", [212.0, 14.0, 22.0, 34.0]),
        Secret::new("bamboo", [136.0, 44.0, 26.0, 22.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    wind: |scene| gust(scene.t, 9.0, 5.0, 3.0),
    still,
    people,
    tick,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([128, 70], garden_wall);
    let right = c.sheet([100, 70], paper_doors);
    let gold = c.sheet([120, 70], gold_screen);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::Sheet(&gold)),
        floor: Some(CAM.tatami(128.0, 9.0)),
        ceiling: Some(Surface::dots(|u, v, _| {
            let beam = if (u * 9.0) % 1.0 < 0.07 { 0.16 } else { 0.0 };
            let joint = if (v * 6.0) % 1.0 < 0.06 { 0.12 } else { 0.0 };
            (Mat::Wood, 0.5 - beam - joint)
        })),
    };
    CAM.room(c, &room);
    if c.light().night {
        c.glow([100.0, 0.0, 240.0, 120.0], |x, y| {
            (0.62 - hypot(x - 216.0, (y - 60.0) * 0.8) / 110.0).clamp(0.0, 1.0)
        });
    }
    Vec::new()
}

// The screen is open: hills, the pond, a stone lantern and the old pine.
fn garden_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 128.0, 70.0], Mat::Cream, 0.62);
    rect(c, [0.0, 5.0, 128.0, 2.4], Mat::Wood, 0.4);
    let dusk = |_, y: f64| (y - 8.0) / 46.0;
    rect(c, [22.0, 8.0, 66.0, 58.0], Mat::Sky, dusk);
    garden(c);
    pond(c);
    pine(c);

    // The frame of the opening and the alcove beside it.
    rect(c, [20.0, 0.0, 2.6, 70.0], Mat::Wood, 0.4);
    rect(c, [88.0, 0.0, 2.6, 70.0], Mat::Wood, 0.4);
    rect(c, [22.0, 65.0, 66.0, 5.0], Mat::Wood, 0.66);
    rect(c, [92.0, 7.0, 34.0, 63.0], Mat::Wall, 0.44);
    rect(c, [92.0, 7.0, 34.0, 2.0], Mat::Wood, 0.3);
    rect(c, [92.0, 62.0, 34.0, 8.0], Mat::Wood, 0.46);
    rect(c, [92.0, 61.0, 34.0, 1.6], Mat::Wood, 0.7);
}

// Hills, hedge and lawn.
fn garden(c: &mut Canvas) {
    #[rustfmt::skip]
    let hills = [
        22.0, 44.0, 34.0, 30.0, 48.0, 24.0, 62.0, 33.0, 76.0, 28.0, 88.0, 38.0, 88.0, 48.0,
        22.0, 48.0,
    ];
    area(c, &hills, Mat::House, 0.4);
    for i in 0..9 {
        let i = f64::from(i);
        let bush = [
            24.0 + i * 8.0,
            46.0 + hash(i) * 3.0,
            6.0,
            5.0 + hash(i + 3.0) * 3.0,
        ];
        oval(c, bush, Mat::Leaf, 0.26 + hash(i + 5.0) * 0.16);
    }
    let grass = |x: f64, y: f64| 0.38 + hash((x / 2.0).floor() + (y / 2.0).floor() * 40.0) * 0.12;
    rect(c, [22.0, 47.0, 66.0, 19.0], Mat::Leaf, grass);
}

fn pond(c: &mut Canvas) {
    oval(c, [58.0, 58.0, 25.0, 6.0], Mat::Metal, 0.5);
    oval(c, [58.0, 58.0, 23.0, 4.8], Mat::Blue, 0.46);
    rect(c, [76.0, 44.0, 4.0, 10.0], Mat::Metal, 0.5);
    #[rustfmt::skip]
    let cap = [72.0, 39.0, 84.0, 39.0, 81.0, 34.0, 75.0, 34.0];
    area(c, &cap, Mat::Metal, 0.56);
    rect(c, [74.0, 39.0, 8.0, 5.0], Mat::Metal, 0.44);
    rect(c, [76.0, 40.0, 4.0, 3.4], Mat::Win, 0.9);
}

fn pine(c: &mut Canvas) {
    #[rustfmt::skip]
    let trunk = [40.0, 50.0, 42.0, 38.0, 37.0, 28.0, 44.0, 20.0];
    line(c, &trunk, 2.2, Mat::Wood, 0.36);
    for [x, y, r] in [[44.0, 18.0, 10.0], [33.0, 28.0, 8.0], [48.0, 32.0, 7.0]] {
        oval(c, [x, y, r, 3.2], Mat::Leaf, 0.3);
        oval(c, [x - 1.0, y - 1.5, r * 0.7, 1.9], Mat::Leaf, 0.46);
    }
}

// Paper doors with the light of the next room behind them.
fn paper_doors(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 100.0, 70.0], Mat::Cream, 0.62);
    for i in 0..4 {
        let i = f64::from(i);
        let x = 1.0 + i * 25.0;
        rect(c, [x, 7.0, 24.0, 63.0], Mat::Wood, 0.42);
        for r in 0..5 {
            for column in 0..2 {
                let pane = [
                    x + 1.4 + f64::from(column) * 11.0,
                    8.6 + f64::from(r) * 11.0,
                    10.0,
                    10.0,
                ];
                rect(c, pane, Mat::Lit, 0.9 - i * 0.03);
            }
        }
        rect(c, [x + 1.4, 64.0, 21.0, 5.0], Mat::Wood, 0.5);
    }
    rect(c, [0.0, 5.0, 100.0, 2.4], Mat::Wood, 0.4);
}

// A folding screen painted gold: moon, grasses, geese.
fn gold_screen(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 120.0, 70.0], Mat::Cream, 0.56);
    rect(c, [0.0, 5.0, 120.0, 2.4], Mat::Wood, 0.36);
    for i in 0..4 {
        let x = 1.0 + f64::from(i) * 30.0;
        rect(c, [x, 7.4, 29.0, 62.6], Mat::Dark, 0.3);
        let shade = |_, v: f64| 0.7 - v * 0.002;
        rect(c, [x + 1.0, 8.6, 27.0, 60.0], Mat::Cream, shade);
        let pull = if i % 2 != 0 { 4.0 } else { 25.0 };
        oval(c, [x + pull, 42.0, 1.5, 1.5], Mat::Dark, 0.3);
    }
    oval(c, [46.0, 26.0, 11.0, 11.0], Mat::Yellow, 0.8);
    for i in 0..26 {
        grass(c, f64::from(i));
    }
    #[rustfmt::skip]
    let rocks = [2.0, 69.0, 20.0, 58.0, 48.0, 64.0, 80.0, 56.0, 118.0, 66.0, 118.0, 69.0];
    area(c, &rocks, Mat::Leaf, 0.3);
    for [x, y] in [[66.0, 20.0], [74.0, 16.0], [82.0, 21.0], [92.0, 15.0]] {
        let goose = [x - 3.4, y - 1.6, x, y, x + 3.4, y - 1.6];
        line(c, &goose, 0.9, Mat::Dark, 0.3);
    }
}

// The `i`-th blade with its ear.
fn grass(c: &mut Canvas, i: f64) {
    let x = 4.0 + i * 4.4;
    let high = 16.0 + hash(i) * 26.0;
    let lean = hash(i + 5.0) * 10.0 - 2.0;
    let top = 68.0 - high;
    let blade = [x, 68.0, x + lean * 0.4, 68.0 - high * 0.6, x + lean, top];
    line(c, &blade, 0.8, Mat::Leaf, 0.3);
    let ear = [
        x + lean,
        top,
        x + lean + 2.4,
        top - 5.0,
        x + lean + 5.0,
        top - 3.0,
    ];
    line(c, &ear, 1.6, Mat::Wood, 0.62);
}

// What the bamboo does at this moment.
struct Bamboo {
    // Its tilt.
    tilt: f64,
    // Seconds into its cycle.
    cycle: f64,
    // Seconds since it knocked on the stone; long if not just now.
    knock: f64,
}

impl Bamboo {
    fn at(scene: &Scene) -> Self {
        let since = scene.since("bamboo");
        let cycle = if since < 8.0 {
            since % 2.0
        } else {
            scene.t % 34.0
        };
        let tilt = if cycle < 0.3 {
            -0.55 + cycle * 3.4
        } else if cycle < 0.9 {
            0.47 - (cycle - 0.3) * 1.7
        } else {
            -0.55
        };
        let knock = if cycle > 0.85 && cycle < 2.6 {
            cycle - 0.85
        } else {
            9.0
        };
        Self { tilt, cycle, knock }
    }

    // How far the fish swim on in a step; a knock startles them.
    fn startle(&self) -> f64 {
        let speed = if self.knock < 1.8 { 2.4 } else { 1.0 };
        speed * 0.02
    }
}

// Where the fish are on their round: twice a step, once for each shoal.
fn swum(scene: &Scene) -> f64 {
    // One step's way of both shoals before the first step.
    const AT_REST: f64 = 0.04;
    if scene.own[0] == 0.0 {
        AT_REST
    } else {
        scene.own[0]
    }
}

fn tick(scene: &mut Scene, _: f64) {
    let step = Bamboo::at(scene).startle();
    let mut way = swum(scene);
    way += step;
    way += step;
    scene.own[0] = way;
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let lift = (t * 0.7).sin().max(0.0) * 90.0;
    let serve = (t * 0.6).sin() * 0.5 + 0.5;
    vec![
        Folk {
            stance: Stance::Sitting(66.0),
            look: [0.2, 0.4],
            arms: [
                Arm::front([-104.0, 440.0, -40.0, 440.0]),
                Arm::front([104.0, 440.0, 40.0, 440.0 - lift]),
            ],
            sleeve: Some(Mat::Blue),
            ..Folk::new("guest", "kimura", [126.0, 0.76])
        },
        Folk {
            stance: Stance::Sitting(64.0),
            look: [-0.7, 0.3],
            yaw: Some(-0.3),
            arms: [
                Arm::front([-130.0, 400.0, -150.0, 420.0 + serve * 16.0]),
                Arm::default(),
            ],
            roll: (serve != 0.0).then_some(-0.05 * serve),
            ..Folk::new("maid", "nakajima", [162.0, 0.58])
        },
    ]
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    CAM.wall(c, 1.0, |c| back_wall(c, scene));
    let mut list = DrawList::default();
    list.add(0.92, move |c| {
        let (x, y) = CAM.project([100.0, 10.0, 0.92]);
        let swing = scene.springs.lamp[0].x * 0.4 + scene.springs.sign.x * 0.06;
        lantern(c, [x, y], swing, 5.0, Mat::Red, "");
    });
    list.add(0.76, move |c| {
        CAM.floor_shadow(c, 128.0, 0.74, 12.0, 0.2);
        crowd.draw(c, "guest");
    });
    list.add(0.62, move |c| low_table(c, scene));
    list.add(0.58, move |c| {
        CAM.floor_shadow(c, 160.0, 0.58, 12.0, 0.24);
        crowd.draw(c, "maid");
        tray(c, scene);
    });
    list.add(0.6, floor_lamp);
    list.add(0.47, move |c| {
        CAM.floor_shadow(c, 111.0, 0.47, 9.0, 0.26);
        let stone = Cuboid::new([104.0, 118.0], [73.4, 76.0], [0.43, 0.52], Mat::Wood, 0.4);
        CAM.cuboid(c, &stone.edged());
        CAM.stand(c, [218.0, 98.0], [111.0, 73.8, 0.47], 0.46, |c| {
            things::tanuki(c, scene);
        });
    });
    list.paint(c);
    leaves(c, scene, Mat::Purple, 5);
}

// The bamboo, fireflies and koi out in the garden; the scroll in the alcove.
fn back_wall(c: &mut Canvas, scene: &Scene) {
    let bamboo = Bamboo::at(scene);
    let way = swum(scene);
    // The first shoal is one step's way behind the second.
    let behind = way - bamboo.startle();
    c.placed([106.0, 64.0], [97.0, 52.0], 0.9, |c| {
        things::bamboo(c, scene, &bamboo);
        things::rings(c, scene, &bamboo);
        things::jumping_koi(c, scene, behind);
    });
    fireflies(c, scene.t);
    things::koi(c, scene, way);
    c.placed([182.0, 16.0], [171.0, 14.0], 0.84, |c| {
        things::scroll(c, scene)
    });
    vase(c, scene.springs.cloth.x);
}

fn fireflies(c: &mut Canvas, t: f64) {
    for i in 0..6 {
        let n = f64::from(i);
        let x = 86.0 + (hash(n) * 60.0 + t * 1.6 + (t * 0.8 + n).sin() * 5.0) % 60.0;
        let y = 40.0 + hash(n + 4.0) * 22.0 + (t * 1.3 + n * 2.0).sin() * 3.0;
        if (t * 2.0 + n * 1.7).sin() > 0.0 && c.light().night {
            point(c, x, y, Mat::Yellow, 1.0);
        }
    }
}

// A vase with two flowers that nod.
fn vase(c: &mut Canvas, sway: f64) {
    #[rustfmt::skip]
    let body = [166.0, 67.0, 174.0, 67.0, 175.0, 61.0, 172.0, 57.0, 168.0, 57.0, 165.0, 61.0];
    c.fill(&[body], paint(Mat::Blue, 0.5), &flat);
    for s in [-1.0, 1.0] {
        let tip = 170.0 + s * 6.0 + sway * 2.0;
        let stem = [170.0, 57.0, 170.0 + s * 2.0 + sway, 50.0, tip, 47.0];
        line(c, &stem, 0.7, Mat::Leaf, 0.4);
        oval(c, [tip, 46.6, 2.2, 1.9], Mat::Purple, 0.7);
    }
}

// The guest's table: teapot, cups and sweets.
fn low_table(c: &mut Canvas, scene: &Scene) {
    let (t, w) = (scene.t, scene.wind);
    CAM.floor_shadow(c, 128.0, 0.6, 24.0, 0.24);
    let top = Cuboid::new([108.0, 148.0], [67.0, 69.0], [0.54, 0.7], Mat::Wood, 0.42);
    CAM.cuboid(c, &top.edged());
    for x in [110.0, 146.0] {
        let (ax, ay) = CAM.project([x, 69.0, 0.55]);
        let (bx, by) = CAM.project([x, 76.0, 0.55]);
        line(c, &[ax, ay, bx, by], 2.4, Mat::Wood, 0.3);
    }
    teapot(c);
    for x in [131.0, 139.0] {
        let (u, v) = CAM.project([x, 67.0, 0.6]);
        bowl(c, [u, v], 0.9, Mat::Teal, Mat::Green);
        steam(c, t + x, [u, v - 4.0], w, 2);
    }
    let (u, v) = CAM.project([139.0, 67.0, 0.55]);
    oval(c, [u, v - 0.6, 5.0, 1.4], Mat::Red, 0.4);
    for (i, sweet) in [Mat::Purple, Mat::White, Mat::Green]
        .into_iter()
        .enumerate()
    {
        let ball = [u - 3.0 + i as f64 * 3.0, v - 2.2, 1.6, 1.5];
        oval(c, ball, sweet, 0.7);
    }
}

fn teapot(c: &mut Canvas) {
    let (x, y) = CAM.project([121.0, 67.0, 0.62]);
    oval(c, [x, y - 4.0, 6.0, 4.6], Mat::Dark, 0.34);
    line(
        c,
        &[x + 5.0, y - 4.0, x + 9.0, y - 7.0],
        1.6,
        Mat::Dark,
        0.34,
    );
    let handle = [x - 5.0, y - 7.0, x, y - 12.0, x + 5.0, y - 7.0];
    line(c, &handle, 0.9, Mat::Wood, 0.6);
    oval(c, [x, y - 8.4, 1.4, 1.0], Mat::Metal, 0.6);
}

// The tray the maid sets down.
fn tray(c: &mut Canvas, scene: &Scene) {
    let p = (scene.t * 0.6).sin() * 0.5 + 0.5;
    let (x, y) = CAM.project([148.6, 65.0, 0.58]);
    rect(c, [x - 7.0, y - 1.0 + p * 1.6, 14.0, 1.8], Mat::Red, 0.4);
    bowl(c, [x, y - 1.0 + p * 1.6], 0.8, Mat::Navy, Mat::White);
}

fn floor_lamp(c: &mut Canvas) {
    let (x, y) = CAM.project([84.0, 76.0, 0.6]);
    let k = 1.0 / 0.6;
    CAM.floor_shadow(c, 84.0, 0.6, 9.0, 0.26);
    rect(
        c,
        [x - 6.0 * k, y - 22.0 * k, 12.0 * k, 22.0 * k],
        Mat::Wood,
        0.34,
    );
    rect(
        c,
        [x - 5.0 * k, y - 21.0 * k, 10.0 * k, 18.0 * k],
        Mat::Lit,
        0.9,
    );
    rect(
        c,
        [x - 5.0 * k, y - 12.6 * k, 10.0 * k, 0.8],
        Mat::Wood,
        0.4,
    );
    rect(c, [x - 0.4, y - 21.0 * k, 0.9, 18.0 * k], Mat::Wood, 0.4);
    if c.light().night || c.light().dim > 0.0 {
        c.glow([x - 60.0, y - 80.0, x + 60.0, 120.0], |a, b| {
            (0.8 - hypot(a - x, b - y + 20.0) / 58.0).clamp(0.0, 0.7)
        });
    }
}
