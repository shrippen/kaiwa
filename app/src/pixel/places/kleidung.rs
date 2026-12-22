//! A clothes shop in the evening: from the fitting room, past the mirror, out into the
//! lane.

mod things;

use super::props::{gust, lamp, planks, sized, wave};
use super::*;
use crate::pixel::canvas::{flat, inside};
use crate::pixel::crowd::{Arm, Facing, Joy, Skirt, Talk};
use crate::pixel::space::{DrawList, Room, Surface};

const CAM: Camera = Camera::new([186.0, 30.0], [58.0, 226.0], [-10.0, 84.0]).near(0.22);
// The shop window's left and right edge on the back wall.
const WINDOW: [f64; 2] = [78.0, 210.0];
// Eyes to soles of a figure at scale 1.
const FIGURE_HIGH: f64 = 752.0 * 0.3 - 192.0 * 0.3;
const PASS_S: f64 = 14.0;
const CABIN_S: f64 = 7.0;
const PI: f64 = std::f64::consts::PI;

pub(in crate::pixel) const KLEIDUNG: Place = Place {
    host: "verkaeufer",
    secrets: &[
        Secret::new("mirror", [146.0, 22.0, 32.0, 62.0]),
        Secret::new("hat", [180.0, 88.0, 30.0, 20.0]),
        Secret::new("doll", [91.0, 24.0, 22.0, 64.0]),
        Secret::new("tag", [3.0, 44.0, 28.0, 18.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("pass", PASS_S), Event::new("cabin", CABIN_S)],
    wind: |scene| gust(scene.t, 9.0, 3.0, 2.0) * 0.5,
    still,
    people,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([168, 94], back_wall);
    let left = c.sheet([150, 94], left_wall);
    let right = c.sheet([150, 94], shelf_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        left: Some(Surface::Sheet(&left)),
        right: Some(Surface::Sheet(&right)),
        floor: Some(planks(168.0, 60.0)),
        ceiling: Some(Surface::dots(|_, _, _| (Mat::Wood, 0.36))),
    };
    CAM.room(c, &room);
    window(c);
    Vec::new()
}

fn back_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 168.0, 94.0], Mat::Cream, 0.6);
    rect(c, [0.0, 0.0, 168.0, 14.0], Mat::Wood, 0.4);
    rect(c, [20.0, 16.0, 132.0, 68.0], Mat::Wood, 0.36);
}

fn left_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 150.0, 94.0], Mat::Cream, 0.56);
    rect(c, [0.0, 0.0, 150.0, 13.0], Mat::Wood, 0.4);
    rect(c, [0.0, 88.0, 150.0, 6.0], Mat::Wood, 0.44);
    rect(c, [0.0, 60.0, 150.0, 1.4], Mat::Cream, 0.7);
}

// Shelves of folded clothes, one colour to a board.
fn shelf_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 150.0, 94.0], Mat::Cream, 0.56);
    rect(c, [0.0, 0.0, 150.0, 13.0], Mat::Wood, 0.4);
    let colours = [Mat::Red, Mat::Orange, Mat::Yellow, Mat::Teal, Mat::Blue];
    for (r, mat) in colours.into_iter().enumerate() {
        let r = r as f64;
        rect(c, [4.0, 20.0 + r * 14.0, 146.0, 12.6], Mat::Wood, 0.3);
        rect(c, [4.0, 32.0 + r * 14.0, 146.0, 1.6], Mat::Wood, 0.66);
        for i in 0..9 {
            let i = f64::from(i);
            for q in 0..3 {
                let q = f64::from(q);
                let fold = [6.0 + i * 16.0, 29.4 - q * 3.0 + r * 14.0, 13.0, 2.6];
                rect(c, fold, mat, 0.5 + q * 0.07 + hash(i + r) * 0.06);
            }
        }
    }
}

// The lane outside: houses in the last light, the arch with its lamps.
fn window(c: &mut Canvas) {
    let [x0, x1] = WINDOW;
    rect(c, [x0, 6.0, x1 - x0, 68.0], Mat::Wood, 0.36);
    for cell in c.cells([x0 + 2.0, 8.0, x1 - 2.0, 72.0]) {
        c.recast(cell.k, Mat::Sky, ((cell.y - 2.0) / 50.0).clamp(0.0, 1.0));
    }
    for i in 0..9 {
        lane_house(c, f64::from(i));
    }
    #[rustfmt::skip]
    let road = [x0 + 2.0, 62.0, x1 - 2.0, 62.0, x1 - 2.0, 72.0, x0 + 2.0, 72.0];
    area(c, &road, Mat::Road, 0.5);
    arch(c);
    for x in [x0, 121.0, 165.0, x1 - 2.0] {
        rect(c, [x, 6.0, 2.0, 68.0], Mat::Wood, 0.4);
    }
    rect(c, [x0, 72.0, x1 - x0, 3.0], Mat::Wood, 0.66);
    rect(c, [x0, 6.0, x1 - x0, 2.0], Mat::Wood, 0.5);
}

// The `i`-th house across the lane, some of its windows lit.
fn lane_house(c: &mut Canvas, i: f64) {
    let high = 16.0 + hash(i + 3.0) * 26.0;
    let x = 80.0 + i * 14.3;
    let wide = (208.0 - x).min(14.3);
    let wall = 0.3 + hash(i) * 0.18;
    rect(c, [x, 62.0 - high, wide, high], Mat::House, wall);
    let mut r = 0.0;
    while r < high / 6.0 - 1.0 {
        for q in 0..3 {
            let q = f64::from(q);
            if hash(i * 5.0 + r * 3.0 + q) > 0.4 {
                let window = [x + 2.0 + q * 4.0, 65.0 - high + r * 6.0, 2.4, 3.0];
                rect(c, window, Mat::Win, 0.5 + hash(r + q) * 0.3);
            }
        }
        r += 1.0;
    }
}

fn arch(c: &mut Canvas) {
    rect(c, [98.0, 24.0, 3.0, 40.0], Mat::Red, 0.5);
    rect(c, [172.0, 24.0, 3.0, 40.0], Mat::Red, 0.5);
    #[rustfmt::skip]
    let beam = [
        95.0, 26.0, 104.0, 17.0, 136.5, 12.0, 169.0, 17.0, 178.0, 26.0, 170.0, 27.0, 136.5, 21.0,
        103.0, 27.0,
    ];
    area(c, &beam, Mat::Red, 0.6);
    for i in 0..9 {
        let i = f64::from(i);
        let y = 21.0 - ((i + 0.5) / 9.0 * PI).sin() * 5.0;
        oval(c, [104.0 + i * 8.1, y, 1.3, 1.3], Mat::Yellow, 0.9);
    }
}

// The turn of the customer before the mirror.
fn turn(t: f64) -> f64 {
    (t * 0.5).sin() * 0.3
}

// Whether the glass shows the pose asked for with a poke.
fn posing(scene: &Scene) -> bool {
    scene.since("mirror") < 6.0
}

// Who tries the jacket on: the customer and what the mirror shows of her.
fn trying_on(id: &'static str) -> Folk {
    Folk {
        sleeve: Some(Mat::Red),
        trousers: Some(Mat::Navy),
        ..Folk::new(id, "aoi", [0.0, 0.0])
    }
}

fn mirrored(scene: &Scene) -> Folk {
    let (t, wink) = (scene.t, posing(scene));
    let right = if wink {
        [120.0, 330.0, 96.0, 210.0]
    } else {
        [100.0, 430.0, 70.0, 470.0]
    };
    let happy = wink || t % 21.0 > 17.0;
    let folk = Folk {
        yaw: Some(turn(t)),
        look: [turn(t), 0.3],
        joy: if happy { Joy::Delighted } else { Joy::Calm },
        arms: [Arm::front([-104.0, 420.0, -60.0, 440.0]), Arm::front(right)],
        ..trying_on("glass")
    };
    sized(folk, &CAM, [152.0, 84.0, 1.06])
}

fn customer(t: f64) -> Folk {
    let roll = -turn(t) * 0.1;
    let folk = Folk {
        facing: Facing::Away,
        roll: (roll != 0.0).then_some(roll),
        arms: [
            Arm::behind([-104.0, 420.0, -60.0, 440.0]),
            Arm::behind([100.0, 430.0, 70.0, 470.0]),
        ],
        ..trying_on("cust")
    };
    sized(folk, &CAM, [145.0, 84.0, 0.74])
}

// The assistant with the next size.
fn assistant() -> Folk {
    let folk = Folk {
        yaw: Some(-0.4),
        look: [-0.7, 0.2],
        talk: Talk::Chatting,
        trousers: Some(Mat::Dark),
        arms: [
            Arm::front([-112.0, 410.0, -110.0, 330.0]),
            Arm::front([100.0, 430.0, 40.0, 440.0]),
        ],
        ..Folk::new("help", "uketsuke", [0.0, 0.0])
    };
    sized(folk, &CAM, [190.0, 84.0, 0.76])
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let mut people = vec![mirrored(scene), customer(t), assistant()];
    let passing = scene.event("pass");
    if passing >= 0.0 {
        let x = 212.0 - passing / PASS_S * 140.0;
        people.push(Folk {
            screen: Some([x, 71.0, 34.0 / FIGURE_HIGH]),
            yaw: Some(-0.6),
            stride: (t * 4.0).sin() * 0.7,
            skirt: Skirt::Of(Mat::Navy),
            ..Folk::new("p1", "misaki", [0.0, 1.0])
        });
    }
    people
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    // Passers-by, behind the glass.
    if scene.event("pass") >= 0.0 {
        c.through(inside([80.0, 8.0, 208.0, 72.0]), |c| {
            crowd.draw(c, "p1");
        });
    }

    let mut list = DrawList::default();
    list.add(0.94, move |c| things::doll(c, scene));
    things::rail(&mut list, scene);
    list.add(0.5, move |c| things::price_tag(c, scene));
    list.add(0.9, move |c| things::mirror(c, crowd));
    list.add(0.74, move |c| {
        CAM.floor_shadow(c, 145.0, 0.74, 13.0, 0.3);
        crowd.draw(c, "cust");
    });
    list.add(0.76, move |c| next_size(c, scene, crowd));
    list.add(0.5, move |c| things::table(c, scene));
    list.paint(c);

    ceiling_lamps(c, scene);
    curtain(c, scene);
}

// The assistant holds up a yellow shirt.
fn next_size(c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
    CAM.floor_shadow(c, 190.0, 0.76, 12.0, 0.3);
    let Some(placed) = crowd.draw(c, "help") else {
        return;
    };
    let q = placed.k * 0.3;
    let hand = [placed.x - 112.0 * q, placed.y - 424.0 * q];
    let shirt = things::Gown {
        mat: Mat::Yellow,
        light: 0.56,
        size: [12.0, 24.0],
        swing: scene.springs.cloth.x + (scene.t * 1.1).sin() * 0.3,
        cut: things::Cut::Shirt,
    };
    c.placed([0.0, 0.0], hand, 1.2, |c| shirt.draw(c));
}

fn ceiling_lamps(c: &mut Canvas, scene: &Scene) {
    for (i, x) in [112.0, 160.0].into_iter().enumerate() {
        let (cx, _) = CAM.project([x, 0.0, 0.8]);
        let swing = scene.springs.lamp[i].x * 0.04;
        let [u, v] = lamp(c, [cx, -6.0], swing, 11.0, Mat::Yellow);
        c.glow([u - 34.0, v, u + 34.0, v + 90.0], |p, q| {
            let beside = (p - u).abs() / (12.0 + (q - v) * 0.5) * 0.2;
            (0.24 - beside - (q - v) / 90.0 * 0.2).clamp(0.0, 0.24)
        });
    }
}

// Our fitting room's curtain frames the right edge; now and then it is drawn further.
fn curtain(c: &mut Canvas, scene: &Scene) {
    let (t, sway) = (scene.t, scene.springs.cloth.x);
    let since = scene.event("cabin");
    let pull = if since < 0.0 {
        0.0
    } else {
        (since / CABIN_S * PI).sin() * 5.0
    };
    let mut cloth = vec![240.0, -2.0, 227.0 + pull, -2.0];
    for i in 1..=10 {
        let i = f64::from(i);
        let edge = 226.0 + pull * (1.0 - i * 0.06) + (i * 0.5).sin() * 1.2 - sway.abs() * i * 0.5;
        cloth.extend([edge + wave(i, t * 0.4, 0.3), i * 12.4]);
    }
    cloth.extend([240.0, 124.0]);
    let folds = |x: f64, _| 0.5 + (x * 1.05 + (t * 0.5).sin() * 0.3).sin() * 0.16;
    c.fill(&[cloth], paint(Mat::Purple, folds), &flat);

    rect(c, [214.0, 1.4, 26.0, 1.8], Mat::Metal, 0.7);
    for i in 0..3 {
        let ring = [229.0 + pull + f64::from(i) * 4.0, 2.4, 1.6, 2.0];
        oval(c, ring, Mat::Yellow, 0.7);
    }
}
