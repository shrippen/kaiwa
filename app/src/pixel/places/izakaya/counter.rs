//! The counter, what stands on it and the barrel at its end.

use super::*;
use crate::pixel::canvas::flat;
use crate::pixel::places::props::{bowl, steam};

// The counter's top: its height and its two edges.
const TOP: f64 = 53.0;
const EDGES: [f64; 2] = [140.0, 168.0];
const NEAR_END: f64 = 0.19;
const FAR_END: f64 = 0.97;

// A long board from the door to our plate.
pub(super) fn board(c: &mut Canvas) {
    let [a, b] = EDGES;
    let p = |x, y, z| {
        let (x, y) = CAM.project([x, y, z]);
        [x, y]
    };
    let front = [
        p(a, TOP, FAR_END),
        p(a, TOP, NEAR_END),
        p(a, 84.0, NEAR_END),
        p(a, 84.0, FAR_END),
    ];
    area(c, front.as_flattened(), Mat::Wood, 0.4);
    for i in 0..16 {
        let z = 1.0 / (1.0 / FAR_END + f64::from(i) * 0.2);
        let seam = [p(a, TOP + 2.0, z), p(a, 84.0, z)];
        line(c, seam.as_flattened(), 0.6, Mat::Wood, 0.3);
    }

    let top = [
        p(a, TOP, FAR_END),
        p(b, TOP, FAR_END),
        p(b, TOP, NEAR_END),
        p(a, TOP, NEAR_END),
    ];
    let grain = |x: f64, y: f64| 0.7 + ((x - 162.0) / (y - 34.0 + 0.1) * 30.0).sin() * 0.03;
    c.fill(&[top.as_flattened()], paint(Mat::Wood, grain), &flat);
    let lip = [p(a, TOP, FAR_END), p(a, TOP, NEAR_END)];
    line(c, lip.as_flattened(), 1.6, Mat::Wood, 0.86);
}

// Stands a thing on the counter, as large as its depth asks.
fn set(c: &mut Canvas, [x, z]: [f64; 2], draw: impl FnOnce(&mut Canvas)) {
    let (u, v) = CAM.project([x, TOP, z]);
    c.placed([0.0, 0.0], [u, v], 1.0 / z, draw);
}

// Far to near: the others' food, the grill, then our beer, skewers, beans and the cat.
pub(super) fn dishes(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    set(c, [146.0, 0.9], |c| beer(c, t, 0.0));
    set(c, [152.0, 0.92], |c| {
        bowl(c, [0.0, 0.0], 0.8, Mat::Blue, Mat::Green);
    });
    set(c, [158.0, 0.84], fish);
    set(c, [157.0, 0.56], |c| grill(c, scene));
    let (x, y) = CAM.project([157.0, TOP, 0.56]);
    steam(c, t, [x, y - 20.0], scene.wind, 4);

    let since = scene.since("beer");
    let foam = if since < 5.0 {
        (since / 5.0 * PI).sin() * 1.4
    } else {
        0.0
    };
    set(c, [146.6, 0.34], |c| beer(c, t, foam));
    set(c, [155.0, 0.32], skewers);
    set(c, [150.0, 0.47], beans);
    set(c, [168.0, 0.4], |c| waving_cat(c, scene));
}

// A glass with rising bubbles; `over` lets the foam run down.
fn beer(c: &mut Canvas, t: f64, over: f64) {
    let lit = |x: f64, _| 0.7 + if x < -1.0 { 0.1 } else { 0.0 };
    rect(c, [-2.4, -7.0, 5.0, 7.0], Mat::Yellow, lit);
    rect(c, [-2.4, -0.8, 5.0, 0.8], Mat::Orange, 0.5);
    for i in 0..3 {
        let i = f64::from(i);
        let rise = (t * 1.6 + i * 1.7) % 5.0;
        point(c, -1.4 + i * 1.3, -1.0 - rise, Mat::White, 1.0);
    }
    oval(c, [0.0, -7.4, 3.0, 1.5 + over], Mat::White, 0.96);
    if over != 0.0 {
        for x in [-2.6, 0.4, 2.4] {
            rect(c, [x, -7.0, 1.0, over * 3.0], Mat::White, 0.95);
        }
    }
    #[rustfmt::skip]
    let handle = [2.6, -6.0, 4.6, -5.4, 4.6, -2.4, 2.6, -1.8];
    line(c, &handle, 0.9, Mat::Glass, 0.86);
}

fn fish(c: &mut Canvas) {
    oval(c, [0.0, -0.4, 5.0, 1.3], Mat::White, 0.9);
    for i in 0..3 {
        let i = f64::from(i);
        let slice = [-3.0, -1.0 - i * 0.7, 3.0, -1.4 - i * 0.7];
        line(c, &slice, 1.0, Mat::Wood, 0.5 + i * 0.06);
    }
}

// Skewers over glowing coals; they flare up now and then.
fn grill(c: &mut Canvas, scene: &Scene) {
    let t = scene.t;
    rect(c, [-8.0, -6.0, 17.0, 6.0], Mat::Dark, 0.4);
    let coals = 0.6 + (t * 2.4).sin() * 0.1;
    rect(c, [-8.0, -6.6, 17.0, 1.4], Mat::Red, coals);
    for i in 0..5 {
        let x = -6.4 + f64::from(i) * 3.4;
        for q in 0..3 {
            let mat = if q == 1 { Mat::Leaf } else { Mat::Orange };
            oval(c, [x, -7.6 - f64::from(q) * 1.5, 1.2, 0.8], mat, 0.5);
        }
        line(c, &[x, -6.4, x, -12.6], 0.4, Mat::Wood, 0.8);
    }

    let (flame, since) = (scene.event("flame"), scene.since("grill"));
    let hit = since < 4.0;
    if flame < 0.0 && !hit {
        return;
    }
    let size = if hit {
        1.0 - since / 4.0
    } else {
        (flame / FLAME_S * PI).sin()
    };
    for i in 0..6 {
        let mat = if i % 2 != 0 { Mat::Orange } else { Mat::Yellow };
        let i = f64::from(i);
        let x = -6.0 + i * 2.6;
        let h = (5.0 + (t * 7.0 + i * 2.0).sin() * 2.0) * size;
        area(c, &[x - 1.6, -7.0, x, -7.0 - h, x + 1.6, -7.0], mat, 0.8);
    }
}

// Our two skewers on their plate.
fn skewers(c: &mut Canvas) {
    oval(c, [0.0, 0.2, 7.6, 2.8], Mat::Navy, 0.46);
    oval(c, [0.0, -0.3, 6.8, 2.3], Mat::Navy, 0.66);
    for i in 0..2 {
        let y = -1.5 + f64::from(i) * 2.1;
        line(c, &[-6.6, y + 0.6, 6.4, y - 0.5], 0.4, Mat::Wood, 0.9);
        for q in 0..5 {
            let (mat, light) = if q % 2 != 0 {
                (Mat::Leaf, 0.6)
            } else {
                (Mat::Orange, 0.5)
            };
            let q = f64::from(q);
            let piece = [-3.0 + q * 1.8, y + 0.3 - q * 0.16, 0.85, 0.8];
            oval(c, piece, mat, light);
        }
    }
}

// Green beans in a bowl.
fn beans(c: &mut Canvas) {
    bowl(c, [0.0, 0.0], 0.9, Mat::Red, Mat::Green);
    for i in 0..5 {
        let high = f64::from(i % 2);
        let i = f64::from(i);
        let pod = [-2.4 + i, -3.4 - high, -1.0 + i, -4.4 - high * 0.6];
        line(c, &pod, 0.9, Mat::Green, 0.6 + i * 0.04);
    }
}

// The waving cat; poked, it beckons faster and speaks.
fn waving_cat(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("neko");
    let pace = if since < 6.0 { 9.0 } else { 1.6 };
    let a = (scene.t * pace).sin();
    oval(c, [0.0, -3.2, 3.4, 3.4], Mat::White, 0.92);
    oval(c, [0.0, -8.0, 3.0, 2.6], Mat::White, 0.96);
    for s in [-1.0, 1.0] {
        let ear = [s * 2.8, -8.6, s * 2.4, -11.6, s * 0.7, -10.0];
        area(c, &ear, Mat::White, 0.9);
        point(c, s * 1.2, -8.2, Mat::Ink, 0.5);
    }
    point(c, 0.0, -7.4, Mat::Red, 0.6);
    rect(c, [-2.6, -5.8, 5.2, 0.9], Mat::Red, 0.5);
    oval(c, [0.0, -4.6, 0.8, 0.8], Mat::Yellow, 0.8);
    oval(c, [0.0, -2.0, 1.7, 1.5], Mat::Yellow, 0.7);
    #[rustfmt::skip]
    let paw = [2.6, -5.0, 3.6, -8.0 - a * 0.8, 3.1 + a * 0.3, -10.0 - a * 1.0];
    line(c, &paw, 1.5, Mat::White, 0.9);
    if since < 6.0 {
        c.say("にゃ", 0.0, -16.0);
    }
}

// A straw-wrapped barrel of sake at the end of the counter.
pub(super) fn barrel(c: &mut Canvas) {
    let (x, y) = CAM.project([188.0, 62.0, 0.46]);
    for cell in c.cells([x - 17.0, y, x + 17.0, 124.0]) {
        let belly = 15.4 + (((cell.y - y) / 44.0).clamp(0.0, 1.0) * PI).sin() * 1.6;
        if (cell.x - x).abs() > belly {
            continue;
        }
        let rope = if (cell.y - y).floor() % 12.0 < 2.0 {
            0.22
        } else {
            0.0
        };
        let light = 0.7 - ((cell.x - x) / belly).powi(2) * 0.26 - rope;
        c.stamp(cell.k, paint(Mat::Cream, light).on(0), cell.x, cell.y);
    }
    oval(c, [x, y, 15.4, 3.4], Mat::Wood, 0.7);
    oval(c, [x, y - 0.4, 13.6, 2.6], Mat::Wood, 0.56);
    rect(c, [x - 9.0, y + 8.0, 18.0, 18.0], Mat::White, 0.96);
    c.text("寿", x - 8.0, y + 8.0, 16.0, paint(Mat::Red, 0.45));
}
