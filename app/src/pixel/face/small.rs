//! The face of somebody at the back: few dots, but the same features.

use super::{FaceDraw, Reaction};
use crate::pixel::canvas::{Canvas, paint};
use crate::pixel::cast::Extra;
use crate::pixel::figure::Part;
use crate::pixel::look::Mat;
use crate::pixel::math::{dots, round};

impl FaceDraw<'_> {
    pub(super) fn small(&self, c: &mut Canvas) {
        let man = self.person().face.man;
        let hu = self.hu(c);
        let size = [
            dots(15.0 * hu).max(1),
            dots(26.0 * hu * if man { 0.85 } else { 1.0 }).max(2),
        ];
        for q in [-1.0, 1.0] {
            self.small_eye(c, q, size);
            self.small_blush(c, q);
        }
        let (x, y) = self.pose.head(36.0, 2.0, 30.0);
        c.point(x, y, paint(Mat::Skin, 0.26).on(self.pose.owner(Part::Face)));
        self.small_mouth(c);
        self.small_glasses(c);
        if self.person().has(Extra::Moustache) {
            let lip = [-22.0, 46.0, 0.0, 42.0, 22.0, 46.0];
            let ink = paint(Mat::Own(self.person().hair), 0.34).on(self.pose.owner(Part::Face));
            c.stroke(&lip, 9.0 * self.pose.hu, ink, &self.pose.at(33.0));
        }
    }

    fn small_eye(&self, c: &mut Canvas, q: f64, [w, h]: [i32; 2]) {
        let rig = &self.actor.rig;
        let (cx, cy) = self.spot(c, 24.0, [q * 31.0 + rig.gx * 5.0, 8.0]);
        let x = dots(cx - f64::from(w) / 2.0);
        let y = dots(cy - f64::from(h) / 2.0);
        let owner = self.pose.owner(Part::Face);
        let ink = paint(Mat::Ink, 0.5).on(owner);

        if self.reaction == Reaction::Delighted || rig.squint > 0.55 {
            c.dot(x - 1, y + h - 2, ink);
            for i in 0..w {
                c.dot(x + i, y + h - 3, ink);
            }
            c.dot(x + w, y + h - 2, ink);
            return;
        }
        if rig.lid < 0.35 {
            for i in -1..w + 1 {
                c.dot(x + i, y + h - 1, ink);
            }
            return;
        }

        for j in 0..h {
            let dark = f64::from(j) < f64::from(h) / 2.0;
            let iris = paint(Mat::Eye, 0.3).on(owner);
            for i in 0..w {
                c.dot(x + i, y + j, if dark { ink } else { iris });
            }
        }
        if h > 2 {
            let glint = paint(Mat::Paper, 1.0).on(owner);
            c.dot(x + i32::from(w > 2), y + i32::from(h > 4), glint);
        }
        if h > 4 {
            self.small_brow(c, q, [x, y], w);
        }
    }

    // The lash at the outer corner and the brow above.
    fn small_brow(&self, c: &mut Canvas, q: f64, [x, y]: [i32; 2], w: i32) {
        let owner = self.pose.owner(Part::Face);
        let outer = if q < 0.0 { -1 } else { w };
        c.dot(x + outer, y, paint(Mat::Ink, 0.5).on(owner));
        let (bx, by) = self.spot(c, 24.0, [q * 31.0, -24.0]);
        let old = self.person().has(Extra::Old);
        let hair = if old {
            Mat::Metal
        } else {
            Mat::Own(self.person().hair)
        };
        for i in 0..w + 1 {
            c.dot(dots(bx) - 1 + i, dots(by), paint(hair, 0.36).on(owner));
        }
    }

    fn small_blush(&self, c: &mut Canvas, q: f64) {
        let (x, y) = self.spot(c, 16.0, [q * 47.0, 34.0]);
        let w = dots(9.0 * self.hu(c)).max(1);
        let pink = paint(Mat::Blush, 0.56).on(self.pose.owner(Part::Face));
        for i in 0..w + 1 {
            c.dot(dots(x - f64::from(w) / 2.0) + i, dots(y), pink);
        }
    }

    fn small_mouth(&self, c: &mut Canvas) {
        let happy = self.reaction == Reaction::Delighted;
        let hu = self.hu(c);
        let (mx, my) = self.spot(c, 27.0, [0.0, 55.0]);
        let open = self.actor.rig.open;
        let open = if open > 0.14 { open } else { 0.0 };
        let wide = if happy { 17.0 } else { 11.0 };
        let deep = if happy { 12.0 } else { open * 17.0 };
        let w = dots(round(wide * hu)).max(1);
        let h = dots(round(deep * hu)).max(1);
        let (x, y) = (dots(mx), dots(my));

        let owner = self.pose.owner(Part::Face);
        let closed = open == 0.0 && !happy;
        let lip = paint(Mat::Lip, 0.5).on(owner);
        let inner = paint(Mat::Mouth, 0.5).on(owner);
        for j in 0..h {
            let inset = i32::from(j > 0);
            for i in -w + inset..=w - inset {
                c.dot(x + i, y + j, if closed { lip } else { inner });
            }
        }
        if closed && w > 1 {
            c.dot(x - w, y - 1, lip);
            c.dot(x + w, y - 1, lip);
            for i in [-w, w] {
                c.dot(x + i, y, paint(Mat::Skin, 0.6).on(owner));
            }
        }
    }

    fn small_glasses(&self, c: &mut Canvas) {
        const CORNERS: i32 = 14;
        const WIDTH: f64 = 0.4;
        if !self.person().glasses() {
            return;
        }
        let frame = if self.person().has(Extra::DarkGlasses) {
            Mat::Dark
        } else {
            Mat::Red
        };
        let ink = paint(frame, 0.5).on(self.pose.owner(Part::Face));
        let front = self.pose.at(30.0);
        for q in [-1.0, 1.0] {
            let rim: Vec<f64> = (0..=CORNERS)
                .flat_map(|i| {
                    let a = f64::from(i) / f64::from(CORNERS) * std::f64::consts::TAU;
                    [q * 32.0 + a.cos() * 23.0, 8.0 + a.sin() * 23.0]
                })
                .collect();
            c.stroke(&rim, WIDTH, ink, &front);
        }
        c.stroke(&[-9.0, 5.0, 9.0, 5.0], WIDTH, ink, &front);
    }

    // A point of the head in stage dots: single dots are not moved by the canvas.
    fn spot(&self, c: &Canvas, z: f64, [x, y]: [f64; 2]) -> (f64, f64) {
        c.viewed(self.pose.head(z, x, y)).0
    }

    // Dots per unit of the head.
    fn hu(&self, c: &Canvas) -> f64 {
        self.pose.hu * c.viewed((0.0, 0.0)).1
    }
}
