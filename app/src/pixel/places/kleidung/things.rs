//! The doll, the rail, the price tag, the mirror and the table before us.

use super::*;
use crate::pixel::space::Cuboid;

// How a garment on a hanger is cut.
#[derive(Clone, Copy)]
pub(super) enum Cut {
    Dress,
    Shirt,
    Coat,
}

// A garment on a hanger, its hook at (0, 0); one unit is a dot at the back wall.
#[derive(Clone, Copy)]
pub(super) struct Gown {
    pub(super) mat: Mat,
    pub(super) light: f64,
    // Width and length.
    pub(super) size: [f64; 2],
    // How far the hem swings aside.
    pub(super) swing: f64,
    pub(super) cut: Cut,
}

impl Gown {
    pub(super) fn draw(self, c: &mut Canvas) {
        let [w, _] = self.size;
        line(c, &[0.0, 0.0, 0.0, 1.6], 0.6, Mat::Metal, 0.8);
        let hanger = [-w * 0.42, 3.0, 0.0, 1.4, w * 0.42, 3.0];
        line(c, &hanger, 0.7, Mat::Wood, 0.5);
        match self.cut {
            Cut::Coat => self.coat(c),
            Cut::Dress => self.dress(c),
            Cut::Shirt => self.shirt(c),
        }
    }

    // Fills an outline, lighter down the middle and darker at the hem.
    fn cloth(self, c: &mut Canvas, outline: &[f64]) {
        let [w, h] = self.size;
        let shade = move |x: f64, y: f64| {
            let middle = if x.abs() < w * 0.16 { 0.05 } else { -0.03 };
            self.light + middle - if y > h * 0.8 { 0.05 } else { 0.0 }
        };
        c.fill(&[outline], paint(self.mat, shade), &flat);
    }

    fn coat(self, c: &mut Canvas) {
        let ([w, h], a) = (self.size, self.swing);
        #[rustfmt::skip]
        self.cloth(c, &[-w * 0.5, 3.0, w * 0.5, 3.0, w * 0.56 + a, h, -w * 0.56 + a, h]);
        for s in [-1.0, 1.0] {
            #[rustfmt::skip]
            let sleeve = [
                s * w * 0.5, 3.0, s * w * 0.72 + a * 0.6, h * 0.66,
                s * w * 0.5 + a * 0.6, h * 0.68,
            ];
            area(c, &sleeve, self.mat, self.light - 0.1);
        }
        line(c, &[0.0, 4.0, a, h], 0.6, self.mat, self.light - 0.2);
    }

    fn dress(self, c: &mut Canvas) {
        let ([w, h], a) = (self.size, self.swing);
        #[rustfmt::skip]
        self.cloth(c, &[
            -w * 0.36, 3.0, w * 0.36, 3.0, w * 0.28 + a * 0.4, h * 0.4, w * 0.62 + a, h,
            -w * 0.62 + a, h, -w * 0.28 + a * 0.4, h * 0.4,
        ]);
    }

    fn shirt(self, c: &mut Canvas) {
        let ([w, h], a) = (self.size, self.swing);
        #[rustfmt::skip]
        self.cloth(c, &[
            -w * 0.5, 3.0, w * 0.5, 3.0, w * 0.74, 9.0, w * 0.5, 10.4, w * 0.42 + a, h,
            -w * 0.42 + a, h, -w * 0.5, 10.4, -w * 0.74, 9.0,
        ]);
        let collar = [0.0, 3.4, w * 0.16, 1.2];
        oval(c, collar, self.mat, self.light - 0.16);
    }
}

// The doll in the window; touched, it waves.
pub(super) fn doll(c: &mut Canvas, scene: &Scene) {
    let (x, floor) = CAM.project([106.0, 84.0, 0.94]);
    oval(c, [x, floor - 1.0, 7.0, 1.8], Mat::Metal, 0.5);
    rect(c, [x - 0.8, floor - 22.0, 1.6, 21.0], Mat::Metal, 0.6);
    let y = floor - 22.0;
    let since = scene.since("doll");
    let q = if since < 7.0 {
        (since.clamp(0.0, 7.0) / 7.0 * PI).sin()
    } else {
        0.0
    };

    #[rustfmt::skip]
    let dress = [
        x - 6.0, y - 25.0, x + 6.0, y - 25.0, x + 4.6, y - 13.0, x + 8.6, y + 5.0,
        x - 8.6, y + 5.0, x - 4.6, y - 13.0,
    ];
    let side = move |u: f64, _| 0.6 - (u - x) * 0.012;
    c.fill(&[dress], paint(Mat::Cyan, side), &flat);
    rect(c, [x - 4.8, y - 14.0, 9.6, 2.0], Mat::Navy, 0.56);
    #[rustfmt::skip]
    let waving = [x - 6.0, y - 23.0, x - 9.0, y - 13.0, x - 6.0 - q * 4.0, y - 6.0 - q * 16.0];
    line(c, &waving, 2.2, Mat::Cream, 0.7);
    let resting = [x + 6.0, y - 23.0, x + 9.0, y - 13.0, x + 6.0, y - 6.0];
    line(c, &resting, 2.2, Mat::Cream, 0.66);
    doll_head(c, [x, y], q);
}

// Neck, face and hat above the doll's shoulders at `(x, y)`.
fn doll_head(c: &mut Canvas, [x, y]: [f64; 2], q: f64) {
    rect(c, [x - 1.4, y - 28.0, 2.8, 4.0], Mat::Cream, 0.7);
    let side = move |u: f64, _| 0.78 - (u - x) * 0.02;
    let face = [x + q * 1.6, y - 32.0, 4.0, 4.8];
    c.oval(face, paint(Mat::Cream, side), &flat);
    oval(c, [x, y - 35.0, 6.0, 2.0], Mat::Navy, 0.6);
    oval(c, [x, y - 37.0, 3.8, 2.8], Mat::Navy, 0.66);
}

// The rail on the left, clothes in the order of the rainbow, from far to near.
pub(super) fn rail<'a>(list: &mut DrawList<'a>, scene: &'a Scene) {
    const COLOURS: [Mat; 7] = [
        Mat::Purple,
        Mat::Red,
        Mat::Orange,
        Mat::Yellow,
        Mat::Green,
        Mat::Teal,
        Mat::Blue,
    ];
    const CUTS: [Cut; 3] = [Cut::Dress, Cut::Shirt, Cut::Coat];
    const LENGTHS: [f64; 3] = [30.0, 24.0, 33.0];
    list.add(0.93, pole);
    for i in 0..COLOURS.len() * 2 {
        let n = i as f64;
        let z = 0.92 - n * 0.042;
        list.add(z, move |c| {
            let (x, y) = CAM.project([72.0, 26.0, z]);
            CAM.floor_shadow(c, 72.0, z, 5.0, 0.12);
            let gown = Gown {
                mat: COLOURS[i / 2],
                light: 0.5 + (i % 2) as f64 * 0.08,
                size: [11.0, LENGTHS[i % 3]],
                swing: scene.springs.cloth.x * 0.8 + (scene.t * 0.8 + n).sin() * 0.15,
                cut: CUTS[i % 3],
            };
            c.placed([0.0, 0.0], [x, y], 1.0 / z, |c| gown.draw(c));
        });
    }
}

fn pole(c: &mut Canvas) {
    let (ax, ay) = CAM.project([72.0, 26.0, 0.93]);
    let (bx, by) = CAM.project([72.0, 26.0, 0.3]);
    line(c, &[ax, ay, bx, by], 1.4, Mat::Metal, 0.7);
    let (qx, qy) = CAM.project([72.0, 84.0, 0.93]);
    line(c, &[ax, ay, qx, qy], 1.6, Mat::Metal, 0.6);
    oval(c, [qx, qy, 3.4, 1.2], Mat::Metal, 0.5);
}

// One price tag dances when touched and turns into a sale.
pub(super) fn price_tag(c: &mut Canvas, scene: &Scene) {
    let (x, y) = CAM.project([80.0, 40.0, 0.62]);
    let since = scene.since("tag");
    let a = if since < 4.0 {
        (since * 9.0).sin() * (4.0 - since) * 0.22
    } else {
        scene.springs.cloth.x * 0.06
    };
    line(c, &[x, y - 5.0, x + a * 6.0, y], 0.5, Mat::Ink, 0.5);
    let words = if since < 4.0 { "半額" } else { "新作" };
    c.placed([0.0, 0.0], [x + a * 7.0, y], 1.35, |c| {
        rect(c, [-8.0, 0.0, 16.0, 9.0], Mat::White, 0.96);
        c.text(words, -6.8, -0.2, 7.0, paint(Mat::Red, 0.45));
    });
}

// The mirror: the glass shows the customer's front.
pub(super) fn mirror(c: &mut Canvas, crowd: &Crowd) {
    let (a, y0) = CAM.project([136.0, 18.0, 0.9]);
    let (b, y1) = CAM.project([172.0, 82.0, 0.9]);
    CAM.floor_shadow(c, 154.0, 0.9, 22.0, 0.3);
    let frame = [a - 2.6, y0 - 2.6, b - a + 5.2, y1 - y0 + 5.0];
    rect(c, frame, Mat::Wood, 0.62);
    rect(
        c,
        [a - 1.0, y0 - 1.0, b - a + 2.0, y1 - y0 + 2.0],
        Mat::Wood,
        0.4,
    );
    let shine = move |x: f64, y: f64| {
        let glint = if (x + y * 0.5) % 26.0 < 5.0 {
            0.07
        } else {
            0.0
        };
        0.74 - (y - y0) * 0.003 + glint
    };
    rect(c, [a, y0, b - a, y1 - y0], Mat::Glass, shine);
    rect(c, [a, y1 - 15.0, b - a, 15.0], Mat::Wood, 0.56);
    c.through(inside([a, y0, b, y1]), |c| {
        crowd.draw(c, "glass");
    });
    for x in [a + 3.0, b - 5.0] {
        rect(c, [x, y1 + 2.0, 2.0, 3.0], Mat::Wood, 0.4);
    }
}

// The table with folded jumpers and hats.
pub(super) fn table(c: &mut Canvas, scene: &Scene) {
    CAM.floor_shadow(c, 196.0, 0.46, 24.0, 0.34);
    let top = Cuboid::new([172.0, 214.0], [59.0, 62.0], [0.36, 0.56], Mat::Wood, 0.6);
    CAM.cuboid(c, &top.edged());
    for x in [173.0, 210.0] {
        let leg = Cuboid::new([x, x + 3.0], [62.0, 84.0], [0.37, 0.39], Mat::Wood, 0.42);
        CAM.cuboid(c, &leg);
    }

    pile(c, [180.0, 0.53], [Mat::Orange, Mat::Yellow], 3);
    pile(c, [194.0, 0.53], [Mat::Teal, Mat::Cyan], 2);
    pile(c, [178.0, 0.41], [Mat::Red, Mat::White], 3);
    hat(c, scene);
    hat_stand(c);
}

// `count` folded jumpers, their colours in turns.
fn pile(c: &mut Canvas, [x, z]: [f64; 2], mats: [Mat; 2], count: usize) {
    for i in 0..count {
        let n = i as f64;
        let (u, v) = CAM.project([x, 59.0 - n * 2.0, z]);
        let (a, h) = (5.6 / z, 2.0 / z);
        let mat = mats[i % 2];
        rect(c, [u - a, v - h, a * 2.0, h], mat, 0.54 + n * 0.03);
        rect(c, [u - a, v - h, a * 2.0, 0.9], mat, 0.76);
        rect(c, [u - a, v - h, 1.0, h], mat, 0.4);
    }

    let (u, v) = CAM.project([x, 59.0 - count as f64 * 2.0, z]);
    let mat = mats[(count + 1) % 2];
    #[rustfmt::skip]
    let lid = [
        u - 5.4 / z, v, u + 5.4 / z, v, u + 4.0 / z, v - 1.6 / z, u - 4.0 / z, v - 1.6 / z,
    ];
    area(c, &lid, mat, 0.74);
    oval(c, [u, v - 0.7 / z, 1.6 / z, 0.6 / z], mat, 0.5);
}

// The straw hat; poked, a cat lifts it from below.
fn hat(c: &mut Canvas, scene: &Scene) {
    let since = scene.since("hat");
    let up = if since < 5.0 {
        (since.clamp(0.0, 5.0) / 5.0 * PI).sin()
    } else {
        0.0
    };
    let (x, y) = CAM.project([189.0, 59.0, 0.4]);
    if up > 0.02 {
        peeking_cat(c, [x, y], up);
    }

    let h = y - up * 15.0;
    oval(c, [x, h - 1.0, 13.0, 3.0], Mat::Cream, 0.66);
    let side = move |u: f64, _| 0.82 - (u - x) * 0.014;
    c.oval([x, h - 5.0, 7.6, 5.4], paint(Mat::Cream, side), &flat);
    rect(c, [x - 7.6, h - 4.6, 15.2, 2.6], Mat::Red, 0.5);
    oval(c, [x, h - 1.2, 12.0, 1.0], Mat::Cream, 0.56);
}

fn peeking_cat(c: &mut Canvas, [x, y]: [f64; 2], up: f64) {
    oval(c, [x, y - 6.0 * up, 8.0, 7.0 * up], Mat::Cat, 0.6);
    for s in [-1.0, 1.0] {
        #[rustfmt::skip]
        let ear = [
            x + s * 6.4, y - 8.0 * up, x + s * 6.0, y - 15.0 * up, x + s * 2.0, y - 11.0 * up,
        ];
        area(c, &ear, Mat::Cat, 0.54);
        point(c, x + s * 2.6, y - 7.0 * up, Mat::Ink, 0.5);
    }
    point(c, x, y - 5.0 * up, Mat::Red, 0.6);
}

// A cap on its stand.
fn hat_stand(c: &mut Canvas) {
    let (u, v) = CAM.project([200.0, 59.0, 0.46]);
    rect(c, [u - 0.8, v - 9.0, 1.6, 9.0], Mat::Metal, 0.6);
    oval(c, [u, v - 0.6, 5.0, 1.3], Mat::Metal, 0.5);
    oval(c, [u, v - 12.0, 7.4, 6.0], Mat::Navy, 0.5);
    rect(c, [u - 7.4, v - 10.0, 15.0, 3.0], Mat::Navy, 0.66);
    oval(c, [u, v - 18.4, 2.0, 2.0], Mat::White, 0.9);
}
