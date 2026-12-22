//! A family restaurant in the evening: booths along the big window, seen from the aisle,
//! the drinks bar at the end wall and a robot that brings the food.

mod things;

use super::props::{bowl, lamp, seat_scale, seated, steam};
use super::*;
use crate::pixel::crowd::{Joy, Talk};
use crate::pixel::math::hypot;
use crate::pixel::space::{Cuboid, DrawList, Room, Surface};

const CAM: Camera = Camera::new([120.0, 34.0], [-76.0, 214.0], [-14.0, 84.0])
    .near(0.1)
    .turned(0.24)
    .center([154.0, 34.0]);
const ROBOT_S: f64 = 12.0;
// A booth along the window: its aisle end, its window end, the guests between.
const NEAR_END: f64 = 0.73;
const FAR_END: f64 = 0.97;
const SEATED: f64 = 0.85;
// Where the booths stand.
const BOOTHS: [f64; 3] = [-8.0, 60.0, 128.0];
// The guests' size: their eye height above the floor.
const GUEST_EYES: f64 = 48.0;
const DRINKS: [Mat; 4] = [Mat::Red, Mat::Green, Mat::Orange, Mat::Purple];
const PI: f64 = std::f64::consts::PI;

pub(in crate::pixel) const RESTAURANT: Place = Place {
    host: "kellnerin",
    secrets: &[
        Secret::new("robot", [166.0, 58.0, 26.0, 60.0]),
        Secret::new("flag", [26.0, 54.0, 22.0, 16.0]),
        Secret::new("bell", [118.0, 58.0, 14.0, 12.0]),
        Secret::new("jug", [174.0, 28.0, 34.0, 34.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("pour", 4.0), Event::new("robot", ROBOT_S)],
    wind,
    still,
    people,
    tick,
    live,
    ..PLAIN
};

fn wind(scene: &Scene) -> f64 {
    let t = scene.t;
    let p = t % 10.0;
    if p > 5.0 && p < 6.4 {
        ((p - 5.0) / 1.4 * PI).sin()
    } else {
        0.05 * t.sin()
    }
}

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([290, 98], window_wall);
    let right = c.sheet([110, 98], menu_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::dots(|_, _, _| (Mat::Wood, 0.4))),
        floor: Some(Surface::dots(|u, v, _| {
            let (x, d) = (u * 290.0, v * 153.0);
            let odd = ((x / 13.0).floor() + (d / 13.0).floor()) % 2.0 != 0.0;
            (Mat::Red, if odd { 0.4 } else { 0.34 })
        })),
        ceiling: Some(Surface::dots(|_, _, _| (Mat::Wood, 0.4))),
    };
    CAM.room(c, &room);
    evening(c);
    Vec::new()
}

// Dimmed a little; at night every booth has its pool of light.
fn evening(c: &mut Canvas) {
    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 0.0, 240.0, 120.0], dim * 0.35, |c, k, _, _| {
            c.is(k, Mat::Sky) || c.is(k, Mat::Win)
        });
    }
    if !c.light().night {
        return;
    }
    for x in BOOTHS {
        let (cx, cy) = CAM.project([x, 58.0, 0.86]);
        let k = 1.0 / CAM.depth(x, 0.86);
        c.glow([cx - 50.0 * k, 6.0, cx + 50.0 * k, 120.0], |a, b| {
            (0.95 - hypot((a - cx) * 0.9, b - cy) / (40.0 * k)).clamp(0.0, 0.85)
        });
    }
}

// The big window on the town with its tower, panelling below.
fn window_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 290.0, 98.0], Mat::Wood, 0.56);
    rect(c, [0.0, 0.0, 290.0, 12.0], Mat::Wood, 0.4);
    rect(c, [4.0, 10.0, 256.0, 58.0], Mat::Dark, 0.34);
    let dusk = |_, y: f64| ((y - 8.0) / 56.0).clamp(0.0, 1.0);
    rect(c, [6.0, 12.0, 252.0, 54.0], Mat::Sky, dusk);
    for i in 0..23 {
        tower_block(c, f64::from(i));
    }
    #[rustfmt::skip]
    let tower = [150.0, 66.0, 153.0, 30.0, 154.0, 18.0, 155.0, 30.0, 158.0, 66.0];
    area(c, &tower, Mat::Red, 0.5);
    rect(c, [151.6, 44.0, 4.8, 1.4], Mat::White, 0.8);
    for i in 0..30 {
        let i = f64::from(i);
        let y = 66.0 - hash(i + 2.0) * 2.0;
        let bush = [8.0 + i * 8.6, y, 5.0, 4.0 + hash(i) * 3.0];
        oval(c, bush, Mat::Leaf, 0.24 + hash(i + 4.0) * 0.14);
    }
    for x in [4.0, 34.0, 102.0, 170.0, 258.0] {
        rect(c, [x, 10.0, 2.6, 58.0], Mat::Wood, 0.4);
    }
    rect(c, [2.0, 66.0, 260.0, 4.0], Mat::Wood, 0.74);
    for i in 0..29 {
        let board = [f64::from(i) * 10.0, 72.0, 9.0, 24.0];
        rect(c, board, Mat::Wood, 0.46);
    }
    rect(c, [0.0, 95.0, 290.0, 3.0], Mat::Dark, 0.4);
}

// The `i`-th house of the town, some of its windows lit.
fn tower_block(c: &mut Canvas, i: f64) {
    let high = 14.0 + hash(i + 5.0) * 30.0;
    let x = 6.0 + i * 11.0;
    let wall = 0.26 + hash(i) * 0.16;
    rect(c, [x, 66.0 - high, 10.4, high], Mat::House, wall);
    let mut r = 0.0;
    while r < high / 5.0 - 1.0 {
        for q in 0..3 {
            let q = f64::from(q);
            if hash(i * 7.0 + r * 3.0 + q) > 0.45 {
                let window = [x + 1.4 + q * 3.0, 68.0 - high + r * 5.0, 1.8, 2.6];
                rect(c, window, Mat::Win, 0.5 + hash(r + q) * 0.4);
            }
        }
        r += 1.0;
    }
}

// Pictures of the dishes.
fn menu_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 110.0, 98.0], Mat::Cream, 0.56);
    rect(c, [0.0, 70.0, 110.0, 28.0], Mat::Wood, 0.46);
    rect(c, [0.0, 69.0, 110.0, 1.8], Mat::Wood, 0.74);
    let posters = [
        (Mat::Orange, Mat::Red),
        (Mat::Red, Mat::Yellow),
        (Mat::Teal, Mat::Orange),
        (Mat::Yellow, Mat::Green),
    ];
    for (i, (paper, food)) in posters.into_iter().enumerate() {
        let x = 4.0 + i as f64 * 24.0;
        rect(c, [x - 1.0, 15.0, 20.0, 26.0], Mat::Wood, 0.4);
        rect(c, [x, 16.0, 18.0, 24.0], paper, 0.56);
        oval(c, [x + 9.0, 26.0, 6.4, 5.0], Mat::White, 0.94);
        oval(c, [x + 9.0, 25.0, 4.6, 3.2], food, 0.62);
        rect(c, [x + 3.0, 34.0, 12.0, 1.4], Mat::White, 0.95);
        rect(c, [x + 3.0, 37.0, 8.0, 1.2], Mat::White, 0.95);
    }
}

// The tray of the robot sways as it starts and stops.
fn tick(scene: &mut Scene, dt: f64) {
    let p = scene.t % 18.0;
    let pull = if p < 3.4 {
        if p > 2.0 { 2.4 } else { 0.0 }
    } else if p > 12.0 && p < 15.6 {
        -2.2
    } else {
        0.0
    };
    scene.springs.own[0].to(pull, dt, 46.0, 3.0);
}

// A guest's place on one side of a booth, `side` -1 left or 1 right.
fn guest(id: &'static str, who: &'static str, x: f64, side: f64) -> Folk {
    let k = seat_scale(GUEST_EYES, CAM.depth(x + side * 19.0, SEATED));
    let at = [x + side * 18.6, SEATED];
    let folk = Folk {
        yaw: Some(-side * 0.45),
        look: [-side * 0.7, 0.1],
        trousers: Some(Mat::Navy),
        ..Folk::new(id, who, at)
    };
    seated(folk, CAM.project([at[0], 69.0, at[1]]), k)
}

fn people(scene: &Scene) -> Vec<Folk> {
    let [a, b, c] = BOOTHS;
    let happy = if scene.t % 19.0 > 15.0 {
        Joy::Delighted
    } else {
        Joy::Calm
    };
    vec![
        guest("a-1", "yamada-yui", a, -1.0),
        guest("a1", "takeda", a, 1.0),
        Folk {
            talk: Talk::Chatting,
            ..guest("b-1", "aoi", b, -1.0)
        },
        Folk {
            joy: happy,
            ..guest("b1", "kenta", b, 1.0)
        },
        guest("c-1", "sato-ken", c, -1.0),
        Folk {
            talk: Talk::Chatting,
            ..guest("c1", "misaki", c, 1.0)
        },
    ]
}

// One booth: who sits in it, what stands on its table.
#[derive(Clone, Copy)]
struct Booth {
    x: f64,
    guests: [&'static str; 2],
    food: fn(&mut Canvas, &Scene, Table),
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    let mut list = DrawList::default();
    let [a, b, d] = BOOTHS;
    for booth in [
        Booth {
            x: a,
            guests: ["a-1", "a1"],
            food: things::rice,
        },
        Booth {
            x: b,
            guests: ["b-1", "b1"],
            food: things::kids_meal,
        },
        Booth {
            x: d,
            guests: ["c-1", "c1"],
            food: things::hot_dishes,
        },
    ] {
        booth_at(&mut list, scene, crowd, booth);
    }
    list.add(CAM.depth(192.0, 0.8), move |c| drinks_bar(c, scene));
    robot_round(&mut list, scene);
    list.paint(c);
    hanging_lamps(c, scene);
}

fn booth_at<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd, booth: Booth) {
    let x = booth.x;
    for (side, id) in [-1.0, 1.0].into_iter().zip(booth.guests) {
        list.add(CAM.depth(x + side * 26.0, FAR_END), move |c| {
            sofa(c, x, side);
        });
        list.add(CAM.depth(x + side * 18.0, SEATED), move |c| {
            crowd.draw(c, id);
            arm(c, x, side);
        });
    }
    list.add(CAM.depth(x, NEAR_END + 0.04), move |c| {
        table(c, x);
        (booth.food)(c, scene, Table { x });
    });
}

// Back and seat of one side.
fn sofa(c: &mut Canvas, x: f64, side: f64) {
    let across = |from: f64, to: f64| {
        let (a, b) = (x + side * from, x + side * to);
        [a.min(b), a.max(b)]
    };
    let back = across(30.0, 25.0);
    let depth = [NEAR_END, FAR_END];
    CAM.cuboid(c, &Cuboid::new(back, [47.0, 84.0], depth, Mat::Red, 0.5));
    let seat = across(13.0, 27.0);
    CAM.cuboid(c, &Cuboid::new(seat, [69.0, 84.0], depth, Mat::Red, 0.46));

    let (ax, ay) = CAM.project([back[0] - 0.4, 46.4, NEAR_END]);
    let (bx, by) = CAM.project([back[1] + 0.4, 48.6, NEAR_END]);
    rect(c, [ax, ay, bx - ax, by - ay], Mat::Red, 0.72);
}

// The arm that reaches the table.
fn arm(c: &mut Canvas, x: f64, side: f64) {
    let (gx, gy) = CAM.project([x + side * 18.6, 69.0, SEATED]);
    let (hx, hy) = CAM.project([x + side * 11.0, 71.0, SEATED - 0.02]);
    let z = 1.0 / CAM.depth(x, SEATED);
    let upper = [gx, gy - z, hx, hy - 2.0 * z];
    line(c, &upper, 7.0 * z, Mat::Navy, 0.5);
    let lower = [hx, hy - 2.0 * z, hx, hy + 12.0 * z];
    line(c, &lower, 5.0 * z, Mat::Navy, 0.42);
}

fn table(c: &mut Canvas, x: f64) {
    CAM.floor_shadow(c, x, SEATED, 20.0, 0.2);
    let (ax, ay) = CAM.project([x, 60.0, SEATED]);
    let (bx, by) = CAM.project([x, 84.0, SEATED]);
    let thick = 3.0 / CAM.depth(x, SEATED);
    line(c, &[ax, ay, bx, by], thick, Mat::Metal, 0.5);
    oval(c, [bx, by, 7.0, 1.8], Mat::Metal, 0.4);
    let top = Cuboid::new(
        [x - 13.0, x + 13.0],
        [60.0, 62.4],
        [NEAR_END + 0.02, FAR_END - 0.01],
        Mat::Cream,
        0.7,
    );
    CAM.cuboid(c, &top.edged());
}

// The table of a booth, for what stands on it.
#[derive(Clone, Copy)]
struct Table {
    x: f64,
}

impl Table {
    // `a` across from the middle, `z` deep.
    fn at(self, a: f64, z: f64) -> [f64; 2] {
        let (x, y) = CAM.project([self.x + a, 60.0, z]);
        [x, y]
    }

    // How large things on it are.
    fn size(self) -> f64 {
        1.0 / CAM.depth(self.x, SEATED)
    }
}

fn drinks_bar(c: &mut Canvas, scene: &Scene) {
    let bar = Cuboid::new([176.0, 212.0], [56.0, 84.0], [0.72, 0.97], Mat::Teal, 0.46);
    CAM.cuboid(c, &bar.top(Mat::White).edged());
    let (x, y) = CAM.project([192.0, 56.0, 0.84]);
    let k = 1.0 / CAM.depth(192.0, 0.84);
    c.placed([0.0, 0.0], [x, y], k * 0.86, |c| {
        things::dispenser(c, scene)
    });
    for i in 0..4 {
        let (u, v) = CAM.project([180.0 + f64::from(i) * 3.4, 56.0, 0.75]);
        let glass = [u - 1.6 * k, v - 4.0 * k, 3.0 * k, 4.0 * k];
        rect(c, glass, Mat::Glass, 0.86);
    }
}

// The robot rolls down the aisle and back.
fn robot_round<'a>(list: &mut DrawList<'a>, scene: &'a Scene) {
    let since = scene.event("robot");
    let gone = if since < 0.0 {
        0.0
    } else {
        (since / ROBOT_S * PI).sin() * 46.0
    };
    let (x, z) = (168.0 - gone, 0.6);
    list.add(CAM.depth(x, z), move |c| {
        CAM.floor_shadow(c, x, z, 9.0, 0.3);
        CAM.stand(c, [207.0, 112.0], [x, 84.0, z], 0.62, |c| {
            things::robot(c, scene);
        });
    });
}

fn hanging_lamps(c: &mut Canvas, scene: &Scene) {
    for (i, x) in BOOTHS.into_iter().enumerate() {
        let (cx, _) = CAM.project([x, 0.0, 0.85]);
        let k = 1.0 / CAM.depth(x, 0.85);
        let swing = scene.springs.lamp[i % 2].x * 0.04;
        c.placed([0.0, 0.0], [cx, 0.0], k * 0.8, |c| {
            let [u, v] = lamp(c, [0.0, -4.0], swing, 14.0, Mat::Orange);
            if !c.light().night {
                return;
            }
            c.glow([u - 24.0, v, u + 24.0, v + 44.0], |p, q| {
                let inside = (p - u).abs() < (q - v) * 0.5 + 6.0;
                if inside { 0.16 } else { 0.0 }
            });
        });
    }
}
