//! What never moves at the greengrocer's: the street, the room and the steps of crates.

use super::CAM;
use crate::pixel::canvas::{Canvas, Sheet, paint};
use crate::pixel::look::Mat;
use crate::pixel::math::hash;
use crate::pixel::places::props::ball;
use crate::pixel::places::{GOODS, area, oval, point, rect, sky};
use crate::pixel::space::{Cuboid, Room, Surface};

// Where the steps' depths begin and end, from the back.
const DEPTHS: [f64; 6] = [0.96, 0.85, 0.74, 0.63, 0.52, 0.41];

pub(super) fn still(c: &mut Canvas) -> Vec<Sheet> {
    street(c);
    room(c);
    daylight(c);
    steps_of_crates(c);
    Vec::new()
}

// The street outside, in full sun: bakery and flower shop across.
fn street(c: &mut Canvas) {
    sky(c, 30.0);
    rect(c, [40.0, 14.0, 140.0, 60.0], Mat::Cream, 0.82);
    rect(c, [40.0, 72.0, 140.0, 14.0], Mat::Road, 0.84);
    rect(c, [40.0, 71.0, 140.0, 2.4], Mat::Metal, 0.8);
    house(c, [42.0, 40.0], Mat::Cream, Mat::Teal);
    house(c, [84.0, 44.0], Mat::White, Mat::Red);
    house(c, [130.0, 48.0], Mat::Yellow, Mat::Green);

    c.text("パン", 97.0, 27.0, 6.6, paint(Mat::Red, 0.5));
    for r in 0..2 {
        for i in 0..5 {
            let (r, i) = (f64::from(r), f64::from(i));
            let loaf = [91.0 + i * 4.0, 51.0 + r * 7.0, 1.9, 1.5];
            oval(c, loaf, Mat::Orange, 0.56 + r * 0.1);
        }
    }
    c.text("花", 148.0, 27.0, 6.6, paint(Mat::Leaf, 0.4));
    for i in 0..9usize {
        let n = i as f64;
        let bloom = [134.0 + n * 3.4, 60.0 + hash(n) * 5.0, 2.4, 2.4];
        oval(c, bloom, GOODS[i % 7], 0.74);
    }
    for i in 0..9 {
        let pot = [133.0 + f64::from(i) * 3.4, 66.0, 3.0, 5.0];
        rect(c, pot, Mat::Orange, 0.56);
    }
}

// A shop across the street with its striped blind.
fn house(c: &mut Canvas, [x, w]: [f64; 2], wall: Mat, stripe: Mat) {
    rect(c, [x, 10.0, w, 62.0], wall, 0.8);
    rect(c, [x, 10.0, 1.4, 62.0], Mat::Wood, 0.6);
    for i in 0..2 {
        let left = f64::from(i) * w / 2.0;
        rect(c, [x + 6.0 + left, 14.0, 11.0, 13.0], Mat::Wood, 0.56);
        rect(c, [x + 7.0 + left, 15.0, 9.0, 11.0], Mat::Glass, 0.86);
    }
    rect(c, [x + 3.0, 38.0, w - 6.0, 34.0], Mat::Wood, 0.5);
    rect(c, [x + 5.0, 42.0, w * 0.5, 22.0], Mat::Glass, 0.86);
    let door = [x + w * 0.66, 42.0, w * 0.24, 30.0];
    rect(c, door, Mat::Wood, 0.62);
    let pane = [x + w * 0.7, 45.0, w * 0.16, 16.0];
    rect(c, pane, Mat::Glass, 0.84);

    let q = (w - 2.0) / 8.0;
    for i in 0..8 {
        let n = f64::from(i);
        let (left, right) = (x + 1.0 + n * q, x + 1.0 + (n + 1.0) * q);
        let tip = x + 1.0 + (n + 0.5) * q;
        let scallop = [left, 33.0, right, 33.0, right, 40.0, tip, 42.0, left, 40.0];
        let mat = if i % 2 != 0 { Mat::White } else { stripe };
        area(c, &scallop, mat, 0.72);
    }
}

// The shop's own walls; the back is open but for its beams.
fn room(c: &mut Canvas) {
    let back = c.sheet([140, 76], beams);
    let right = c.sheet([130, 76], shelf_wall);
    let left = c.sheet([130, 76], poster_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::Sheet(&left)),
        floor: Some(Surface::dots(floor)),
        ceiling: Some(Surface::dots(|_, v, _| {
            let gap = if v * 7.0 % 1.0 < 0.14 { 0.1 } else { 0.0 };
            (Mat::Wood, 0.34 - gap)
        })),
    };
    CAM.room(c, &room);
}

// Tiles, worn bright near the door.
fn floor(u: f64, v: f64, towards: f64) -> (Mat, f64) {
    let worn = if towards < 0.5 {
        0.1 - towards * 0.2
    } else {
        0.0
    };
    let odd = ((u * 14.0).floor() + (v * 13.0).floor()) % 2.0;
    (Mat::Metal, 0.52 + worn - odd * 0.05)
}

fn beams(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 140.0, 8.0], Mat::Wood, 0.36);
    rect(c, [0.0, 7.0, 140.0, 1.4], Mat::Wood, 0.5);
    for x in [0.0, 137.0] {
        rect(c, [x, 0.0, 3.0, 76.0], Mat::Wood, 0.36);
    }
}

// Wooden boards, upright.
fn planked(c: &mut Canvas, light: f64) {
    let boards = move |x: f64, _| light - ((x / 9.0).floor() % 2.0) * 0.04;
    c.rect([0.0, 0.0, 130.0, 76.0], paint(Mat::Wood, boards));
}

// Two shelves with sacks and jars.
fn shelf_wall(c: &mut Canvas) {
    const WARES: [Mat; 5] = [Mat::Orange, Mat::Cream, Mat::Leaf, Mat::RedD, Mat::Teal];
    planked(c, 0.42);
    for y in [16.0, 30.0] {
        for i in 0..14usize {
            // A gap after every third.
            if i % 4 == 3 {
                continue;
            }
            let x = 4.0 + i as f64 * 8.4;
            let group = i / 4 + usize::from(y > 20.0);
            let mat = WARES[group % 5];
            if group % 2 != 0 {
                rect(c, [x, y - 6.0, 6.0, 6.0], mat, 0.4);
                rect(c, [x, y - 6.0, 6.0, 1.2], mat, 0.5);
            } else {
                rect(c, [x + 0.6, y - 7.0, 5.0, 7.0], mat, 0.4);
                rect(c, [x + 0.6, y - 8.2, 5.0, 1.6], Mat::Wood, 0.6);
            }
        }
        rect(c, [0.0, y, 130.0, 1.8], Mat::Wood, 0.64);
    }
}

fn poster_wall(c: &mut Canvas) {
    planked(c, 0.4);
    rect(c, [20.0, 14.0, 24.0, 30.0], Mat::Red, 0.46);
    rect(c, [22.0, 16.0, 20.0, 26.0], Mat::Cream, 0.7);
    oval(c, [32.0, 26.0, 6.0, 6.0], Mat::Orange, 0.62);
}

// Daylight falls in through the front.
fn daylight(c: &mut Canvas) {
    if c.light().night {
        return;
    }
    c.glow([0.0, 86.0, 240.0, 120.0], |x, y| {
        let z = 42.0 / (y - 44.0);
        let across = 108.0 + (x - 108.0) * z;
        let lit = z > 0.62 && across > 46.0 && across < 130.0 - (1.0 - z) * 30.0;
        if lit { 0.6 } else { 0.0 }
    });
}

// What lies in a crate.
#[derive(Clone, Copy)]
enum Kind {
    Fruit,
    Cabbages,
    Carrots,
    Aubergines,
}

#[derive(Clone, Copy)]
struct Goods {
    mat: Mat,
    kind: Kind,
}

const fn goods(mat: Mat, kind: Kind) -> Goods {
    Goods { mat, kind }
}

// The three kinds of rows the steps take their crates from.
const ROWS: [[Goods; 5]; 3] = [
    [
        goods(Mat::Red, Kind::Fruit),
        goods(Mat::Green, Kind::Cabbages),
        goods(Mat::Orange, Kind::Fruit),
        goods(Mat::Yellow, Kind::Carrots),
        goods(Mat::Red, Kind::Fruit),
    ],
    [
        goods(Mat::Purple, Kind::Aubergines),
        goods(Mat::Orange, Kind::Fruit),
        goods(Mat::Green, Kind::Cabbages),
        goods(Mat::Red, Kind::Fruit),
        goods(Mat::Yellow, Kind::Carrots),
    ],
    [
        goods(Mat::Green, Kind::Cabbages),
        goods(Mat::Yellow, Kind::Carrots),
        goods(Mat::Purple, Kind::Aubergines),
        goods(Mat::Orange, Kind::Fruit),
        goods(Mat::Green, Kind::Cabbages),
    ],
];

// Which side of the shop a flight of steps is on; its price tags hang on the inner end.
#[derive(Clone, Copy, PartialEq)]
enum Flight {
    Right,
    Left,
}

// Three steps on the right, two on the left, then the price tags over everything.
fn steps_of_crates(c: &mut Canvas) {
    let mut tags = Vec::new();
    let right = [(133.0, 74.0), (148.0, 66.0), (163.0, 58.0)];
    flight(c, &right, Flight::Right, &mut tags);
    let left = [(62.0, 74.0), (47.0, 66.0)];
    flight(c, &left, Flight::Left, &mut tags);
    for (at, k) in tags {
        price_tag(c, at, k);
    }
}

// Steps as `(x, y)`, the lowest first; the highest is drawn first.
fn flight(c: &mut Canvas, steps: &[(f64, f64)], side: Flight, tags: &mut Vec<([f64; 2], f64)>) {
    let (first, tag_at) = match side {
        Flight::Right => (0, 2.0),
        Flight::Left => (2, 13.0),
    };
    for (i, &(a, y)) in steps.iter().enumerate().rev() {
        for j in 0..5 {
            let [far, near] = [DEPTHS[j], DEPTHS[j + 1]];
            let riser = Cuboid::new([a, a + 15.0], [y + 1.6, 86.0], [near, far], Mat::Wood, 0.36);
            CAM.cuboid(c, &riser);
            let goods = ROWS[i][(j + first) % 5];
            let across = [a + 0.6, a + 15.0 - 0.6];
            crate_of(c, across, y, [near + 0.012, far - 0.012], goods);

            if (i + j) % 2 == 0 {
                let (x, y) = CAM.project([a + tag_at, y - 1.0, near + 0.012]);
                let k = 1.0 / near * 0.8;
                tags.push(([x + 5.0 / near * 0.8, y - 1.0], k));
            }
        }
    }
}

// A shallow crate with three by three things in it.
fn crate_of(c: &mut Canvas, [x0, x1]: [f64; 2], y: f64, [near, far]: [f64; 2], goods: Goods) {
    let tray = Cuboid::new([x0, x1], [y - 2.6, y + 1.6], [near, far], Mat::Wood, 0.62);
    CAM.cuboid(c, &tray.edged());
    for r in 0..3 {
        for column in 0..3 {
            let (r, column) = (f64::from(r), f64::from(column));
            let z = far - (far - near) * (r + 0.55) / 3.0;
            let x = x0 + (x1 - x0) * (column + 0.5) / 3.0;
            let at = CAM.project([x, y - 3.4, z]);
            piece(c, at, 1.0 / z, goods, [r, column]);
        }
    }
}

// One fruit or vegetable, `k` times as large as on the back wall.
fn piece(c: &mut Canvas, (x, y): (f64, f64), k: f64, goods: Goods, [r, column]: [f64; 2]) {
    let Goods { mat, kind } = goods;
    match kind {
        Kind::Cabbages => {
            let leaves = [x, y - 0.4 * k, 2.4 * k, 2.0 * k];
            oval(c, leaves, Mat::Leaf, 0.5 + r * 0.05);
            let heart = [x - 0.5 * k, y - 0.9 * k, 1.3 * k, k];
            oval(c, heart, mat, 0.72);
        }
        Kind::Carrots => {
            #[rustfmt::skip]
            let carrot = [
                x - k, y + k, x - 0.6 * k, y - 2.4 * k, x + 1.2 * k, y - 2.6 * k,
                x + 1.6 * k, y + k,
            ];
            area(c, &carrot, mat, 0.66 + column * 0.03);
        }
        Kind::Aubergines => {
            let body = [x, y - 0.6 * k, 1.5 * k, 2.2 * k];
            oval(c, body, Mat::Navy, 0.4 + r * 0.06);
            let cap = [x, y - 2.4 * k, k, 0.7 * k];
            oval(c, cap, Mat::Leaf, 0.5);
        }
        Kind::Fruit => {
            ball(c, [x, y - 0.8 * k, 2.0 * k], mat, 0.58 + r * 0.02);
            if k > 1.4 {
                point(c, x - 0.7 * k, y - 1.7 * k, Mat::White, 0.95);
            }
        }
    }
}

// "A hundred yen"; from far off only a red line.
fn price_tag(c: &mut Canvas, [x, y]: [f64; 2], k: f64) {
    rect(
        c,
        [x - 5.0 * k, y - 4.0 * k, 10.0 * k, 6.4 * k],
        Mat::White,
        0.94,
    );
    if k > 1.35 {
        let red = paint(Mat::Red, 0.45);
        c.text("百円", x - 4.6 * k, y - 4.2 * k, 4.6 * k, red);
    } else {
        rect(c, [x - 3.4 * k, y - 2.0 * k, 6.8 * k, 1.0], Mat::Red, 0.5);
    }
}
