//! The stalls: awning, light, sign, wares and who sells them. Everything in tenths of a
//! metre from the stall's foot.

use super::*;
use crate::pixel::crowd::Talk;
use crate::pixel::math::round;
use crate::pixel::places::props::{steam, wave};

// Eye height of a stall's keeper in the stall's units.
const KEEPER_EYES: f64 = 16.4;

// Draws what lies on the counter at `[x, y]`, `k` dots to a unit.
type Wares = fn(&mut Canvas, &Scene, [f64; 3]);

pub(super) struct Stall {
    // Metres across and away, the width in the stall's units.
    pub(super) x: f64,
    pub(super) d: f64,
    width: f64,
    name: &'static str,
    cloth: Mat,
    wares: Wares,
    id: &'static str,
    who: &'static str,
    // How far the keeper stands from the middle.
    aside: f64,
    look: [f64; 2],
    talk: Talk,
    sleeve: Option<Mat>,
}

pub(super) const STALLS: [Stall; 3] = [
    Stall {
        x: -3.9,
        d: 13.4,
        width: 26.0,
        name: "たこやき",
        cloth: Mat::Orange,
        wares: takoyaki,
        id: "s1",
        who: "takeda",
        aside: 3.0,
        look: [0.5, 0.4],
        talk: Talk::Chatting,
        sleeve: Some(Mat::Red),
    },
    Stall {
        x: -9.3,
        d: 13.0,
        width: 30.0,
        name: "わたあめ",
        cloth: Mat::Purple,
        wares: cotton_candy,
        id: "s2",
        who: "nakajima",
        aside: 0.0,
        look: [0.6, 0.0],
        talk: Talk::Silent,
        sleeve: None,
    },
    Stall {
        x: 4.15,
        d: 12.0,
        width: 26.0,
        name: "お面",
        cloth: Mat::Red,
        wares: apples,
        id: "s3",
        who: "kimura",
        aside: 0.0,
        look: [-0.5, 0.1],
        talk: Talk::Silent,
        sleeve: Some(Mat::Cyan),
    },
];

impl Stall {
    // Dots to a unit of the stall.
    fn scale(&self) -> f64 {
        19.0 / self.d
    }

    pub(super) fn keeper(&self) -> Folk {
        let (x, y) = spot(self.x, 0.0, self.d);
        let k = self.scale();
        Folk {
            screen: Some([
                x + self.aside * k,
                y + 1.0,
                seat_scale(KEEPER_EYES * k, 1.0),
            ]),
            look: self.look,
            talk: self.talk,
            sleeve: self.sleeve,
            ..Folk::new(self.id, self.who, [0.0, 1.0])
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, scene: &Scene, crowd: &Crowd) {
        let (x, y) = spot(self.x, 0.0, self.d);
        let k = self.scale();
        let half = self.width / 2.0 * k;
        let up = |h: f64| y - h * k;

        rect(
            c,
            [x - half, up(24.0), 2.0 * half, 24.0 * k],
            Mat::Wood,
            0.36,
        );
        let inner = [x - half + 2.0 * k, up(22.0), 2.0 * half - 4.0 * k, 14.0 * k];
        rect(c, inner, Mat::Lit, 0.72);
        crowd.draw(c, self.id);
        self.counter(c, [x, y, k]);
        (self.wares)(c, scene, [x, up(9.0), k]);
        for s in [-1.0, 1.0] {
            let post = [x + s * half - k * 0.5, up(27.0), k, 27.0 * k];
            rect(c, post, Mat::Wood, 0.6);
        }
        self.awning(c, scene, [x, y, k]);
        self.sign(c, [x, y, k]);
        if c.light().night {
            c.glow(
                [x - half - 6.0, up(24.0), x + half + 6.0, y + 4.0],
                |p, _| (0.3 - (p - x).abs() / half * 0.16).clamp(0.0, 0.3),
            );
        }
    }

    // The counter with its striped cloth.
    fn counter(&self, c: &mut Canvas, [x, y, k]: [f64; 3]) {
        let half = self.width / 2.0 * k;
        let up = |h: f64| y - h * k;
        let top = [x - half - k, up(9.0), 2.0 * half + 2.0 * k, 1.6 * k];
        rect(c, top, Mat::Wood, 0.8);
        rect(c, [x - half, up(7.6), 2.0 * half, 7.6 * k], Mat::Wood, 0.46);
        let mut i = 0.0;
        while i < self.width / 4.0 {
            let stripe = [x - half + i * 4.0 * k, up(6.6), 2.0 * k, 6.0 * k];
            rect(c, stripe, self.cloth, 0.46);
            i += 1.0;
        }
    }

    // Scallops that move in the wind.
    fn awning(&self, c: &mut Canvas, scene: &Scene, [x, y, k]: [f64; 3]) {
        let half = self.width / 2.0 * k;
        let up = |h: f64| y - h * k;
        let count = round(self.width / 4.0);
        let q = 2.0 * half / count;
        let mut i = 0.0;
        while i < count {
            let u = x - half + i * q;
            let g = scene.springs.cloth.x * 0.6 + wave(i, scene.t, 0.25);
            #[rustfmt::skip]
            let flap = [
                u, up(30.0), u + q, up(30.0), u + q * 1.02 + g * 0.2, up(25.0) + g * 0.3,
                u + q / 2.0 + g * 0.2, up(23.4) + g * 0.3, u + g * 0.2, up(25.0) + g * 0.3,
            ];
            let mat = if i % 2.0 != 0.0 {
                Mat::White
            } else {
                self.cloth
            };
            area(c, &flap, mat, 0.64);
            i += 1.0;
        }
    }

    fn sign(&self, c: &mut Canvas, [x, y, k]: [f64; 3]) {
        let up = |h: f64| y - h * k;
        let wide = self.name.chars().count() as f64 * 6.6 * k;
        let board = [x - wide / 2.0 - 1.4 * k, up(38.0), wide + 2.8 * k, 7.8 * k];
        rect(c, board, Mat::Wood, 0.5);
        let paper = [x - wide / 2.0 - k, up(37.6), wide + 2.0 * k, 7.0 * k];
        rect(c, paper, Mat::White, 0.95);
        let ink = paint(Mat::Red, 0.45);
        c.text(self.name, x - wide / 2.0, up(37.8), 6.6 * k, ink);
    }
}

// Octopus balls on the hot plate.
fn takoyaki(c: &mut Canvas, scene: &Scene, [x, y, k]: [f64; 3]) {
    let plate = [x - 9.0 * k, y - 1.4 * k, 18.0 * k, 1.6 * k];
    rect(c, plate, Mat::Dark, 0.34);
    for i in 0..7 {
        let at = x - 7.6 * k + f64::from(i) * 2.5 * k;
        oval(c, [at, y - 1.7 * k, 1.1 * k, k], Mat::Orange, 0.58);
    }
    steam(c, scene.t, [x - 3.0, y - 3.0], scene.wind, 3);
}

fn cotton_candy(c: &mut Canvas, _: &Scene, [x, y, k]: [f64; 3]) {
    let sugar = [Mat::White, Mat::Purple, Mat::Cyan, Mat::White];
    for (i, mat) in sugar.into_iter().enumerate() {
        let u = x - 10.0 * k + i as f64 * 6.6 * k;
        line(c, &[u, y, u, y - 4.0 * k], 0.8, Mat::Wood, 0.7);
        oval(c, [u, y - 6.0 * k, 2.6 * k, 2.6 * k], mat, 0.8);
    }
}

// Candied apples before the mask seller.
fn apples(c: &mut Canvas, _: &Scene, [x, y, k]: [f64; 3]) {
    for i in 0..5 {
        let u = x - 11.0 * k + f64::from(i) * 5.4 * k;
        line(c, &[u, y, u, y - 3.4 * k], 0.8, Mat::Wood, 0.7);
        oval(c, [u, y - 4.4 * k, 1.6 * k, 1.6 * k], Mat::Red, 0.6);
    }
}
