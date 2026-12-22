//! A coffee house: two small round tables with bentwood chairs, shelves of cups and jars,
//! a window with coloured glass, and the counter with what is on it in front.

mod counter;
mod things;

use super::props::{bowl, lamp, plant, seat_scale, seated, steam};
use super::*;
use crate::pixel::crowd::{Joy, Talk};
use crate::pixel::math::hypot;
use crate::pixel::space::{Cuboid, DrawList, Room, Surface, Wall};

// Turned far to the right, two vanishing points.
const CAM: Camera = Camera::new([142.0, 40.0], [64.0, 188.0], [6.0, 80.0])
    .near(0.1)
    .turned(0.42)
    .center([158.0, 40.0])
    .eye(38.0);
const UMBRELLA_S: f64 = 9.0;
// The guests' size: their eye height above the floor.
const GUEST_EYES: f64 = 38.0;
const PANEL_H: f64 = 74.0;

pub(in crate::pixel) const CAFE: Place = Place {
    host: "kellner",
    secrets: &[
        Secret::new("soda", [141.0, 72.0, 17.0, 30.0]),
        Secret::new("neko", [214.0, 74.0, 20.0, 28.0]),
        Secret::new("disc", [12.0, 44.0, 30.0, 18.0]),
        Secret::new("win", [146.0, 8.0, 46.0, 44.0]),
        Secret::new("who", [34.0, 12.0, 52.0, 60.0]),
    ],
    camera: CAM,
    events: &[Event::new("umbrella", UMBRELLA_S)],
    wind,
    still,
    people,
    tick,
    live,
    over: Some(counter::over),
};

fn wind(scene: &Scene) -> f64 {
    let t = scene.t;
    let p = t % 12.0;
    if p < 1.6 {
        (p / 1.6 * std::f64::consts::PI).sin() * 0.5
    } else {
        0.05 * (t * 1.3).sin()
    }
}

// The pudding wobbles when the person hops and in a draught.
fn tick(scene: &mut Scene, dt: f64) {
    let hop = scene.hop;
    let jolt = if hop.abs() > 0.4 { hop * 0.12 } else { 0.0 };
    let shake = jolt + scene.wind * 3.0 * (scene.t * 14.0).sin();
    scene.springs.own[0].to(shake, dt, 260.0, 5.0);
}

fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([124, 74], shelf_wall);
    let right = c.sheet([160, 74], window_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        right: Some(Surface::Sheet(&right)),
        left: Some(Surface::dots(|_, v, _| {
            if v > 0.62 {
                (Mat::Teal, 0.3)
            } else {
                (Mat::Wood, 0.46)
            }
        })),
        floor: Some(Surface::dots(|u, v, _| {
            let odd = ((u * 13.0).floor() + (v * 14.0).floor()) % 2.0 != 0.0;
            (if odd { Mat::Cream } else { Mat::Wood }, 0.55)
        })),
        ceiling: Some(Surface::dots(|_, v, _| {
            let beam = (v * 5.0) % 1.0 < 0.16;
            (Mat::Wood, if beam { 0.26 } else { 0.48 })
        })),
    };
    CAM.room(c, &room);
    daylight(c);
    Vec::new()
}

// The sun on the floor by day, the lamps' warmth at night.
fn daylight(c: &mut Canvas) {
    let dim = c.light().dim;
    if dim > 0.0 {
        darken(c, [0.0, 0.0, 240.0, 120.0], dim * 0.5, |_, _, _, _| false);
    }
    CAM.sun_floor(c, [150.0, 186.0], &[0.8, 0.56], 0.16);
    if c.light().night {
        c.glow([60.0, 10.0, 240.0, 120.0], |x, y| {
            (0.7 - hypot(x - 134.0, (y - 44.0) * 0.8) / 80.0).clamp(0.0, 0.6)
        });
    }
}

// Panelling with a painted dado, `w` wide.
fn panelling(c: &mut Canvas, w: f64) {
    let panel = |x: f64, _| {
        let seam = if x % 9.0 < 0.7 { 0.16 } else { 0.0 };
        0.5 - ((x / 9.0).floor() % 2.0) * 0.05 - seam
    };
    rect(c, [0.0, 0.0, w, PANEL_H], Mat::Wood, panel);
    let dado = |x: f64, _| 0.34 - if x % 9.0 < 0.7 { 0.1 } else { 0.0 };
    rect(c, [0.0, 46.0, w, 28.0], Mat::Teal, dado);
    rect(c, [0.0, 45.0, w, 1.8], Mat::Wood, 0.7);
}

// Shelves with cups and jars.
fn shelf_wall(c: &mut Canvas) {
    panelling(c, 124.0);
    for row in 0..3 {
        let y = 16.0 + f64::from(row) * 14.0;
        for i in 0..20 {
            crockery(c, row, i, [1.0 + i as f64 * 6.2, y]);
        }
        rect(c, [0.0, y, 124.0, 1.8], Mat::Wood, 0.74);
        rect(c, [0.0, y + 1.8, 124.0, 1.0], Mat::Wood2, 0.2);
    }
}

// What stands `i`-th on a shelf: cups on the top one, jars, then tins.
fn crockery(c: &mut Canvas, row: i32, i: usize, [x, y]: [f64; 2]) {
    const BEANS: [Mat; 5] = [Mat::RedD, Mat::Leaf, Mat::Yellow, Mat::Wood2, Mat::Orange];
    let colour = GOODS[(i * 3 + y as usize) % 10];
    match row {
        0 => {
            rect(c, [x, y - 5.0, 4.4, 5.0], colour, 0.62);
            rect(c, [x + 4.2, y - 4.0, 1.2, 2.4], colour, 0.5);
        }
        1 => {
            rect(c, [x, y - 9.0, 5.0, 9.0], Mat::Glass, 0.76);
            rect(c, [x + 0.6, y - 6.0, 3.8, 5.4], BEANS[i % 5], 0.46);
            rect(c, [x, y - 10.4, 5.0, 1.8], Mat::Metal, 0.6);
        }
        _ => {
            let high = 8.0 + (i % 3) as f64;
            rect(c, [x, y - high, 4.8, high], GOODS[(i * 7) % 10], 0.42);
        }
    }
}

// The window with coloured glass, two posters and a plant.
fn window_wall(c: &mut Canvas) {
    panelling(c, 160.0);
    for (x, paper, motif) in [
        (116.0, Mat::Cream, Mat::Red),
        (138.0, Mat::Teal, Mat::Yellow),
    ] {
        rect(c, [x - 1.0, 17.0, 18.0, 24.0], Mat::Dark, 0.3);
        rect(c, [x, 18.0, 16.0, 22.0], paper, 0.7);
        oval(c, [x + 8.0, 27.0, 5.0, 5.0], motif, 0.6);
        rect(c, [x + 4.0, 35.0, 8.0, 1.2], Mat::Wood, 0.4);
    }
    rect(c, [26.0, 5.0, 78.0, 40.0], Mat::Wood, 0.4);
    rect(c, [28.0, 7.0, 74.0, 36.0], Mat::Sky, |_, y| 0.1 + y / 60.0);
    for i in 0..9 {
        across_the_street(c, f64::from(i));
    }
    coloured_panes(c);
    rect(c, [26.0, 14.0, 78.0, 1.4], Mat::Wood, 0.4);
    rect(c, [64.0, 14.0, 1.8, 29.0], Mat::Wood, 0.42);
    rect(c, [24.0, 44.0, 82.0, 2.8], Mat::Wood, 0.7);
    plant(c, [110.0, 74.0], 0.0, 1.3);
}

fn across_the_street(c: &mut Canvas, i: f64) {
    let high = 9.0 + hash(i) * 16.0;
    let wall = 0.4 + hash(i + 2.0) * 0.16;
    rect(
        c,
        [28.0 + i * 8.3, 43.0 - high, 8.0, high],
        Mat::House,
        wall,
    );
    let mut r = 0.0;
    while r < high / 6.0 - 1.0 {
        let window = [30.0 + i * 8.3, 45.0 - high + r * 6.0, 3.0, 3.0];
        rect(c, window, Mat::Win, 0.5);
        r += 1.0;
    }
}

fn coloured_panes(c: &mut Canvas) {
    const GLASS: [Mat; 6] = [
        Mat::Red,
        Mat::Yellow,
        Mat::Teal,
        Mat::Purple,
        Mat::Green,
        Mat::Orange,
    ];
    for i in 0..9usize {
        let x = i as f64 * 8.3;
        rect(c, [28.0 + x, 7.0, 7.9, 7.0], GLASS[i % 6], 0.58);
        rect(c, [27.8 + x, 7.0, 0.8, 7.0], Mat::Dark, 0.3);
    }
}

// A small table with a guest on either side.
#[derive(Clone, Copy)]
struct Table {
    x: f64,
    z: f64,
    guests: [Guest; 2],
    food: fn(&mut Canvas, &Scene, [f64; 3]),
}

#[derive(Clone, Copy)]
struct Guest {
    id: &'static str,
    who: &'static str,
    trousers: Mat,
    // -1 left of the table, 1 right of it.
    side: f64,
}

const fn guest(id: &'static str, who: &'static str, trousers: Mat, side: f64) -> Guest {
    Guest {
        id,
        who,
        trousers,
        side,
    }
}

const TABLES: [Table; 2] = [
    Table {
        x: 141.0,
        z: 0.92,
        guests: [
            guest("a-1", "takeda", Mat::Navy, -1.0),
            guest("a1", "matsumoto", Mat::Purple, 1.0),
        ],
        food: things::two_cups,
    },
    Table {
        x: 178.0,
        z: 0.56,
        guests: [
            guest("b-1", "sakura", Mat::Navy, -1.0),
            guest("b1", "kenta", Mat::Blue, 1.0),
        ],
        food: things::cup_and_cake,
    },
];

impl Table {
    // Where a guest's chair stands.
    fn chair(&self, side: f64) -> f64 {
        self.x + side * 15.0
    }
}

fn sitting(t: f64, table: &Table, guest: Guest) -> Folk {
    let at = [table.chair(guest.side), table.z];
    let k = seat_scale(GUEST_EYES, CAM.depth(at[0], at[1]));
    let hips = CAM.project([at[0], 69.0, at[1]]);
    let left = guest.side < 0.0;
    let folk = Folk {
        yaw: Some(guest.side * -0.4),
        look: [guest.side * -0.7, 0.1],
        trousers: Some(guest.trousers),
        talk: if left { Talk::Chatting } else { Talk::Silent },
        joy: if !left && (t + table.x) % 17.0 > 14.0 {
            Joy::Delighted
        } else {
            Joy::Calm
        },
        ..Folk::new(guest.id, guest.who, at)
    };
    seated(folk, hips, k)
}

fn people(scene: &Scene) -> Vec<Folk> {
    TABLES
        .iter()
        .flat_map(|table| table.guests.map(|g| sitting(scene.t, table, g)))
        .collect()
}

fn live<'a>(c: &mut Canvas, scene: &'a Scene, crowd: &'a Crowd) {
    pendulum_clock(c, scene);
    rainy_window(c, scene);
    let mut list = DrawList::default();
    for table in &TABLES {
        table_set(&mut list, scene, crowd, table);
    }
    list.add(CAM.depth(111.0, 0.95), move |c| sideboard(c, scene));
    list.paint(c);
    hanging_lamps(c, scene);
}

fn pendulum_clock(c: &mut Canvas, scene: &Scene) {
    let span = [170.0, 182.0];
    CAM.hang(c, Wall::Back(1.0), span, [14.0, 34.0], [14, 22], |c| {
        c.placed([226.5, 18.0], [7.0, 9.0], 0.84, |c| {
            things::clock(c, scene);
        });
    });
}

// Who passes outside, and the rain at night.
fn rainy_window(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("win");
    if scene.event("umbrella") < 0.0 && since >= 7.0 && c.light().sun {
        return;
    }
    let span = [0.84, 0.44];
    CAM.hang(c, Wall::Side(188.0), span, [20.0, 49.0], [74, 29], |c| {
        things::outside(c, scene);
    });
}

// Shadow, chairs, guests and the table itself.
fn table_set<'a>(
    list: &mut DrawList<'a>,
    scene: &'a Scene,
    crowd: &'a Crowd,
    table: &'static Table,
) {
    let (x, z) = (table.x, table.z);
    list.add(CAM.depth(x, z + 0.05), move |c| {
        CAM.floor_shadow(c, x, z, 14.0, 0.2);
    });
    for who in table.guests {
        let at = table.chair(who.side);
        list.add(CAM.depth(at, z + 0.03), move |c| chair(c, table, who.side));
        list.add(CAM.depth(at, z + 0.02), move |c| {
            crowd.draw(c, who.id);
            legs(c, table, who);
        });
    }
    list.add(CAM.depth(x, z - 0.03), move |c| {
        round_table(c, scene, table);
    });
}

// A bentwood chair.
fn chair(c: &mut Canvas, table: &Table, side: f64) {
    let (x, z) = (table.chair(side), table.z);
    CAM.floor_shadow(c, x, z, 9.0, 0.2);
    let q = 1.0 / CAM.depth(x, z);
    let (sx, sy) = CAM.project([x, 70.0, z]);
    let low = CAM.project([x, 80.0, z]).1;
    let (tx, ty) = CAM.project([table.x + side * 21.0, 52.0, z]);
    let (hx, hy) = CAM.project([table.x + side * 20.0, 70.0, z]);

    let bow = [tx, ty, hx, hy, hx + side * 1.4 * q, low];
    line(c, &bow, 1.7 * q, Mat::Wood, 0.34);
    let brace = [tx - side * 1.6 * q, ty + 5.0 * q, hx - side * 1.0 * q, hy];
    line(c, &brace, 1.0 * q, Mat::Wood, 0.46);
    let leg = [sx - side * 3.0 * q, sy, sx - side * 3.6 * q, low];
    line(c, &leg, 1.5 * q, Mat::Wood, 0.3);
    oval(c, [sx, sy + 0.8 * q, 6.6 * q, 1.7 * q], Mat::Wood, 0.5);
}

// Thighs to the table, shins down, feet on the floor.
fn legs(c: &mut Canvas, table: &Table, guest: Guest) {
    let (side, z, x) = (guest.side, table.z, table.chair(guest.side));
    let q = 1.0 / CAM.depth(x, z);
    let (gx, gy) = CAM.project([x, 69.0, z]);
    let cloth = guest.trousers;
    for (i, back) in [1.6, -0.4].into_iter().enumerate() {
        let n = i as f64;
        let knee = CAM.project([table.x + side * (6.4 + n * 1.6), 70.0, z]).0;
        let ky = gy + if i == 1 { 0.6 } else { -0.4 } * q;
        let foot = CAM.project([x, 80.0, z]).1 - back * 0.5 * q;
        let thigh = [gx - side * 1.0 * q, ky, knee, ky];
        line(c, &thigh, 4.6 * q, cloth, 0.42 + n * 0.1);
        let shin = [knee, ky, knee + side * 0.6 * q, foot - 1.6 * q];
        line(c, &shin, 3.2 * q, cloth, 0.38 + n * 0.1);
        let shoe = [knee - side * 1.0 * q, foot - 0.8 * q, 2.6 * q, 1.2 * q];
        oval(c, shoe, Mat::Dark, 0.3);
    }
}

// The pedestal table and what stands on it.
fn round_table(c: &mut Canvas, scene: &Scene, table: &Table) {
    let (x, z) = (table.x, table.z);
    let d = CAM.depth(x, z);
    let (cx, cy) = CAM.project([x, 63.0, z]);
    let (fx, fy) = CAM.project([x, 80.0, z]);
    line(c, &[cx, cy, fx, fy], 1.4 / d, Mat::Metal, 0.46);
    oval(c, [fx, fy, 5.0 / d, 1.6 / d], Mat::Metal, 0.4);
    oval(c, [cx, cy + 0.8, 12.0 / d, 3.6 / d], Mat::Wood, 0.4);
    oval(c, [cx, cy, 12.0 / d, 3.6 / d], Mat::White, 0.8);
    (table.food)(c, scene, [cx, cy, 1.0 / d]);
}

// The cabinet with the record player.
fn sideboard(c: &mut Canvas, scene: &Scene) {
    let body = Cuboid::new([100.0, 122.0], [56.0, 80.0], [0.84, 0.98], Mat::Wood, 0.5);
    CAM.cuboid(c, &body.edged());
    for x in [101.6, 111.6] {
        let (ax, ay) = CAM.project([x, 59.0, 0.84]);
        let (bx, by) = CAM.project([x + 9.0, 77.0, 0.84]);
        rect(c, [ax, ay, bx - ax, by - ay], Mat::Wood, 0.36);
        oval(c, [bx - 3.0, (ay + by) / 2.0, 1.0, 1.0], Mat::Yellow, 0.7);
    }
    let (x, y) = CAM.project([111.0, 55.0, 0.9]);
    c.placed([184.0, 60.0], [x, y], 1.1, |c| things::disc(c, scene));
}

fn hanging_lamps(c: &mut Canvas, scene: &Scene) {
    for (i, table) in TABLES.iter().enumerate() {
        let (cx, _) = CAM.project([table.x, 0.0, table.z]);
        let swing = scene.springs.lamp[i].x * 0.09;
        let k = 0.5 / CAM.depth(table.x, table.z);
        c.placed([0.0, 0.0], [cx, 0.0], k, |c| {
            let [u, v] = lamp(c, [0.0, -4.0], swing, 14.0, Mat::Teal);
            if !c.light().night {
                return;
            }
            c.glow([u - 30.0, v, u + 30.0, v + 60.0], |p, q| {
                (0.4 - (p - u).abs() / (8.0 + (q - v) * 0.5) * 0.36).clamp(0.0, 0.4)
            });
        });
    }
}
