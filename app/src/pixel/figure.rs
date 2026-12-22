//! Draws a person: hair behind, body and clothes, head, face, hair in front. The bust in
//! front of a place, or a whole body of the crowd.
//!
//! The figure is laid out in head units around (200, 184) and scaled onto the canvas; what
//! sits deeper in the head moves more when it turns.

mod body;

use super::actor::Actor;
use super::canvas::{Canvas, flat, paint};
use super::cast::{Extra, HairStyle, Person};
use super::crowd::{Facing, Folk, Layer};
use super::face;
use super::hair::{self, Hair};
use super::look::Mat;
use super::math::{hash, hypot};
use super::outfit::{self, Piece};
use super::path;

// Canvas units per head unit of an unscaled figure, and how much larger the head is.
const BODY_SCALE: f64 = 0.3;
const HEAD_SCALE: f64 = 1.14;
// The shoulders below the head unit 256.
const SHOULDERS: f64 = 104.0;
const HEAD_Y: f64 = 184.0;
// Light from the left.
const SIDE_LIGHT: f64 = -0.5;

/// Where a figure is drawn. Several fit into one picture, also small ones at the back.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    /// Offset of the figure's canvas, and its scale: 1 on a stage, 0.3 far behind.
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) scale: f64,
    /// First owner of its parts; from [`FIGURE`] on they get the rim light.
    ///
    /// [`FIGURE`]: super::canvas::FIGURE
    pub(super) owner: u8,
}

/// The parts of a figure, back to front, as owners above the figure's first one.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Tail,
    Body,
    Back,
    Neck,
    Clothes,
    Ears,
    Face,
    Front,
    Top,
}

/// Where the figure stands and how its head is turned.
pub(super) struct Pose {
    ox: f64,
    oy: f64,
    owner: u8,
    /// Scale of the figure: 1 on a stage.
    pub(super) k: f64,
    /// Canvas units per head unit, of the body and of the head.
    pub(super) u: f64,
    pub(super) hu: f64,
    squash: f64,
    hop: f64,
    breath: f64,
    lift: f64,
    pitch: f64,
    turn: (f64, f64),
    tilt: (f64, f64),
    centre: (f64, f64),
}

impl Pose {
    fn new(actor: &Actor, spot: Spot) -> Self {
        let Spot {
            x: ox,
            y: oy,
            scale: k,
            owner,
        } = spot;
        let rig = &actor.rig;
        let u = BODY_SCALE * k;
        let hop = actor.hop.x;
        let mut pose = Self {
            ox,
            oy,
            owner,
            k,
            u,
            hu: u * HEAD_SCALE,
            squash: 1.0 - hop.clamp(-8.0, 8.0) * 0.004,
            hop,
            breath: rig.breath,
            lift: rig.bob + rig.breath * 0.9,
            pitch: rig.pitch,
            turn: ((rig.yaw * 1.3).cos(), rig.yaw.sin()),
            tilt: ((rig.roll * 0.7).cos(), (rig.roll * 0.7).sin()),
            centre: (0.0, 0.0),
        };
        pose.centre = pose.head(0.0, 0.0, 0.0);
        pose
    }

    pub(super) fn owner(&self, part: Part) -> u8 {
        self.owner + part as u8
    }

    /// A head point at depth `z` on the canvas.
    pub(super) fn head(&self, z: f64, x: f64, y: f64) -> (f64, f64) {
        const PIVOT: f64 = 80.0;
        let ((cy, sy), (cr, sr)) = (self.turn, self.tilt);
        let a = x * cy + sy * z;
        let b = y + self.pitch * z + PIVOT;
        let (a, b) = (a * cr - b * sr, a * sr + b * cr);
        let b = b - PIVOT;
        (
            self.ox + (200.0 + a * HEAD_SCALE) * self.u,
            self.oy + (HEAD_Y + self.lift + self.hop + b * HEAD_SCALE) * self.u,
        )
    }

    pub(super) fn at(&self, z: f64) -> impl Fn(f64, f64) -> (f64, f64) + '_ {
        move |x, y| self.head(z, x, y)
    }

    // Like `at`, mirrored for people whose hair parts the other way.
    fn side(&self, z: f64, flip: f64) -> impl Fn(f64, f64) -> (f64, f64) + '_ {
        move |x, y| self.head(z, x * flip, y)
    }

    // The body stands still while the head turns.
    fn body(&self, x: f64, y: f64) -> (f64, f64) {
        let y = (y - 400.0) * self.squash + 400.0 + self.hop * 0.5 + self.breath * 1.3;
        (
            self.ox + (200.0 + (x - 200.0)) * self.u,
            self.oy + y * self.u,
        )
    }

    /// Neck and collar hang under the chin.
    pub(super) fn chest(&self, x: f64, y: f64) -> (f64, f64) {
        self.head(0.0, x, y - 22.0)
    }

    // Head units of a canvas position, around the middle of the head.
    fn lx(&self, x: f64) -> f64 {
        (x - self.centre.0) / self.hu
    }

    fn ly(&self, y: f64) -> f64 {
        (y - self.centre.1) / self.hu
    }
}

// What the steps of drawing one figure share.
struct Figure<'a> {
    person: &'a Person,
    pose: Pose,
    hair: Hair,
    flip: f64,
}

/// Draws `actor` at `spot` from the chest up; `t` drives glints and pokes.
pub(super) fn draw(c: &mut Canvas, actor: &Actor, spot: Spot, t: f64) {
    paint_figure(c, actor, spot, t, None);
}

/// Draws `actor` with the whole body `folk` asks for.
pub(super) fn draw_whole(c: &mut Canvas, actor: &Actor, spot: Spot, t: f64, folk: &Folk) {
    paint_figure(c, actor, spot, t, Some(folk));
}

fn paint_figure(c: &mut Canvas, actor: &Actor, spot: Spot, t: f64, folk: Option<&Folk>) {
    let person = &actor.person;
    let lag = actor.lag.x.clamp(-9.0, 9.0);
    let figure = Figure {
        person,
        pose: Pose::new(actor, spot),
        hair: hair::hair(person.style, person.face.w, lag),
        flip: if person.flip { -1.0 } else { 1.0 },
    };

    let pony = person.style == HairStyle::Pony;
    let band = pony.then(|| figure.ponytail(c, actor));
    match folk {
        Some(folk) => figure.whole_body(c, folk),
        None => figure.torso(c),
    }
    figure.hair_behind(c, actor);
    if let Some(band) = band {
        figure.hair_tie(c, actor, band);
    }
    figure.neck(c);
    let back = folk.is_some_and(|f| f.facing == Facing::Away);
    if !back {
        figure.clothes(c, actor.cloth.x);
        super::dress::draw(c, person, &figure.pose, actor.tag.x);
    }
    figure.head(c, actor);
    if back {
        figure.nape(c, actor);
    } else {
        figure.face_and_hair(c, actor, t);
    }
    if let Some(folk) = folk {
        figure.arms(c, folk, Layer::Front);
    }
}

impl Figure<'_> {
    fn face_and_hair(&self, c: &mut Canvas, actor: &Actor, t: f64) {
        let person = self.person;
        let accessories = outfit::accessories(person);
        face::draw(c, actor, &self.pose, t);
        self.under_hair(c, &accessories);
        self.hair_in_front(c, actor);
        self.over_hair(c, actor, &accessories);
    }

    // A chain of links that swings after the head. Returns where it is tied.
    fn ponytail(&self, c: &mut Canvas, actor: &Actor) -> (f64, f64) {
        const WIDTHS: [f64; 7] = [9.0, 17.0, 21.0, 20.0, 14.0, 7.0, 1.0];
        const BEND: [f64; 6] = [0.15, 0.5, 0.62, 0.3, 0.1, -0.12];
        let (pose, flip) = (&self.pose, self.flip);

        let mut p = (58.0, -66.0);
        let mut left = Vec::new();
        let mut right = Vec::new();
        for (i, width) in WIDTHS.iter().enumerate() {
            let swing = match i {
                0 => 0.0,
                _ => actor.tail[(i - 1).min(5)].x * -0.12 * flip,
            };
            let dir = std::f64::consts::FRAC_PI_2 - BEND[i.min(5)] + swing;
            let (nx, ny) = (-dir.sin(), dir.cos());
            left.extend([p.0 + nx * width, p.1 + ny * width]);
            right.push([p.0 - nx * width, p.1 - ny * width]);
            p = (p.0 + dir.cos() * 28.0, p.1 + dir.sin() * 28.0);
        }
        left.extend(right.iter().rev().flatten());

        let light = |x, y| {
            let (a, b) = (pose.lx(x) * flip, pose.ly(y));
            let g = (a * 0.55 + b * 0.12).sin();
            let streak = if g > 0.75 {
                0.28
            } else if g < -0.8 {
                -0.16
            } else {
                0.0
            };
            let ring = if b < -40.0 && b > -70.0 { 0.2 } else { 0.0 };
            0.4 + streak + ring
        };
        let tail = pose.side(-26.0, flip);
        let hair = Mat::Own(self.person.hair);
        c.fill(
            &[left],
            paint(hair, light).on(pose.owner(Part::Tail)),
            &tail,
        );
        tail(60.0, -64.0)
    }

    // Folds and the light falling over the shoulders.
    fn cloth_light(&self, x: f64, y: f64) -> f64 {
        let pose = &self.pose;
        let a = (x - pose.ox) / pose.u - 200.0;
        let b = (y - pose.oy) / pose.u;
        let mut l =
            0.56 + SIDE_LIGHT * a / 130.0 * 0.24 - ((b - 330.0) / 110.0).clamp(0.0, 1.0) * 0.1;
        let fold = (a * 0.085 + b * 0.03 + 1.0).sin();
        if fold > 0.86 && a.abs() > 34.0 {
            l -= 0.2;
        }
        if fold < -0.93 && b > 300.0 {
            l += 0.12;
        }
        l
    }

    fn torso(&self, c: &mut Canvas) {
        let (p, pose) = (self.person, &self.pose);
        let shirt = Mat::Own(p.shirt);
        let light = |x, y| self.cloth_light(x, y);
        let body = |x, y| pose.body(x, y);
        let outline = path::parse(&bust(p));
        c.fill(
            &outline,
            paint(shirt, light).on(pose.owner(Part::Body)),
            &body,
        );

        // Seams and sleeves.
        for s in [-1.0, 1.0] {
            let seam = [
                200.0 + s * 84.0,
                330.0,
                200.0 + s * 78.0,
                372.0,
                200.0 + s * 82.0,
                402.0,
            ];
            c.crease(&seam, 2.0 * pose.u, &body);
        }
    }

    fn hair_behind(&self, c: &mut Canvas, actor: &Actor) {
        let (pose, flip) = (&self.pose, self.flip);
        let hair = Mat::Own(self.person.hair);
        let back = |x, y| {
            let q = (pose.lx(x) / 7.0).floor();
            let top = if pose.ly(y) < -70.0 { 0.12 } else { 0.0 };
            0.22 + hash(q + 3.0) * 0.1 + top
        };

        for &[x, y, r] in &self.hair.curls {
            let round = [x, y + 8.0, r + 2.0, r + 2.0];
            c.oval(
                round,
                paint(hair, 0.2).on(pose.owner(Part::Back)),
                &pose.at(-24.0),
            );
        }
        if self.hair.curls.is_empty() {
            let outline = if self.person.style == HairStyle::Pony {
                hair::tied_back(actor.lag.x * 0.5)
            } else {
                self.hair.back.clone()
            };
            let outline = path::parse(&outline);
            c.fill(
                &outline,
                paint(hair, back).on(pose.owner(Part::Back)),
                &pose.side(-24.0, flip),
            );
        }

        if let Some([kx, ky, r]) = self.hair.knot {
            let light = |x, y| {
                let q = hypot(pose.lx(x) * flip - kx + 8.0, pose.ly(y) - ky + 8.0);
                0.62 - q * 0.009
            };
            let knot = paint(hair, light).on(pose.owner(Part::Back));
            c.oval([kx, ky, r, r], knot, &pose.side(-26.0, flip));
        }
    }

    // The band of a ponytail and its loose ends.
    fn hair_tie(&self, c: &mut Canvas, actor: &Actor, (x, y): (f64, f64)) {
        let pose = &self.pose;
        let (k, flip, w) = (pose.k, self.flip, actor.tail[0].x);
        let knot = [x, y, 2.6 * k, 3.4 * k];
        c.oval(
            knot,
            paint(Mat::Orange, 0.6).on(pose.owner(Part::Back)),
            &flat,
        );
        let end = [
            x,
            y,
            x + (3.0 * flip + w * 0.5) * k,
            y + 5.0 * k,
            x + (4.0 * flip + w * 1.2) * k,
            y + 9.0 * k,
        ];
        c.stroke(
            &end,
            1.4 * k,
            paint(Mat::Orange, 0.45).on(pose.owner(Part::Back)),
            &flat,
        );
    }

    // The neck, and the chin's shadow on it.
    fn neck(&self, c: &mut Canvas) {
        let (p, pose) = (self.person, &self.pose);
        let w = if p.face.man { 33.0 } else { 25.0 };
        let outline = path::parse(&format!(
            "M{},50L{},138Q0,168 {},138L{w},50Z",
            -w,
            -w - 3.0,
            w + 3.0
        ));
        let light = |x, _| 0.44 + SIDE_LIGHT * pose.lx(x) * 0.003;
        let chest = |x, y| pose.chest(x, y);
        c.fill(
            &outline,
            paint(Mat::Skin, light).on(pose.owner(Part::Neck)),
            &chest,
        );

        let chin = path::parse(&face_path(p, 0.0));
        let below = |x, y| pose.head(4.0, x * 0.92, y + 13.0);
        c.shadow(&chin, -0.2, Mat::Skin, &below);
    }

    fn clothes(&self, c: &mut Canvas, sway: f64) {
        let pose = &self.pose;
        for piece in outfit::clothes(self.person) {
            let outline = path::parse(&piece.path);
            if let Some(width) = piece.line {
                let swung = |x, y| pose.chest(x + (y - 180.0) * 0.02 * sway * 4.0, y);
                for line in &outline {
                    let ink = paint(piece.mat, 0.6).on(pose.owner(Part::Clothes));
                    c.stroke(line, width * pose.u, ink, &swung);
                }
                continue;
            }

            let light = |x, y| {
                let a = pose.lx(x);
                let low = if pose.ly(y) > 175.0 { 0.08 } else { 0.0 };
                let fold = if (a * 0.16 + 2.0).sin() > 0.9 {
                    -0.12
                } else {
                    0.0
                };
                0.58 + SIDE_LIGHT * a * 0.0022 - low + fold
            };
            let swung = |x, y: f64| pose.chest(x + (y - 160.0).max(0.0) * 0.05 * sway, y);
            c.fill(
                &outline,
                paint(piece.mat, light).on(pose.owner(Part::Clothes)),
                &swung,
            );
        }
    }

    // Ears, face, and the shadow the hair throws on the forehead.
    fn head(&self, c: &mut Canvas, actor: &Actor) {
        let (p, pose) = (self.person, &self.pose);
        for s in [-1.0, 1.0] {
            let ear = pose.at(-18.0);
            let outer = [s * (p.face.w + 3.0), 14.0, 11.0, 16.0];
            c.oval(
                outer,
                paint(Mat::Skin, 0.42).on(pose.owner(Part::Ears)),
                &ear,
            );
            let inner = [s * (p.face.w + 4.0), 15.0, 4.0, 8.0];
            c.oval(
                inner,
                paint(Mat::Skin, 0.16).on(pose.owner(Part::Ears)),
                &ear,
            );
        }

        let light = |x, y| {
            let (a, b): (f64, f64) = (pose.lx(x) / p.face.w, pose.ly(y) / 100.0);
            let jaw = if b > 0.78 { 0.1 } else { 0.0 };
            0.64 + (SIDE_LIGHT * a * 0.5 - b * 0.22) * 0.5 - a.abs().powf(5.0) * 0.22 - jaw
        };
        let outline = path::parse(&face_path(p, actor.rig.open * 7.0));
        c.fill(
            &outline,
            paint(Mat::Skin, light).on(pose.owner(Part::Face)),
            &pose.at(0.0),
        );

        let cap = p.has(Extra::Cap);
        if self.hair.curls.is_empty() && !self.hair.bald && !cap {
            let flip = self.flip;
            let below = |x, y| pose.head(6.0, x * flip * 0.98, y + 9.0);
            let front = path::parse(&self.hair.front);
            c.shadow(&front, -0.22, Mat::Skin, &below);
        }
        if cap {
            let peak = [[
                -90.0, -60.0, 90.0, -60.0, 80.0, -22.0, 0.0, -12.0, -80.0, -22.0,
            ]];
            c.shadow(&peak, -0.22, Mat::Skin, &pose.at(8.0));
        }
    }

    fn under_hair(&self, c: &mut Canvas, accessories: &[Piece]) {
        for piece in accessories.iter().filter(|a| a.depth <= 20.0) {
            let outline = path::parse(&piece.path);
            let warp = self.pose.at(piece.depth);
            c.fill(
                &outline,
                paint(piece.mat, 0.5).on(self.pose.owner(Part::Face)),
                &warp,
            );
        }
    }

    fn hair_in_front(&self, c: &mut Canvas, actor: &Actor) {
        let (p, pose) = (self.person, &self.pose);
        let hair = Mat::Own(p.hair);
        for &[qx, qy, r] in &self.hair.curls {
            let light = |x, y| {
                let d = hypot(pose.lx(x) - qx + 5.0, pose.ly(y) - qy + 6.0) / r;
                0.72 - d * 0.4
            };
            c.oval(
                [qx, qy, r, r],
                paint(hair, light).on(pose.owner(Part::Front)),
                &pose.at(15.0),
            );
        }
        if self.hair.curls.is_empty() {
            self.locks(c);
        }

        // A stray strand that bounces.
        let stray = matches!(p.style, HairStyle::Swept | HairStyle::Pony | HairStyle::Bob);
        if stray && !p.has(Extra::Cap) {
            let w = actor.tail[4].x * 3.0 + actor.lag.x;
            let strand = [
                -4.0,
                -112.0,
                2.0 + w * 0.5,
                -124.0,
                14.0 + w * 1.6,
                -131.0 + w.abs() * 0.4,
            ];
            let ink = paint(hair, 0.5).on(pose.owner(Part::Front));
            c.stroke(&strand, 1.4, ink, &pose.side(12.0, self.flip));
        }
    }

    // Front, sides, strands and temples, with a ring of shine.
    fn locks(&self, c: &mut Canvas) {
        let (p, pose) = (self.person, &self.pose);
        let hair = Mat::Own(p.hair);
        let light = |x, y| {
            let (a, b) = (pose.lx(x), pose.ly(y));
            let q = ((a + b * 0.22) / 8.0).floor();
            let n = hash(q + 11.0);
            let f = (a + b * 0.22) / 8.0 - q;
            let ring = -60.0 + a * a * 0.007 + n * 9.0;
            let mut l =
                0.47 + SIDE_LIGHT * a / p.face.w * 0.16 - (b / 100.0).clamp(-0.2, 1.0) * 0.13;
            if (b - ring).abs() < 4.0 + n * 5.0 {
                l += 0.27;
            } else if (b - ring + 16.0).abs() < 2.5 && n > 0.5 {
                l += 0.16;
            }
            if f < 0.14 {
                l -= 0.13;
            }
            l
        };

        let warp = pose.side(15.0, self.flip);
        let front = path::parse(&self.hair.front);
        c.fill(
            &front,
            paint(hair, light).on(pose.owner(Part::Front)),
            &warp,
        );
        if let Some(side) = &self.hair.side {
            c.fill(
                &path::parse(side),
                paint(hair, light).on(pose.owner(Part::Front)),
                &warp,
            );
        }
        for strand in &self.hair.strands {
            for line in path::parse(strand) {
                c.crease(&line, 1.0, &warp);
            }
        }
        if let Some(temple) = &self.hair.temple {
            c.fill(
                &path::parse(temple),
                paint(hair, 0.3).on(pose.owner(Part::Front)),
                &warp,
            );
        }
    }

    // Accessories in front of the hair; the moustache belongs to the face.
    fn over_hair(&self, c: &mut Canvas, actor: &Actor, accessories: &[Piece]) {
        const MOUSTACHE_DEPTH: f64 = 33.0;
        const CAP_DEPTH: f64 = 28.0;
        let (p, pose) = (self.person, &self.pose);
        let front = accessories
            .iter()
            .filter(|a| a.depth > 20.0 && a.depth != MOUSTACHE_DEPTH);
        for piece in front {
            let outline = path::parse(&piece.path);
            let warp = pose.at(piece.depth);
            if let Some(width) = piece.line {
                for line in &outline {
                    let ink = paint(piece.mat, 0.55).on(pose.owner(Part::Top));
                    c.stroke(line, width * pose.u, ink, &warp);
                }
                continue;
            }
            let light = |x, y| {
                let shade = if pose.ly(y) > -62.0 && piece.depth == CAP_DEPTH {
                    0.1
                } else {
                    0.0
                };
                0.56 + SIDE_LIGHT * pose.lx(x) * 0.003 - shade
            };
            c.fill(
                &outline,
                paint(piece.mat, light).on(pose.owner(Part::Top)),
                &warp,
            );
        }

        if p.has(Extra::Cap) {
            let badge = [0.0, -88.0, 8.0, 8.0];
            c.oval(
                badge,
                paint(Mat::Yellow, 0.7).on(pose.owner(Part::Top)),
                &pose.at(34.0),
            );
            let stud = [0.0, -88.0, 3.0, 3.0];
            c.oval(
                stud,
                paint(Mat::RedD, 0.5).on(pose.owner(Part::Top)),
                &pose.at(34.0),
            );
            let cord = [-70.0, -57.0, -30.0, -70.0, 30.0, -70.0, 70.0, -57.0];
            c.stroke(
                &cord,
                1.2,
                paint(Mat::Yellow, 0.6).on(pose.owner(Part::Top)),
                &pose.at(31.0),
            );
        }
        if p.has(Extra::Earrings) {
            self.drops(c, actor.ear.x * 5.0);
        }
    }

    // Earrings that dangle.
    fn drops(&self, c: &mut Canvas, swing: f64) {
        let pose = &self.pose;
        for s in [-1.0, 1.0] {
            let x = s * (self.person.face.w + 1.0);
            let ear = self.pose.at(4.0);
            let chain = [x, 34.0, x + swing, 48.0];
            c.stroke(
                &chain,
                1.0,
                paint(Mat::Yellow, 0.8).on(pose.owner(Part::Top)),
                &ear,
            );
            let drop = [x + swing, 50.0, 5.0, 5.0];
            c.oval(drop, paint(Mat::Red, 0.6).on(pose.owner(Part::Top)), &ear);
        }
    }
}

fn bust(p: &Person) -> String {
    let y = 256.0 + SHOULDERS;
    let w = if p.face.man { 146.0 } else { 122.0 };
    let x = |v: f64| 200.0 + v;
    format!(
        "M{},420C{},{} {},{} {},{}L{},{}C{},{} {},{} {},420Z",
        x(-w),
        x(-w),
        y - 14.0,
        x(-w * 0.74),
        y - 34.0,
        x(-36.0),
        y - 56.0,
        x(36.0),
        y - 56.0,
        x(w * 0.74),
        y - 34.0,
        x(w),
        y - 14.0,
        x(w)
    )
}

// The face's outline; `drop` lets the chin down with an open mouth.
fn face_path(p: &Person, drop: f64) -> String {
    let face = p.face;
    let (w, j, ch, t) = (face.w, face.jaw, face.chin + drop, face.top);
    let (brow, temple) = (t * 0.88, w * 0.6);
    format!(
        "M{},-8C{},{brow} {},{t} 0,{t}C{temple},{t} {w},{brow} {w},-8C{w},34 {},{} {},{}\
         Q0,{} {},{}C{},{} {},34 {},-8Z",
        -w,
        -w,
        -w * 0.6,
        j + 16.0,
        ch - 20.0,
        j * 0.55,
        ch - 3.0,
        ch + 6.0,
        -j * 0.55,
        ch - 3.0,
        -j - 16.0,
        ch - 20.0,
        -w,
        -w
    )
}
