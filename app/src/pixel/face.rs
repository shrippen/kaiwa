//! The face: blush, eyes, brows, nose, mouth, glasses and age.

mod small;

use super::actor::Actor;
use super::canvas::{Canvas, paint};
use super::cast::{Extra, Person};
use super::figure::{Part, Pose};
use super::look::Mat;
use super::math::{dots, hypot, round};
use super::path;
use super::rig::{Lips, MouthShape, mouth_shape};

// How long a poke surprises, then delights.
const SURPRISE_S: f64 = 0.55;
const DELIGHT_S: f64 = 2.4;
// Resting size of the mouth, and the wider one of a laugh.
const MOUTH: [f64; 2] = [13.0, 19.0];
const LAUGH: [f64; 2] = [17.0, 24.0];
// Figures smaller than this get a face of few dots.
const SMALL_SCALE: f64 = 0.62;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reaction {
    Calm,
    Surprised,
    Delighted,
}

impl Reaction {
    fn at(since: f64) -> Self {
        if since < 0.0 {
            Reaction::Calm
        } else if since < SURPRISE_S {
            Reaction::Surprised
        } else if since < DELIGHT_S {
            Reaction::Delighted
        } else {
            Reaction::Calm
        }
    }
}

struct FaceDraw<'a> {
    actor: &'a Actor,
    pose: &'a Pose,
    reaction: Reaction,
}

// Where a column of an eye is, -1..1 across, and where its lids are.
struct Column {
    u: f64,
    // Positive towards the outer corner.
    uo: f64,
    top: f64,
    bottom: f64,
}

impl Column {
    // The lashes above and the rim below, at height `v` of an eye `eh` dots high.
    fn line(&self, v: f64, eh: i32, man: bool) -> Option<(Mat, f64)> {
        let Column { u, uo, top, bottom } = *self;
        let px = 2.0 / f64::from(eh);
        let lash = match eh {
            10.. => 2.0,
            7..=9 => 1.6,
            _ => 1.0,
        };

        let under = eh > 8 && uo > 0.1 && u.abs() < 0.86;
        if under && v >= bottom && v < bottom + px {
            return Some((Mat::Eye, 0.3));
        }
        let above = u.abs() < 1.18 && v <= top && v > top - px * lash;
        // Women's lashes wing out at the outer corner.
        let wing = !man && uo > 0.92 && uo < 1.3 && (v - (top + 0.02)).abs() < px * 0.9;
        (above || wing).then_some((Mat::Ink, 0.5))
    }
}

pub(super) fn draw(c: &mut Canvas, actor: &Actor, pose: &Pose, t: f64) {
    let face = FaceDraw {
        actor,
        pose,
        reaction: Reaction::at(t - actor.poked),
    };
    face.blush(c);
    if pose.k < SMALL_SCALE {
        face.small(c);
        return;
    }
    let eye = face.eye_size();
    for q in [-1.0, 1.0] {
        face.eye(c, q, eye);
    }
    face.brows(c);
    face.nose(c);
    face.mouth(c, eye);
    face.moustache(c, t);
    face.glasses(c, t);
    face.wrinkles(c);
}

impl FaceDraw<'_> {
    fn person(&self) -> &Person {
        &self.actor.person
    }

    fn blush(&self, c: &mut Canvas) {
        let happy = self.reaction == Reaction::Delighted;
        let strength = self.actor.rig.blush.max(if happy { 1.0 } else { 0.0 });
        if strength <= 0.3 {
            return;
        }

        let hu = self.pose.hu;
        for q in [-1.0, 1.0] {
            let cheek = self.pose.at(16.0);
            let (cx, cy) = cheek(q * 47.0, 35.0);
            // Scaled like the head.
            let rx = if strength > 0.6 { 16.0 } else { 12.0 } * hu;
            let ry = 7.0 * hu;
            for cell in c.cells([cx - rx, cy - ry, cx + rx, cy + ry]) {
                let e = hypot((cell.x - cx) / rx, (cell.y - cy) / ry);
                let speckle = e < 1.0 && (cell.i + cell.j) % 2 != 0;
                if (e < 0.62 || speckle) && c.is(cell.k, Mat::Skin) {
                    c.recast(cell.k, Mat::Blush, 0.56);
                }
            }
            if strength > 0.8 {
                for d in [-5.0, 3.0] {
                    let hatch = [q * 47.0 + d + 3.0, 30.0, q * 47.0 + d - 2.0, 39.0];
                    c.stroke(&hatch, 1.0, paint(Mat::Lip, 0.6), &cheek);
                }
            }
        }
    }

    // Width and height of an eye in dots.
    fn eye_size(&self) -> (i32, i32) {
        let man = self.person().face.man;
        let size = if man { 0.82 } else { 1.0 };
        let flat = if man { 0.84 } else { 1.0 };
        let hu = self.pose.hu;
        (
            dots(27.0 * hu * size).max(4),
            dots(31.0 * hu * size * flat).max(4),
        )
    }

    // `q` is -1 for the left eye and 1 for the right one.
    fn eye(&self, c: &mut Canvas, q: f64, (ew, eh): (i32, i32)) {
        let rig = &self.actor.rig;
        let (cx, cy) = self.pose.head(24.0, q * 33.0, 7.0);
        let x0 = dots(cx - f64::from(ew) / 2.0);
        let y0 = dots(cy - f64::from(eh) / 2.0);
        let open = match self.reaction {
            Reaction::Surprised => 1.12,
            _ => rig.lid * (1.0 - 0.1 * rig.knit),
        };
        let squint = match self.reaction {
            Reaction::Delighted => 1.0,
            _ => rig.squint,
        };

        if open < 0.35 || squint > 0.55 {
            closed_eye(c, [x0, y0, ew, eh], squint, self.pose.owner(Part::Face));
            return;
        }
        self.open_eye(c, q, [x0, y0, ew, eh], (open, squint));
        self.glint(c, [x0, y0, ew, eh], open);
    }

    fn open_eye(&self, c: &mut Canvas, q: f64, [x0, y0, ew, eh]: [i32; 4], lids: (f64, f64)) {
        let (open, squint) = lids;
        for i in -2..ew + 2 {
            let u = (f64::from(i) + 0.5) / f64::from(ew) * 2.0 - 1.0;
            let uo = u * q;
            let top = -(1.02 - 0.42 * (uo - 0.12).powf(2.0) - 0.3 * u.abs().powf(4.0)) * open
                + (1.0 - open) * 0.55;
            let bottom = (0.92 - 0.4 * u * u) * (1.0 - squint * 0.5);
            let column = Column { u, uo, top, bottom };
            self.eye_column(c, [x0 + i, y0], eh, column);
        }
    }

    // One column of an open eye: white and iris between the lids, lashes around.
    fn eye_column(&self, c: &mut Canvas, [x, y0]: [i32; 2], eh: i32, column: Column) {
        let face_owner = self.pose.owner(Part::Face);
        let (rig, man) = (&self.actor.rig, self.person().face.man);
        let Column { u, top, bottom, .. } = column;
        let px = 2.0 / f64::from(eh);

        for j in -3..eh + 2 {
            let v = (f64::from(j) + 0.5) / f64::from(eh) * 2.0 - 1.0;
            let mut put = |mat, light| c.dot(x, y0 + j, paint(mat, light).on(face_owner));

            if u.abs() < 1.02 && v > top && v < bottom {
                let iu = (u - rig.gx * 0.3) / if man { 0.56 } else { 0.66 };
                let iv = (v - rig.gy * 0.22 - 0.04) / 0.98;
                let shaded = v < top + px * 1.6;
                let (mat, light) = eyeball(iu, iv, shaded, eh);
                put(mat, light);
            }
            if let Some((mat, light)) = column.line(v, eh, man) {
                put(mat, light);
            }
        }
    }

    // The highlights of an open eye.
    fn glint(&self, c: &mut Canvas, [x0, y0, ew, eh]: [i32; 4], open: f64) {
        let face_owner = self.pose.owner(Part::Face);
        if open <= 0.6 {
            return;
        }

        let size = dots(f64::from(ew) * 0.24).max(1);
        let x = x0 + dots(f64::from(ew) * (0.28 + self.actor.rig.gx * 0.1));
        let y = y0 + dots(f64::from(eh) * (0.2 + (1.0 - open.min(1.0)) * 0.4));
        for a in 0..size {
            for b in 0..size {
                c.dot(x + a, y + b, paint(Mat::Paper, 1.0).on(face_owner));
            }
        }
        if ew > 6 {
            let low = (
                x0 + dots(f64::from(ew) * 0.66),
                y0 + dots(f64::from(eh) * 0.66),
            );
            c.dot(low.0, low.1, paint(Mat::Paper, 0.9).on(face_owner));
        }
    }

    fn brows(&self, c: &mut Canvas) {
        let face_owner = self.pose.owner(Part::Face);
        let (p, rig, hu) = (self.person(), &self.actor.rig, self.pose.hu);
        let warp = self.pose.at(24.0);
        let hair = Mat::Own(p.hair);
        for q in [-1.0, 1.0] {
            let raise = if q < 0.0 { rig.brow_l } else { rig.brow_r };
            // Under a cap they are short and low.
            if p.has(Extra::Cap) {
                let y = -22.0 - raise * 4.0;
                let brow = [q * 46.0, y + 3.0, q * 20.0, y];
                c.stroke(&brow, 2.6 * hu, paint(hair, 0.3).on(face_owner), &warp);
                continue;
            }

            let surprised = self.reaction == Reaction::Surprised;
            let v = raise * 8.0 + if surprised { 8.0 } else { 0.0 };
            let y = if p.face.man { -20.0 } else { -23.0 } - v;
            let brow = [
                q * 48.0,
                y + 2.0,
                q * 34.0,
                y - 4.0,
                q * 19.0,
                y + 1.0 + rig.knit * 5.0,
            ];
            let width = if p.face.man { 5.6 } else { 3.0 };
            let mat = if p.has(Extra::Old) { Mat::Metal } else { hair };
            c.stroke(&brow, width * hu, paint(mat, 0.34).on(face_owner), &warp);
        }
    }

    fn nose(&self, c: &mut Canvas) {
        let face_owner = self.pose.owner(Part::Face);
        let man = self.person().face.man;
        let warp = self.pose.at(36.0);
        let ridge = [3.0, if man { 20.0 } else { 26.0 }, 6.0, 32.0];
        let width = if man { 3.0 * self.pose.hu } else { 1.0 };
        c.stroke(&ridge, width, paint(Mat::Skin, 0.2).on(face_owner), &warp);
        let under = [-3.0, 34.0, 3.0, 35.0];
        c.stroke(&under, 1.0, paint(Mat::Skin, 0.12).on(face_owner), &warp);
        let (x, y) = warp(-1.0, 24.0);
        c.point(x, y, paint(Mat::Skin, 0.95));
    }

    fn lips(&self) -> Lips {
        let rig = &self.actor.rig;
        match self.reaction {
            Reaction::Surprised => Lips {
                open: 0.5,
                round: 1.0,
                wide: 0.1,
                smile: 0.0,
            },
            Reaction::Delighted => Lips {
                open: rig.open.max(0.35),
                smile: 1.0,
                wide: 0.8,
                round: rig.round,
            },
            Reaction::Calm => Lips {
                open: if rig.open < 0.14 { 0.0 } else { rig.open },
                smile: rig.smile + 0.3 * (1.0 - rig.knit),
                wide: rig.wide,
                round: rig.round,
            },
        }
    }

    fn mouth(&self, c: &mut Canvas, (_, eh): (i32, i32)) {
        let face_owner = self.pose.owner(Part::Face);
        let p = self.person();
        let y = if p.face.chin < 84.0 { 54.0 } else { 58.0 };
        let centre = self.pose.head(27.0, 0.0, y);
        let size = match self.reaction {
            Reaction::Delighted => LAUGH,
            _ => MOUTH,
        };
        let scale = if self.reaction == Reaction::Calm {
            1.0
        } else {
            1.05
        };
        let m = mouth_shape(self.lips(), scale, size);

        if m.gap {
            self.open_mouth(c, &m, centre);
            return;
        }

        let hu = self.pose.hu;
        let warp = |x, y| (centre.0 + x * hu, centre.1 + y * hu);
        let width = if eh > 9 { 2.4 * hu } else { 1.0 };
        for line in path::parse(&m.closed) {
            c.stroke(&line, width, paint(Mat::Lip, 0.45).on(face_owner), &warp);
        }
        if !p.face.man {
            let under = [-5.0, m.s + 6.0, 5.0, m.s + 6.0];
            c.stroke(&under, 1.0, paint(Mat::Skin, 0.22).on(face_owner), &warp);
        }
    }

    // Talking shows no teeth: a soft opening with a tongue. Only a laugh has one clean row.
    fn open_mouth(&self, c: &mut Canvas, m: &MouthShape, centre: (f64, f64)) {
        let face_owner = self.pose.owner(Part::Face);
        let hu = self.pose.hu;
        let warp = |x, y| (centre.0 + x * hu, centre.1 + y * hu);
        c.fill(
            &path::parse(&m.open),
            paint(Mat::Mouth, 0.5).on(face_owner),
            &warp,
        );

        let from = warp(-m.mw, -m.s - 4.0);
        let to = warp(m.mw, m.lo + 4.0);
        let inside = |c: &Canvas, k| c.is(k, Mat::Mouth) && c.owner(k) == face_owner;
        if m.mh > 7.0 {
            let tongue = warp(0.0, m.lo);
            for cell in c.cells([from.0, from.1, to.0, to.1]) {
                let dx = (cell.x - tongue.0) / (m.mw * 0.72 * hu);
                let dy = (cell.y - tongue.1) / (m.mh * 0.52 * hu);
                if inside(c, cell.k) && hypot(dx, dy) < 1.0 {
                    c.recast(cell.k, Mat::Tongue, 0.55);
                }
            }
        }
        if self.reaction == Reaction::Delighted {
            let row = warp(0.0, 0.0).1 + (m.mh * 0.3).min(4.6) * hu;
            for cell in c.cells([from.0, from.1, to.0, row]) {
                if inside(c, cell.k) && (cell.x - centre.0).abs() < m.mw * 0.84 * hu {
                    c.recast(cell.k, Mat::White, 0.82);
                }
            }
        }
    }

    fn moustache(&self, c: &mut Canvas, t: f64) {
        let face_owner = self.pose.owner(Part::Face);
        let p = self.person();
        if !p.has(Extra::Moustache) {
            return;
        }

        let wiggle = match self.reaction {
            Reaction::Delighted => ((t - self.actor.poked) * 18.0).sin() * 5.0,
            _ => 0.0,
        };
        let w = self.actor.stache.x * 5.0 + wiggle;
        for q in [-1.0, 1.0] {
            #[rustfmt::skip]
            let half = [[
                0.0, 41.0, q * 14.0, 38.0, q * 28.0, 46.0 - w * 0.4, q * 37.0, 40.0 - w,
                q * 34.0, 50.0 - w * 0.5, q * 20.0, 55.0, q * 4.0, 50.0, 0.0, 50.0,
            ]];
            let light = 0.3 + if q < 0.0 { 0.12 } else { 0.0 };
            let ink = paint(Mat::Own(p.hair), light).on(face_owner);
            c.fill(&half, ink, &self.pose.at(33.0));
        }
    }

    fn glasses(&self, c: &mut Canvas, t: f64) {
        let face_owner = self.pose.owner(Part::Face);
        let p = self.person();
        if !p.glasses() {
            return;
        }

        const CORNERS: u32 = 18;
        let hu = self.pose.hu;
        let warp = self.pose.at(30.0);
        let mat = if p.has(Extra::DarkGlasses) {
            Mat::Ink
        } else {
            Mat::Red
        };
        let frame = paint(mat, 0.45).on(face_owner);
        for q in [-1.0, 1.0] {
            let lens: Vec<f64> = (0..=CORNERS)
                .flat_map(|i| {
                    let a = f64::from(i) / f64::from(CORNERS) * std::f64::consts::TAU;
                    [q * 33.0 + a.cos() * 22.0, 7.0 + a.sin() * 21.0]
                })
                .collect();
            c.stroke(&lens, 2.4 * hu, frame, &warp);

            // A reflection runs across now and then.
            let gleam = (t * 0.5) % 4.0;
            if gleam < 0.5 {
                let x = gleam * 40.0;
                let ray = [q * 33.0 - 14.0 + x, 18.0, q * 33.0 - 4.0 + x, -4.0];
                c.stroke(&ray, 1.0, paint(Mat::Paper, 0.95).on(face_owner), &warp);
            }
        }
        c.stroke(&[-12.0, 4.0, 0.0, 0.0, 12.0, 4.0], 2.0 * hu, frame, &warp);
    }

    fn wrinkles(&self, c: &mut Canvas) {
        let face_owner = self.pose.owner(Part::Face);
        if !self.person().has(Extra::Old) {
            return;
        }

        let ink = paint(Mat::Skin, 0.22).on(face_owner);
        for q in [-1.0, 1.0] {
            let fold = [q * 34.0, 36.0, q * 40.0, 48.0, q * 34.0, 58.0];
            c.stroke(&fold, 1.0, ink, &self.pose.at(20.0));
            let crow = [q * 58.0, 10.0, q * 64.0, 6.0];
            c.stroke(&crow, 1.0, ink, &self.pose.at(10.0));
        }
    }
}

// Shut, or bent upwards in joy.
fn closed_eye(c: &mut Canvas, [x0, y0, ew, eh]: [i32; 4], squint: f64, face_owner: u8) {
    let ink = paint(Mat::Ink, 0.5).on(face_owner);
    for i in -1..ew + 1 {
        let u = (f64::from(i) + 0.5) / f64::from(ew) * 2.0 - 1.0;
        let v = if squint > 0.55 {
            -0.28 + u * u * 0.62
        } else {
            0.42 - u * u * 0.34
        };
        let j = round((v + 1.0) / 2.0 * f64::from(eh)) as i32;
        c.dot(x0 + i, y0 + j, ink);
        if eh > 7 && u.abs() < 0.8 {
            c.dot(x0 + i, y0 + j - 1, ink);
        }
    }
}

// White, iris or pupil, at a position relative to the iris.
fn eyeball(iu: f64, iv: f64, shaded: bool, eh: i32) -> (Mat, f64) {
    let d = iu * iu + iv * iv;
    if d >= 1.0 {
        return (Mat::White, if shaded { 0.42 } else { 0.82 });
    }

    let (pu, pv) = (iu / 0.46, (iv + 0.05) / 0.5);
    if pu * pu + pv * pv < 1.0 {
        return (Mat::Ink, 0.5);
    }
    if d > 0.74 && eh > 7 {
        return (Mat::Eye, 0.08);
    }
    (Mat::Eye, 0.18 + ((iv + 0.4) * 0.5).clamp(0.0, 0.7))
}
