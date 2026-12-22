//! A corner in the old quarter: a bath house, the lane up to the shrine with a van in it,
//! a sweet shop open to the street, a post box, a mirror and the traffic light.

mod things;

use super::props::{gust, wave};
use super::*;
use crate::pixel::canvas::{flat, on_sky};
use crate::pixel::crowd::{Facing, Joy, Placed, Skirt};
use crate::pixel::math::hypot;
use crate::pixel::space::{DrawList, Wall};

// Units of a tenth of a metre, the ground at 0; seen from a little above the street.
const CAM: Camera = Camera::new([0.0, -16.0], [-28.0, 22.0], [-80.0, 0.0])
    .focal(190.0)
    .center([112.0, 74.0]);
// How long the child and the van are on their way.
const CHILD_S: f64 = 15.0;
const VAN_S: f64 = 12.0;
// The child walks this long to the lane, then up it.
const CROSSING_S: f64 = 8.0;
// The road's middle lies this far up from the lower edge of the mountain.
const HORIZON: f64 = 74.0;
const PI: f64 = std::f64::consts::PI;

pub(in crate::pixel) const STRASSE: Place = Place {
    host: "passantin",
    secrets: &[
        Secret::new("light", [218.0, 36.0, 16.0, 28.0]),
        Secret::new("tori", [100.0, 52.0, 26.0, 24.0]),
        Secret::new("box", [168.0, 78.0, 18.0, 28.0]),
        Secret::new("mirror", [140.0, 40.0, 20.0, 20.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("child", CHILD_S), Event::new("car", VAN_S)],
    wind: |scene| gust(scene.t, 8.0, 4.4, 2.8) * 0.7,
    still,
    people,
    live,
    ..PLAIN
};

fn still(c: &mut Canvas) -> Vec<Sheet> {
    sky(c, 84.0);
    mountain(c);
    ground(c);
    lane(c);
    bath_house(c);
    sweet_shop(c);
    shelves(c);
    garden(c);
    evening(c);
    Vec::new()
}

// The snow-capped mountain and the wood at its foot.
fn mountain(c: &mut Canvas) {
    #[rustfmt::skip]
    let slopes = [
        58.0, 74.0, 82.0, 58.0, 98.0, 43.0, 105.0, 37.0, 119.0, 37.0, 126.0, 43.0, 142.0, 58.0,
        166.0, 74.0,
    ];
    let shade = |_, y: f64| 0.8 - (y - 36.0) * 0.004;
    c.fill(&[slopes], paint(Mat::Blue, shade), &flat);
    #[rustfmt::skip]
    let snow = [
        96.0, 45.0, 105.0, 37.0, 119.0, 37.0, 128.0, 45.0, 123.0, 44.0, 119.0, 50.0, 114.0, 45.0,
        108.0, 51.0, 104.0, 45.0, 99.0, 48.0,
    ];
    area(c, &snow, Mat::White, 0.96);

    for i in 0..22 {
        let i = f64::from(i);
        let x = 84.0 + i * 2.8;
        let high = (i / 21.0 * PI).sin() * 15.0;
        let mut y = 0.0;
        while y < high {
            let crown = [x + hash(i + y) * 3.0, 74.0 - y, 4.4, 4.0];
            let light = 0.3 + hash(i * 3.0 + y) * 0.22 + y * 0.006;
            oval(c, crown, Mat::Leaf, light);
            y += 4.0;
        }
    }
}

// The road before us with the crossing, the pavement, the lane.
fn ground(c: &mut Canvas) {
    for cell in c.cells([0.0, HORIZON, 240.0, 120.0]) {
        let z = 16.0 / (cell.y - HORIZON + 0.01);
        let (x, d) = ((cell.x - 112.0) * z, z * 19.0);
        if d > 46.0 {
            continue;
        }
        let (mat, light) = surface(x, d);
        c.stamp(cell.k, paint(mat, light).on(0), cell.x, cell.y);
    }
}

// What lies `x` across and `d` away.
fn surface(x: f64, d: f64) -> (Mat, f64) {
    let lane = x > -28.0 && x < 22.0;
    if d < 9.3 {
        let stripe = x > -24.0 && x < 20.0 && (d - 6.3) % 0.98 < 0.54 && d < 9.1;
        if stripe {
            return (Mat::White, 0.84);
        }
        let grit = hash((x * 1.3).floor() * 7.0 + (d * 9.0).floor() * 13.0) > 0.92;
        return (Mat::Road, 0.52 + if grit { -0.06 } else { 0.0 });
    }
    if d < 9.6 {
        return if lane {
            (Mat::Road, 0.56)
        } else {
            (Mat::Metal, 0.82)
        };
    }
    if !lane {
        return pavement(x, d);
    }

    // The gutters and the line across the lane.
    let edge = (x + 28.0).min(22.0 - x);
    if edge < 3.0 {
        return (Mat::Metal, 0.56 - ((d * 2.0).floor() % 2.0) * 0.06);
    }
    if d > 10.1 && d < 10.4 {
        return (Mat::White, 0.8);
    }
    (Mat::Road, 0.58)
}

// Slabs with a strip for the blind.
fn pavement(x: f64, d: f64) -> (Mat, f64) {
    if d > 9.8 && d < 10.1 {
        let stud = (x / 1.2).floor() % 2.0 != 0.0;
        return (Mat::Yellow, if stud { 0.62 } else { 0.5 });
    }
    let slab = ((x / 4.0).floor() + (d * 2.6).floor()) % 2.0;
    (Mat::Cream, 0.56 - slab * 0.05)
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

// Both sides of the lane, as long pictures from far to near.
fn lane(c: &mut Canvas) {
    for (side, x) in [(Side::Left, -28.0), (Side::Right, 22.0)] {
        let span = [CAM.met(42.0), CAM.met(11.0)];
        CAM.hang(c, Wall::Side(x), span, [-78.0, 0.0], [150, 78], |c| {
            sheds(c);
            yard(c, side);
            middle_house(c, side);
            near_house(c, side);
        });
    }

    // The right side lies in shade.
    for cell in c.cells([64.0, 8.0, 150.0, 104.0]) {
        if !c.is(cell.k, Mat::Sky) && cell.x > 122.0 && cell.x < 150.0 {
            c.brighten(cell.k, -0.05);
        }
    }
}

// One house of a lane's side, `h` high on its picture.
fn block(c: &mut Canvas, [x, w, h]: [f64; 3], mat: Mat, light: f64) {
    rect(c, [x, 78.0 - h, w, h], mat, light);
}

fn sheds(c: &mut Canvas) {
    block(c, [0.0, 34.0, 40.0], Mat::Wood, 0.5);
    for i in 0..17 {
        rect(c, [f64::from(i) * 2.0, 62.0, 0.6, 16.0], Mat::Wood, 0.3);
    }
    rect(c, [0.0, 36.0, 34.0, 4.0], Mat::House, 0.4);
    rect(c, [8.0, 48.0, 14.0, 11.0], Mat::Lit, 0.7);
}

// A garden wall with a persimmon tree behind it.
fn yard(c: &mut Canvas, side: Side) {
    let seed = if side == Side::Left { 0.0 } else { 1.0 };
    block(c, [34.0, 26.0, 19.0], Mat::Cream, 0.6);
    rect(c, [34.0, 57.0, 26.0, 3.0], Mat::House, 0.5);
    for i in 0..9 {
        let i = f64::from(i);
        let crown = [36.0 + i * 3.0, 54.0 - hash(i + seed) * 9.0, 5.0, 5.0];
        oval(c, crown, Mat::Leaf, 0.34 + hash(i) * 0.24);
    }
    for i in 0..5 {
        let i = f64::from(i);
        let fruit = [38.0 + i * 4.6, 48.0 + hash(i) * 7.0, 1.6, 1.6];
        oval(c, fruit, Mat::Orange, 0.7);
    }
}

fn middle_house(c: &mut Canvas, side: Side) {
    let wall = if side == Side::Left {
        Mat::Wall
    } else {
        Mat::Cream
    };
    block(c, [60.0, 40.0, 52.0], wall, 0.62);
    rect(c, [58.0, 23.0, 44.0, 5.0], Mat::Blue, 0.36);
    for x in [66.0, 84.0] {
        rect(c, [x, 34.0, 11.0, 12.0], Mat::Wood, 0.4);
        rect(c, [x + 1.0, 35.0, 9.0, 10.0], Mat::Glass, 0.7);
    }
    rect(c, [60.0, 60.0, 40.0, 18.0], Mat::Wood, 0.44);
    for i in 0..13 {
        let slat = [60.0 + f64::from(i) * 3.1, 60.0, 0.7, 18.0];
        rect(c, slat, Mat::Wood, 0.3);
    }
    rect(c, [78.0, 58.0, 13.0, 20.0], Mat::Wood, 0.6);
}

fn near_house(c: &mut Canvas, side: Side) {
    let wall = if side == Side::Left {
        Mat::Cream
    } else {
        Mat::White
    };
    block(c, [100.0, 50.0, 66.0], wall, 0.6);
    rect(c, [100.0, 58.0, 50.0, 20.0], Mat::Wood, 0.42);
    for i in 0..16 {
        let slat = [100.0 + f64::from(i) * 3.1, 58.0, 0.7, 20.0];
        rect(c, slat, Mat::Wood, 0.3);
    }
    rect(c, [98.0, 8.0, 52.0, 5.0], Mat::Blue, 0.34);
    rect(c, [100.0, 38.0, 50.0, 2.0], Mat::Wood, 0.46);
    for x in [108.0, 130.0] {
        rect(c, [x, 17.0, 13.0, 15.0], Mat::Wood, 0.42);
        rect(c, [x + 1.2, 18.0, 10.6, 13.0], Mat::Glass, 0.72);
        rect(c, [x + 6.0, 18.0, 1.0, 13.0], Mat::Wood, 0.42);
    }
    rect(c, [112.0, 46.0, 13.0, 9.0], Mat::White, 0.8);
    oval(c, [118.4, 50.5, 3.4, 3.4], Mat::Metal, 0.5);
    rect(c, [145.0, 12.0, 2.0, 66.0], Mat::Metal, 0.5);
}

// A tiled roof from `x0` to `x1`.
fn roof(c: &mut Canvas, [x0, x1]: [f64; 2], [y, h]: [f64; 2], light: f64) {
    let outline = [x0 + 3.0, y, x1 - 3.0, y, x1, y + h, x0, y + h];
    let tiles = move |x: f64, v: f64| {
        let ridge = if (x / 3.4).floor() % 2.0 != 0.0 {
            0.07
        } else {
            0.0
        };
        light + ridge - (((v - y) / 3.0).floor() % 2.0) * 0.04
    };
    c.fill(&[outline], paint(Mat::Blue, tiles), &flat);
    rect(c, [x0, y + h, x1 - x0, 1.6], Mat::Wood, 0.34);
    rect(
        c,
        [x0 + 3.0, y - 1.6, x1 - x0 - 6.0, 2.0],
        Mat::Blue,
        light - 0.1,
    );
}

// Left: the bath house with its chimney.
fn bath_house(c: &mut Canvas) {
    rect(c, [9.0, 0.0, 8.0, 30.0], Mat::Cream, 0.6);
    rect(c, [9.0, 6.0, 8.0, 2.0], Mat::Red, 0.55);
    c.text("ゆ", 9.4, 9.0, 7.0, paint(Mat::Red, 0.5));
    rect(c, [0.0, 40.0, 64.0, 62.0], Mat::White, 0.66);
    rect(c, [0.0, 84.0, 64.0, 18.0], Mat::Wood, 0.4);
    for i in 0..22 {
        let slat = [f64::from(i) * 3.0, 84.0, 0.7, 18.0];
        rect(c, slat, Mat::Wood, 0.28);
    }
    for x in [1.0, 62.0, 20.0, 45.0] {
        rect(c, [x, 40.0, 2.0, 62.0], Mat::Wood, 0.36);
    }
    roof(c, [-6.0, 70.0], [28.0, 13.0], 0.4);
    bath_gable(c);

    // The door and the windows.
    rect(c, [22.0, 60.0, 23.0, 42.0], Mat::Dark, 0.4);
    rect(c, [24.0, 62.0, 19.0, 40.0], Mat::Lit, 0.7);
    for x in [5.0, 48.0] {
        rect(c, [x, 62.0, 12.0, 17.0], Mat::Wood, 0.34);
        rect(c, [x + 1.0, 63.0, 10.0, 15.0], Mat::Lit, 0.82);
        for i in 1..4 {
            let bar = [x + f64::from(i) * 3.0, 63.0, 0.7, 15.0];
            rect(c, bar, Mat::Wood, 0.4);
        }
        rect(c, [x, 70.0, 12.0, 0.8], Mat::Wood, 0.4);
    }
}

fn bath_gable(c: &mut Canvas) {
    #[rustfmt::skip]
    let tiles = [
        10.0, 53.0, 16.0, 47.0, 26.0, 45.0, 32.0, 39.0, 38.0, 45.0, 48.0, 47.0, 54.0, 53.0,
        54.0, 56.0, 10.0, 56.0,
    ];
    area(c, &tiles, Mat::Blue, 0.46);
    #[rustfmt::skip]
    let board = [15.0, 55.0, 24.0, 49.0, 32.0, 43.0, 40.0, 49.0, 49.0, 55.0];
    area(c, &board, Mat::Wood, 0.5);
    oval(c, [32.0, 51.0, 3.0, 2.0], Mat::Yellow, 0.7);
}

// Right: the sweet shop, two floors, open to the street.
fn sweet_shop(c: &mut Canvas) {
    rect(c, [150.0, 8.0, 74.0, 94.0], Mat::Cream, 0.7);
    for x in [150.0, 222.0] {
        rect(c, [x, 8.0, 2.0, 94.0], Mat::Wood, 0.4);
    }
    rect(c, [150.0, 37.0, 74.0, 2.0], Mat::Wood, 0.42);
    for x in [157.0, 191.0] {
        upstairs_window(c, x);
    }
    rect(c, [154.0, 31.0, 66.0, 1.4], Mat::Wood, 0.5);
    for i in 0..17 {
        let bar = [155.0 + f64::from(i) * 4.0, 32.0, 0.9, 6.0];
        rect(c, bar, Mat::Wood, 0.46);
    }
    rect(c, [154.0, 37.0, 66.0, 1.4], Mat::Wood, 0.34);
    roof(c, [144.0, 230.0], [-4.0, 11.0], 0.42);
    signboard(c);

    // The open front, lit towards the middle.
    rect(c, [153.0, 54.0, 68.0, 48.0], Mat::Dark, 0.34);
    rect(c, [155.0, 56.0, 64.0, 44.0], Mat::Wood, 0.46);
    for cell in c.cells([155.0, 56.0, 219.0, 100.0]) {
        let away = hypot(cell.x - 188.0, (cell.y - 66.0) * 1.2);
        c.brighten(cell.k, 0.12 - away * 0.004);
    }
}

fn upstairs_window(c: &mut Canvas, x: f64) {
    rect(c, [x, 15.0, 26.0, 19.0], Mat::Wood, 0.4);
    let sheen = |_, v: f64| 0.84 - (v - 16.0) * 0.012;
    rect(c, [x + 1.4, 16.4, 23.2, 16.0], Mat::Glass, sheen);
    rect(c, [x + 12.4, 16.0, 1.4, 17.0], Mat::Wood, 0.42);
    rect(c, [x, 24.0, 26.0, 0.8], Mat::Wood, 0.42);
    rect(c, [x + 14.4, 17.0, 9.4, 15.0], Mat::White, 0.86);
}

fn signboard(c: &mut Canvas) {
    rect(c, [155.0, 39.6, 64.0, 11.4], Mat::Wood, 0.34);
    rect(c, [156.0, 40.6, 62.0, 9.4], Mat::Wood, 0.46);
    c.text("だがしや", 166.0, 40.4, 10.0, paint(Mat::White, 0.95));
    oval(c, [161.0, 45.3, 2.6, 2.6], Mat::Red, 0.6);
    oval(c, [213.6, 45.3, 2.6, 2.6], Mat::Red, 0.6);
}

// Jars and packets of sweets.
fn shelves(c: &mut Canvas) {
    for r in 0..3usize {
        let y = 67.0 + r as f64 * 9.0;
        for i in 0..11usize {
            let x = 156.6 + i as f64 * 5.8;
            // The gap for the door.
            if x > 180.0 && x < 194.0 {
                continue;
            }
            if r == 0 {
                jar(c, [x, y], GOODS[(i * 3) % 7]);
                continue;
            }
            for j in 0..2usize {
                let high = ((i + j) % 2) as f64;
                let packet = [x + j as f64 * 2.6, y - 5.0 - high, 2.2, 5.0 + high];
                rect(c, packet, GOODS[(i * 5 + r * 2 + j) % 10], 0.6);
            }
        }
        rect(c, [155.0, y, 64.0, 1.2], Mat::Wood, 0.7);
    }
    rect(c, [181.0, 57.0, 13.0, 44.0], Mat::Lit, 0.62);
}

fn jar(c: &mut Canvas, [x, y]: [f64; 2], sweets: Mat) {
    rect(c, [x, y - 6.0, 4.6, 6.0], Mat::Glass, 0.86);
    oval(c, [x + 2.3, y - 2.4, 1.9, 2.0], sweets, 0.66);
    rect(c, [x + 0.4, y - 7.0, 3.8, 1.4], Mat::Red, 0.5);
}

// Fence and a persimmon tree at the end of the shop.
fn garden(c: &mut Canvas) {
    rect(c, [224.0, 80.0, 16.0, 22.0], Mat::Wood, 0.44);
    for i in 0..6 {
        let slat = [224.0 + f64::from(i) * 3.0, 80.0, 0.7, 22.0];
        rect(c, slat, Mat::Wood, 0.3);
    }
    rect(c, [224.0, 79.0, 16.0, 1.6], Mat::Wood, 0.62);
    rect(c, [226.0, 40.0, 14.0, 40.0], Mat::Leaf, 0.3);
    line(
        c,
        &[233.0, 80.0, 232.0, 66.0, 238.0, 52.0],
        2.2,
        Mat::Wood,
        0.36,
    );
    for i in 0..16 {
        let i = f64::from(i);
        let crown = [
            226.0 + hash(i) * 16.0,
            48.0 + hash(i + 9.0) * 22.0,
            5.0,
            4.4,
        ];
        oval(c, crown, Mat::Leaf, 0.34 + hash(i + 3.0) * 0.26);
    }
    for i in 0..7 {
        let i = f64::from(i);
        let fruit = [
            227.0 + hash(i + 30.0) * 13.0,
            50.0 + hash(i + 40.0) * 20.0,
            1.7,
            1.6,
        ];
        oval(c, fruit, Mat::Orange, 0.7);
    }
}

// Dimmed but for the lit windows; lamps at night.
fn evening(c: &mut Canvas) {
    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 0.0, 240.0, 120.0], dim, |c, k, _, _| {
            c.is(k, Mat::Sky) || c.is(k, Mat::Lit)
        });
    }
    if !c.light().night {
        return;
    }
    c.glow([140.0, 56.0, 236.0, 120.0], |x, y| {
        (0.9 - hypot(x - 187.0, (y - 84.0) * 1.3) / 52.0).clamp(0.0, 0.8)
    });
    c.glow([0.0, 60.0, 66.0, 120.0], |x, y| {
        (0.7 - hypot(x - 32.0, y - 88.0) / 40.0).clamp(0.0, 0.6)
    });
}

// Where the passer-by is in the lane.
fn walker(t: f64) -> [f64; 2] {
    let p = (t % 90.0) / 90.0;
    [-17.0, CAM.met(13.0 + p * 24.0)]
}

// The child crosses before the shop, then goes up the lane: `[x, z]`.
fn child(since: f64) -> [f64; 2] {
    if since < CROSSING_S {
        return [76.0 - since * 9.4, CAM.met(10.4)];
    }
    let after = since - CROSSING_S;
    [1.0 - after * 0.4, CAM.met(10.4 + after * 1.6)]
}

fn people(scene: &Scene) -> Vec<Folk> {
    let t = scene.t;
    let mut people = vec![
        Folk {
            facing: Facing::Away,
            skirt: Skirt::Of(Mat::Navy),
            stride: (t * 2.6).sin(),
            ..Folk::new("w1", "misaki", walker(t))
        },
        Folk {
            skirt: Skirt::Of(Mat::Navy),
            sleeve: Some(Mat::Purple),
            look: [-0.4, 0.3],
            tall: 0.92,
            joy: if t % 31.0 > 27.0 {
                Joy::Delighted
            } else {
                Joy::Calm
            },
            ..Folk::new("oma", "matsumoto", [43.6, CAM.met(11.1)])
        },
    ];

    let since = scene.event("child");
    if since >= 0.0 {
        let crossing = since < CROSSING_S;
        people.push(Folk {
            tall: 0.72,
            facing: if crossing {
                Facing::Front
            } else {
                Facing::Away
            },
            yaw: Some(if crossing { -0.5 } else { 0.0 }),
            look: [-0.8, 0.0],
            stride: (t * 6.0).sin(),
            trousers: Some(Mat::Navy),
            ..Folk::new("kid", "sakura", child(since))
        });
    }
    people
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    c.through(on_sky, |c| clouds(c, scene.t));
    smoke(c, scene);
    let mut list = DrawList::default();
    up_the_lane(&mut list, scene, crowd);
    shop_front(&mut list, scene, crowd);
    kerb(&mut list, scene);
    list.paint(c);
    wires(c, scene);
    leaves(c, scene, Mat::Orange, 6);
}

// From the bath house's chimney.
fn smoke(c: &mut Canvas, scene: &Scene) {
    for i in 0..4 {
        let p = (scene.t * 0.06 + f64::from(i) / 4.0) % 1.0;
        let puff = [
            13.0 + p * 12.0 + scene.wind * p * 8.0,
            -2.0 - p * 7.0,
            3.0 + p * 3.0,
            2.0 + p * 2.0,
        ];
        oval(c, puff, Mat::White, 0.8 - p * 0.1);
    }
}

// The shrine, the van and the passer-by; the child on its way.
fn up_the_lane<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd) {
    let t = scene.t;
    list.add(CAM.met(41.0), |c| {
        CAM.foot(c, [-3.0, CAM.met(41.0)], 0.0, things::gate);
    });
    list.add(CAM.met(43.0), move |c| {
        let (x, y) = CAM.project([-3.0, 0.0, CAM.met(41.0)]);
        c.placed([156.0, 84.0], [x, y - 5.0], 0.5, |c| {
            things::shrine(c, scene)
        });
    });

    // Now and then the van drives up to the shrine and comes back.
    let since = scene.event("car");
    let gone = if since < 0.0 {
        0.0
    } else {
        (since / VAN_S * PI).sin()
    };
    let at = CAM.met(19.0 + gone * 17.0);
    list.add(at, move |c| {
        CAM.foot(c, [11.0, at], 9.0, |c| things::van(c, t, since, gone));
    });

    let [x, z] = walker(t);
    list.add(z, move |c| {
        CAM.floor_shadow(c, x, z, 3.0, 0.22);
        crowd.draw(c, "w1");
    });

    let since = scene.event("child");
    if since < 0.0 {
        return;
    }
    let [x, z] = child(since);
    list.add(z, move |c| {
        CAM.floor_shadow(c, x, z, 3.0, 0.24);
        if let Some(placed) = crowd.draw(c, "kid") {
            school_gear(c, placed, since);
        }
    });
}

// The yellow hat and the red satchel.
fn school_gear(c: &mut Canvas, Placed { x, y, k }: Placed, since: f64) {
    // The crown of the head above the feet, in head units.
    let top = y - (752.0 - 80.0) * 0.3 * k;
    #[rustfmt::skip]
    let hat = [
        x - 24.0 * k, top + 9.0 * k, x - 20.0 * k, top - 3.0 * k, x, top - 8.0 * k,
        x + 20.0 * k, top - 3.0 * k, x + 24.0 * k, top + 9.0 * k,
    ];
    area(c, &hat, Mat::Yellow, 0.64);
    let brim = [x - 26.0 * k, top + 8.0 * k, 52.0 * k, 3.0 * k];
    rect(c, brim, Mat::Yellow, 0.5);
    let satchel = if since >= CROSSING_S {
        [x - 17.0 * k, y - 124.0 * k, 34.0 * k, 40.0 * k]
    } else {
        [x + 14.0 * k, y - 122.0 * k, 12.0 * k, 36.0 * k]
    };
    rect(c, satchel, Mat::Red, 0.5);
}

// The keeper in the door, crates, awning, flag, washing, and the curtain next door.
fn shop_front<'a>(list: &mut DrawList<'a>, scene: &'a Scene, crowd: &'a Crowd) {
    list.add(CAM.met(11.0), move |c| {
        crowd.draw(c, "oma");
        things::crates(c);
        things::awning(c, scene);
        things::ice_flag(c, scene);
        things::washing(c, scene);
    });
    list.add(CAM.met(10.9), move |c| {
        let sway = scene.springs.cloth.x * 0.8;
        for i in 0..3 {
            let x = 22.0 + f64::from(i) * 7.6;
            #[rustfmt::skip]
            let strip = [x, 60.0, x + 7.0, 60.0, x + 7.0 + sway, 76.0, x + sway, 76.0];
            area(c, &strip, Mat::Navy, 0.46 + f64::from(i % 2) * 0.04);
        }
        c.text("ゆ", 28.0 + sway * 0.6, 61.0, 12.0, paint(Mat::White, 0.95));
    });
}

// What stands along the pavement, far to near.
fn kerb<'a>(list: &mut DrawList<'a>, scene: &'a Scene) {
    let lean = scene.springs.cloth.x;
    list.add(CAM.met(10.7), |c| {
        CAM.foot(c, [63.0, CAM.met(10.7)], 0.0, things::bike);
    });
    let pots = [Mat::Red, Mat::Purple, Mat::Yellow];
    for (x, bloom) in [24.0, 27.6, 31.0].into_iter().zip(pots) {
        list.add(CAM.met(10.6), move |c| {
            CAM.foot(c, [x, CAM.met(10.6)], 2.0, |c| {
                things::flower_pot(c, lean, bloom);
            });
        });
    }
    list.add(CAM.met(9.95), move |c| {
        CAM.foot(c, [32.0, CAM.met(9.95)], 3.0, |c| {
            c.placed([192.0, 103.0], [0.0, 0.0], 0.44, |c| {
                things::post_box(c, scene)
            });
        });
    });
    list.add(CAM.met(9.9), move |c| {
        CAM.foot(c, [19.6, CAM.met(9.9)], 1.4, |c| {
            rect(c, [-0.45, -27.0, 0.9, 27.0], Mat::Orange, 0.54);
            c.placed([110.0, 32.0], [0.0, -27.0], 0.5, |c| {
                things::mirror(c, scene)
            });
        });
    });
    list.add(CAM.met(9.8), move |c| {
        CAM.foot(c, [61.6, CAM.met(9.8)], 2.4, |c| pole(c, scene));
    });
}

// The pole with the traffic light.
fn pole(c: &mut Canvas, scene: &Scene) {
    let round = |x: f64, _| 0.56 - x * 0.06;
    rect(c, [-1.2, -76.0, 2.4, 76.0], Mat::Metal, round);
    for i in 0..4 {
        let mat = if i % 2 != 0 { Mat::Ink } else { Mat::Yellow };
        let band = [-1.3, -22.0 - f64::from(i) * 1.6, 2.6, 0.8];
        rect(c, band, mat, 0.6);
    }
    c.placed([221.0, 20.0], [-1.2, -34.0], 0.42, |c| {
        things::traffic_light(c, scene);
    });
}

// The wires over everything.
fn wires(c: &mut Canvas, scene: &Scene) {
    let swing = scene.springs.wire.x;
    for i in 0..2 {
        let i = f64::from(i);
        let wire: Vec<f64> = (0..=16)
            .flat_map(|k| {
                let k = f64::from(k);
                let sag = (k / 16.0 * PI).sin() * (6.0 + swing * 1.2 + i);
                [-4.0 + k * 15.0, 5.0 + i * 3.4 - k * 0.35 + sag]
            })
            .collect();
        line(c, &wire, 0.35, Mat::Ink, 0.5);
    }
}
