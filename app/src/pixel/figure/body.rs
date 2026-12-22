//! Below the chest of the crowd: legs, skirt, arms, and the back of a head.

use super::Figure;
use crate::pixel::actor::Actor;
use crate::pixel::canvas::{Canvas, paint};
use crate::pixel::cast::{Extra, HairStyle};
use crate::pixel::crowd::{Folk, Layer, Skirt, Stance};
use crate::pixel::figure::Part;
use crate::pixel::look::Mat;
use crate::pixel::math::{hash, hypot};

// Head units.
const HIP: f64 = 520.0;
const SEATED_HIP: f64 = 500.0;
const FOOT: f64 = 752.0;
const ARM_WIDTH: f64 = 34.0;

impl Figure<'_> {
    /// Legs, the arms behind and the torso, in place of the bust.
    pub(super) fn whole_body(&self, c: &mut Canvas, folk: &Folk) {
        let hip = match folk.stance {
            Stance::Standing => {
                self.legs(c, folk);
                HIP
            }
            Stance::Sitting(_) => SEATED_HIP,
        };
        self.arms(c, folk, Layer::Behind);

        #[rustfmt::skip]
        let torso = [[
            166.0, 312.0, 234.0, 312.0, 274.0, 332.0, 284.0, 360.0, 274.0, 440.0, 272.0, hip,
            128.0, hip, 126.0, 440.0, 116.0, 360.0, 126.0, 332.0,
        ]];
        let shirt = Mat::Own(self.person.shirt);
        let light = |x, y| self.cloth_light(x, y);
        let body = |x, y| self.pose.body(x, y);
        let owner = self.pose.owner(Part::Body);
        c.fill(&torso, paint(shirt, light).on(owner), &body);
    }

    // A flat area of the body in the lowest of the figure's parts.
    fn limb<const N: usize>(&self, c: &mut Canvas, points: [f64; N], mat: Mat, light: f64) {
        let body = |x, y| self.pose.body(x, y);
        let owner = self.pose.owner(Part::Tail);
        c.fill(&[points], paint(mat, light).on(owner), &body);
    }

    fn legs(&self, c: &mut Canvas, folk: &Folk) {
        let cloth = match folk.skirt {
            Skirt::None => return self.trousers(c, folk),
            Skirt::Shirt => Mat::Own(self.person.shirt),
            Skirt::Of(mat) => mat,
        };

        let st = folk.stride;
        #[rustfmt::skip]
        let skirt = [[
            140.0, HIP - 14.0, 260.0, HIP - 14.0,
            270.0 + st * 6.0, FOOT - 24.0, 130.0 + st * 6.0, FOOT - 24.0,
        ]];
        let light = |x, y| self.cloth_light(x, y);
        let body = |x, y| self.pose.body(x, y);
        let owner = self.pose.owner(Part::Tail);
        c.fill(&skirt, paint(cloth, light).on(owner), &body);
        for s in [-1.0, 1.0] {
            let x = 200.0 + s * 28.0;
            let step = st * s * 14.0;
            #[rustfmt::skip]
            let shoe = [
                x - 20.0 + step, FOOT - 26.0, x + 20.0 + step, FOOT - 26.0,
                x + 23.0 + step, FOOT, x - 23.0 + step, FOOT,
            ];
            self.limb(c, shoe, Mat::Dark, 0.3);
        }
    }

    fn trousers(&self, c: &mut Canvas, folk: &Folk) {
        let cloth = folk.trousers.unwrap_or(Mat::Navy);
        for s in [-1.0, 1.0] {
            let k = folk.stride * s * 34.0;
            let up = (folk.stride * s).max(0.0) * 16.0;
            let x = 200.0 + s * 34.0;
            #[rustfmt::skip]
            let leg = [
                x - 31.0, HIP - 20.0, x + 31.0, HIP - 20.0,
                x + 25.0 + k, FOOT - 18.0 - up, x - 25.0 + k, FOOT - 18.0 - up,
            ];
            self.limb(c, leg, cloth, 0.5 + s * -0.07);
            let toe = 200.0 + s * 38.0;
            #[rustfmt::skip]
            let shoe = [
                x - 27.0 + k, FOOT - 20.0 - up, x + 27.0 + k, FOOT - 20.0 - up,
                toe + 32.0 + k, FOOT - up, toe - 32.0 + k, FOOT - up,
            ];
            self.limb(c, shoe, Mat::Dark, 0.32);
        }
    }

    /// The arms of one layer, each with its hand.
    pub(super) fn arms(&self, c: &mut Canvas, folk: &Folk, layer: Layer) {
        let sleeve = folk.sleeve.unwrap_or(Mat::Own(self.person.shirt));
        let body = |x, y| self.pose.body(x, y);
        let owner = self.pose.owner(Part::Tail);
        for (arm, s) in folk.arms.iter().zip([-1.0, 1.0]) {
            if arm.layer != layer {
                continue;
            }
            let [ex, ey, hx, hy] = arm.pose.unwrap_or([s * 96.0, 430.0, s * 84.0, 508.0]);
            let line = [200.0 + s * 62.0, 346.0, 200.0 + ex, ey, 200.0 + hx, hy];
            let cloth = paint(sleeve, 0.43 - s * 0.05).on(owner);
            c.stroke(&line, ARM_WIDTH * self.pose.u, cloth, &body);
            let hand = [200.0 + hx, hy + 6.0, 17.0, 17.0];
            c.oval(hand, paint(Mat::Skin, 0.58).on(owner), &body);
        }
    }

    /// Seen from behind, the head is all hair.
    pub(super) fn nape(&self, c: &mut Canvas, actor: &Actor) {
        let (p, pose) = (self.person, &self.pose);
        if self.hair.bald {
            self.bald_nape(c);
        } else {
            self.full_nape(c);
        }

        let hair = Mat::Own(p.hair);
        if let Some([x, y, r]) = self.hair.knot {
            let knot = paint(hair, 0.6).on(pose.owner(Part::Top));
            c.oval([x, y, r + 2.0, r + 2.0], knot, &pose.at(-24.0));
        }
        if p.has(Extra::Cap) {
            self.cap_from_behind(c);
        }
        if p.style == HairStyle::Pony {
            self.tail_from_behind(c, actor);
        }
    }

    fn bald_nape(&self, c: &mut Canvas) {
        let (pose, flip) = (&self.pose, self.flip);
        let hair = Mat::Own(self.person.hair);
        let back = pose.side(-10.0, flip);
        let owner = pose.owner(Part::Front);
        for s in [-1.0, 1.0] {
            let side = [s * 60.0, 20.0, 18.0, 34.0];
            c.oval(side, paint(hair, 0.5).on(owner), &back);
        }
        c.oval([0.0, 40.0, 62.0, 16.0], paint(hair, 0.46).on(owner), &back);
    }

    fn full_nape(&self, c: &mut Canvas) {
        let (p, pose, flip) = (self.person, &self.pose, self.flip);
        let hair = Mat::Own(p.hair);
        let back = pose.side(-10.0, flip);
        let (cx, cy) = back(0.0, 0.0);
        let owner = pose.owner(Part::Front);

        for &[x, y, r] in &self.hair.curls {
            let light = |u: f64, v: f64| {
                let d = hypot(
                    (u - cx) / pose.hu - x * flip + 5.0,
                    (v - cy) / pose.hu - y + 6.0,
                );
                0.62 - d / r * 0.34
            };
            let curl = [x, y, r + 2.0, r + 2.0];
            c.oval(curl, paint(hair, light).on(owner), &pose.at(-6.0));
        }

        let width = p.face.w + 7.0;
        let low = match p.style {
            HairStyle::Long | HairStyle::Part | HairStyle::Hime => 120.0,
            HairStyle::Bob | HairStyle::Fringe => 62.0,
            _ => 46.0,
        };
        let mut outline = vec![-width, -6.0];
        for i in 0..=12 {
            let a = std::f64::consts::PI + f64::from(i) / 12.0 * std::f64::consts::PI;
            outline.extend([a.cos() * width, -14.0 + a.sin() * 92.0]);
        }
        #[rustfmt::skip]
        outline.extend([
            width - 2.0, low * 0.7, width - 16.0, low, 0.0, low + 7.0,
            -width + 16.0, low, -width + 2.0, low * 0.7,
        ]);
        let light = |u: f64, v: f64| {
            let (a, b) = ((u - cx) / pose.hu, (v - cy) / pose.hu);
            let lock = hash(((a + b * 0.1) / 9.0).floor() + 21.0);
            let shine = lock > 0.45 && (b + 40.0 - a * a * 0.008 - lock * 26.0).abs() < 6.0;
            let light = 0.42 - a / width * 0.15 + lock * 0.1;
            if shine { light + 0.16 } else { light }
        };
        c.fill(&[outline], paint(hair, light).on(owner), &back);

        if p.style == HairStyle::Messy {
            self.tufts(c);
        }
    }

    fn tufts(&self, c: &mut Canvas) {
        let pose = &self.pose;
        let back = pose.side(-10.0, self.flip);
        let ink = paint(Mat::Own(self.person.hair), 0.46).on(pose.owner(Part::Front));
        for i in 0..7 {
            let a = -2.7 + f64::from(i) * 0.38;
            #[rustfmt::skip]
            let tuft = [[
                a.cos() * 60.0 - 12.0, a.sin() * 86.0 - 6.0,
                (a + 0.1).cos() * 92.0, (a + 0.1).sin() * 108.0 - 8.0,
                a.cos() * 60.0 + 14.0, a.sin() * 86.0 - 2.0,
            ]];
            c.fill(&tuft, ink, &back);
        }
    }

    fn cap_from_behind(&self, c: &mut Canvas) {
        let (p, pose) = (self.person, &self.pose);
        let back = pose.side(-10.0, self.flip);
        let owner = pose.owner(Part::Top);
        let crown = [0.0, -46.0, p.face.w + 14.0, 50.0];
        c.oval(crown, paint(Mat::Blue, 0.4).on(owner), &back);
        let (x, y) = back(-p.face.w - 12.0, -22.0);
        let band = [x, y, (p.face.w * 2.0 + 24.0) * pose.hu, 7.0 * pose.hu];
        c.rect(band, paint(Mat::Yellow, 0.5).on(owner));
    }

    fn tail_from_behind(&self, c: &mut Canvas, actor: &Actor) {
        let (pose, flip) = (&self.pose, self.flip);
        let hair = Mat::Own(self.person.hair);
        let back = pose.side(-10.0, flip);
        let cx = back(0.0, 0.0).0;
        let w = actor.tail[2].x * 4.0;
        #[rustfmt::skip]
        let tail = [[
            -13.0, -30.0, 13.0, -30.0, 24.0 + w, 40.0, 12.0 + w * 2.0, 108.0,
            -6.0 + w * 2.0, 108.0, -20.0 + w, 40.0,
        ]];
        let light = |x: f64, _| 0.5 + ((x - cx) / pose.hu * 0.5).sin() * 0.12;
        let top = pose.owner(Part::Top);
        c.fill(&tail, paint(hair, light).on(top), &pose.side(-30.0, flip));
        let band = [0.0, -32.0, 11.0, 8.0];
        c.oval(
            band,
            paint(Mat::Orange, 0.6).on(top + 1),
            &pose.side(-32.0, flip),
        );
    }
}
