//! The water-filled bamboo, the koi, the hanging scroll and the raccoon dog.

use super::*;

const TAU: f64 = std::f64::consts::TAU;
const FISH: [Mat; 3] = [Mat::Orange, Mat::White, Mat::Red];

// The seesaw of bamboo: it fills, tips and knocks.
pub(super) fn bamboo(c: &mut Canvas, scene: &Scene, bamboo: &Bamboo) {
    let (x0, y0) = (106.0, 64.0);
    let (sin, cos) = bamboo.tilt.sin_cos();
    let tilted = |x: f64, y: f64| (x0 + x * cos - y * sin, y0 + x * sin + y * cos);
    rect(c, [x0 - 1.0, y0, 2.4, 13.0], Mat::Wood, 0.4);
    #[rustfmt::skip]
    let tube = [-9.0, -1.8, 12.0, -1.8, 9.0, 1.8, -9.0, 1.8];
    c.fill(&[tube], paint(Mat::Green, 0.56).on(0), &tilted);
    for x in [-3.0, 4.0] {
        let knot = [x, -1.8, x, 1.8];
        c.stroke(&knot, 0.8, paint(Mat::Green, 0.36).on(0), &tilted);
    }
    line(c, &[94.0, 57.0, 98.0, 57.4], 1.6, Mat::Green, 0.5);

    let cycle = bamboo.cycle;
    if cycle > 0.9 {
        let drop = 62.0 + (scene.t * 20.0).sin() * 0.4;
        line(c, &[98.0, 58.0, 98.4, drop], 0.7, Mat::Cyan, 0.85);
    }
    if cycle > 0.15 && cycle < 0.7 {
        for i in 0..3 {
            let i = f64::from(i);
            let pour = [116.0 + i, 69.0, 117.0 + i * 1.4, 75.0];
            line(c, &pour, 0.7, Mat::Cyan, 0.9);
        }
    }
    if cycle > 0.9 && cycle < 1.9 {
        c.say("コン", 91.0, 36.0);
    }
}

// Rings on the water.
pub(super) fn rings(c: &mut Canvas, scene: &Scene, bamboo: &Bamboo) {
    let spread = if bamboo.knock < 1.8 {
        bamboo.knock * 0.6
    } else {
        scene.t * 0.3
    };
    for i in 0..2 {
        let p = spread - f64::from(i) * 0.3;
        if !(p > 0.0 && p < 1.0) {
            continue;
        }
        let ring: Vec<f64> = (0..=16)
            .flat_map(|k| {
                let a = f64::from(k) / 16.0 * TAU;
                let x = 120.0 + a.cos() * p * 22.0;
                let y = 79.0 + a.sin() * p * 5.0;
                [x.clamp(111.0, 153.0), y.clamp(75.4, 84.6)]
            })
            .collect();
        line(c, &ring, 0.5, Mat::Cyan, 0.8 - p * 0.3);
    }
}

// One koi's place on its round and which way it heads.
struct Koi {
    x: f64,
    y: f64,
    dx: f64,
}

impl Koi {
    fn at(i: usize, way: f64, [x, y]: [f64; 2], [rx, ry]: [f64; 2]) -> Self {
        let n = i as f64;
        let a = way * (1.0 + n * 0.2) + n * 2.1;
        Self {
            x: x + a.cos() * rx,
            y: y + a.sin() * ry,
            dx: -a.sin(),
        }
    }
}

// How far up the first koi jumps after a poke, 0..1.
fn leap(i: usize, since: f64) -> f64 {
    if since < 1.6 && i == 0 {
        (since / 1.6 * PI).sin()
    } else {
        0.0
    }
}

// The shoal of the pond's near side; its first fish jumps and splashes.
pub(super) fn jumping_koi(c: &mut Canvas, scene: &Scene, way: f64) {
    let since = scene.since("koi");
    for (i, mat) in FISH.into_iter().enumerate() {
        let Koi { x, y, dx } = Koi::at(i, way, [133.0, 80.0], [14.0, 3.2]);
        let y = y - leap(i, since) * 22.0;
        oval(c, [x, y, 3.2, 1.6], mat, 0.62);
        let spot = if i == 1 { Mat::Red } else { Mat::White };
        oval(c, [x + dx * 1.4, y - 0.4, 1.3, 1.0], spot, 0.8);
        let flick = (scene.t * 9.0 + i as f64).sin() * 1.0;
        #[rustfmt::skip]
        let tail = [
            x - dx * 2.6, y, x - dx * 6.0, y - 1.6 + flick, x - dx * 6.0, y + 1.6 + flick,
        ];
        area(c, &tail, mat, 0.5);
        if since > 1.5 && since < 2.2 && i == 0 {
            splash(c, x, y);
        }
    }
}

fn splash(c: &mut Canvas, x: f64, y: f64) {
    for k in 0..5 {
        let off = f64::from(k) - 2.0;
        let drop = [
            x + off * 2.0,
            y - 2.0,
            x + off * 3.4,
            y - 7.0 + off.abs() * 1.6,
        ];
        line(c, &drop, 0.7, Mat::White, 0.95);
    }
}

// The shoal further out.
pub(super) fn koi(c: &mut Canvas, scene: &Scene, way: f64) {
    let since = scene.since("koi");
    for (i, mat) in FISH.into_iter().enumerate() {
        let Koi { x, y, dx } = Koi::at(i, way, [120.0, 64.0], [15.0, 2.6]);
        let y = y - leap(i, since) * 20.0;
        oval(c, [x, y, 3.0, 1.4], mat, 0.62);
        let spot = if i == 1 { Mat::Red } else { Mat::White };
        oval(c, [x + dx * 1.4, y - 0.4, 1.2, 0.9], spot, 0.8);
        let flick = (scene.t * 9.0 + i as f64).sin();
        #[rustfmt::skip]
        let tail = [
            x - dx * 2.6, y, x - dx * 5.4, y - 1.5 + flick, x - dx * 5.4, y + 1.5 + flick,
        ];
        area(c, &tail, mat, 0.5);
    }
}

// The scroll swings; poked, a dragon climbs out of its letters.
pub(super) fn scroll(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("scroll");
    let a = scene.springs.cloth.x * 1.3;
    let swung = |x: f64, y: f64| (x + a * (y - 16.0) / 42.0, y);
    #[rustfmt::skip]
    let mount = [173.0, 17.0, 191.0, 17.0, 191.0, 56.0, 173.0, 56.0];
    c.fill(&[mount], paint(Mat::Navy, 0.5).on(0), &swung);
    #[rustfmt::skip]
    let sheet = [175.0, 21.0, 189.0, 21.0, 189.0, 52.0, 175.0, 52.0];
    c.fill(&[sheet], paint(Mat::White, 0.9).on(0), &swung);
    line(c, &[172.0, 16.6, 192.0, 16.6], 1.4, Mat::Wood, 0.4);
    let rod = [171.6, 57.0, 192.4, 57.0];
    c.stroke(&rod, 1.6, paint(Mat::Wood, 0.4).on(0), &swung);

    if since < 7.0 {
        dragon(c, since, a);
        return;
    }
    let ink = paint(Mat::Ink, 0.5);
    c.text("花", 177.0 + a * 0.4, 22.0, 10.0, ink);
    c.text("月", 177.0 + a * 0.7, 34.0, 10.0, ink);
    let seal = [185.0 + a * 0.8, 46.0, 3.0, 3.0];
    rect(c, seal, Mat::Red, 0.5);
}

fn dragon(c: &mut Canvas, since: f64, a: f64) {
    let swung = |x: f64, y: f64| (x + a * (y - 16.0) / 42.0, y);
    let body: Vec<f64> = (0..14)
        .flat_map(|k| {
            let k = f64::from(k);
            let x = 182.0 + (k * 0.7 + since * 4.0).sin() * 4.4;
            [x, 50.0 - k * 2.0 * since.clamp(0.0, 1.0)]
        })
        .collect();
    c.stroke(&body, 2.0, paint(Mat::Leaf, 0.5).on(0), &swung);

    let (hx, hy) = (body[body.len() - 2], body[body.len() - 1]);
    let head = [hx, hy, 2.8, 2.2];
    c.oval(head, paint(Mat::Leaf, 0.62).on(0), &swung);
    let eye = hx - 1.0 + a * (hy - 16.0) / 42.0;
    point(c, eye, hy - 0.6, Mat::Red, 0.7);
    for [from, to] in [[0.0, -2.0], [1.0, 3.0]] {
        let horn = [hx + from, hy - 1.6, hx + to, hy - 4.0];
        c.stroke(&horn, 0.6, paint(Mat::Yellow, 0.7).on(0), &swung);
    }
}

// The raccoon dog of stone; poked, he drums on his belly.
pub(super) fn tanuki(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("tanuki");
    let drums = since < 6.0;
    let b = if drums {
        (since * 8.0).sin().abs()
    } else {
        0.0
    };
    let (x, y) = (218.0, 98.0);
    oval(c, [x, y - 9.0, 9.0, 9.0 + b * 0.5], Mat::Wood, 0.5);
    oval(c, [x, y - 8.0, 6.0, 6.6 + b * 0.6], Mat::Cream, 0.82);
    oval(c, [x - 5.0, y - 0.4, 3.4, 1.8], Mat::Wood, 0.4);
    oval(c, [x + 5.0, y - 0.4, 3.4, 1.8], Mat::Wood, 0.4);
    tanuki_head(c, [x, y], b);
    for s in [-1.0, 1.0] {
        let turn = if s > 0.0 { PI } else { 0.0 };
        let u = if drums {
            (since * 8.0 + turn).sin() * 3.0
        } else {
            0.0
        };
        let (reach, high) = if drums { (5.0, 9.0 + u) } else { (8.0, 5.0) };
        let arm = [
            x + s * 8.0,
            y - 14.0,
            x + s * 10.0,
            y - 9.0,
            x + s * reach,
            y - high,
        ];
        line(c, &arm, 2.4, Mat::Wood, 0.44);
    }
    if !drums {
        return;
    }
    let beat = (since * 2.6).floor() % 2.0;
    c.say("ポン", 186.0 - beat * 4.0, 58.0 + beat * 3.0);
    #[rustfmt::skip]
    let leaf = [x + 3.0, y - 31.0 - b, x + 8.0, y - 34.0 - b, x + 5.0, y - 29.0 - b];
    area(c, &leaf, Mat::Leaf, 0.7);
}

fn tanuki_head(c: &mut Canvas, [x, y]: [f64; 2], b: f64) {
    oval(c, [x, y - 22.0 - b, 6.6, 5.8], Mat::Wood, 0.56);
    oval(c, [x - 2.8, y - 22.0 - b, 2.4, 2.0], Mat::Dark, 0.3);
    oval(c, [x + 2.8, y - 22.0 - b, 2.4, 2.0], Mat::Dark, 0.3);
    oval(c, [x - 2.4, y - 22.2 - b, 0.9, 1.0], Mat::White, 1.0);
    oval(c, [x + 2.6, y - 22.2 - b, 0.9, 1.0], Mat::White, 1.0);
    oval(c, [x, y - 19.0 - b, 2.0, 1.4], Mat::Cream, 0.85);
    point(c, x, y - 19.8 - b, Mat::Ink, 0.5);
    oval(c, [x - 5.0, y - 27.0 - b, 1.8, 1.8], Mat::Wood, 0.46);
    oval(c, [x + 5.0, y - 27.0 - b, 1.8, 1.8], Mat::Wood, 0.46);
    #[rustfmt::skip]
    let hat = [x - 11.0, y - 25.0 - b, x, y - 33.0 - b, x + 11.0, y - 25.0 - b];
    area(c, &hat, Mat::Yellow, 0.46);
    let brim = [x - 9.0, y - 26.0 - b, x + 9.0, y - 26.0 - b];
    line(c, &brim, 0.7, Mat::Wood, 0.5);
}
