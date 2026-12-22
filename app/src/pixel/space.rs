//! Places with depth: a camera, a room in perspective, boxes, and drawing far before near.
//!
//! Positions are `(x, y, z)`: `x` and `y` as on the back wall seen head on, `z` how far a
//! thing is, 1 at the back wall, 0.5 half way to the eye and so twice as large. Where the
//! vanishing point sits on the screen, the eye's turn and the height of people are the
//! camera's to choose.
//!
//! ```text
//!   seen from above          back wall z = 1
//!                        xl ------------------ xr
//!                          \                  /      left and right wall
//!                           \     x, z       /
//!                            \      *       /
//!                             \            /
//!                                  eye  (vx, z = 0), turned by `yaw`
//! ```

use super::canvas::{Canvas, Sheet, paint};
use super::look::Mat;
use super::math::{hash, hypot};
use super::{STAGE_H, STAGE_W};

// The focal length in dots unless a camera says otherwise. It shows when turned, and
// in [`Camera::met`].
const FOCAL: f64 = 170.0;
// How near a side wall's picture reaches unless a camera says otherwise.
const NEAR: f64 = 0.3;
// Turned, nothing is projected from closer to the eye than this.
const CLOSEST: f64 = 0.04;

/// Where one looks from. Start with [`Camera::new`] and add what differs.
#[derive(Clone, Copy)]
pub(super) struct Camera {
    /// The vanishing point head on; `vy` is the horizon.
    vx: f64,
    vy: f64,
    xl: f64,
    xr: f64,
    yt: f64,
    yb: f64,
    near: f64,
    yaw: f64,
    focal: f64,
    cx: f64,
    cy: f64,
    eye: f64,
}

impl Camera {
    /// `vanish` is the vanishing point, `across` and `height` the back wall: left and
    /// right, ceiling and floor.
    pub(super) const fn new(vanish: [f64; 2], across: [f64; 2], height: [f64; 2]) -> Self {
        Self {
            vx: vanish[0],
            vy: vanish[1],
            xl: across[0],
            xr: across[1],
            yt: height[0],
            yb: height[1],
            near: NEAR,
            yaw: 0.0,
            focal: FOCAL,
            cx: vanish[0],
            cy: vanish[1],
            eye: height[1] - vanish[1],
        }
    }

    /// The nearest `z` a side wall's or floor's picture still grows to.
    #[allow(dead_code)]
    pub(super) const fn near(self, near: f64) -> Self {
        Self { near, ..self }
    }

    /// Turned about the eye by `yaw` radians, positive to the right: two vanishing
    /// points.
    pub(super) const fn turned(self, yaw: f64) -> Self {
        Self { yaw, ..self }
    }

    /// The focal length in dots; longer is a flatter perspective.
    pub(super) const fn focal(self, focal: f64) -> Self {
        Self { focal, ..self }
    }

    /// Where the vanishing point shows on the stage, apart from where the eye is: the
    /// picture shifted, so that it does not sit in the middle.
    pub(super) const fn center(self, [cx, cy]: [f64; 2]) -> Self {
        Self { cx, cy, ..self }
    }

    /// How high a standing adult's eyes are above the floor, on the back wall. Less than
    /// floor minus horizon looks down on people, more looks up.
    pub(super) const fn eye(self, eye: f64) -> Self {
        Self { eye, ..self }
    }

    pub(super) fn eye_height(&self) -> f64 {
        self.eye
    }

    /// The floor's `y`.
    pub(super) fn floor(&self) -> f64 {
        self.yb
    }

    /// How far a thing on the floor plan is, in the sense of `z`: what draws over what,
    /// and `1 / depth` is how large it looks.
    pub(super) fn depth(&self, x: f64, z: f64) -> f64 {
        if self.yaw == 0.0 {
            return z;
        }
        z * self.yaw.cos() + (x - self.vx) * self.yaw.sin() / self.focal
    }

    /// Where a position shows on the stage.
    pub(super) fn project(&self, [x, y, z]: [f64; 3]) -> (f64, f64) {
        let (mut across, mut depth) = (x - self.vx, z);
        if self.yaw != 0.0 {
            depth = self.depth(x, z).max(CLOSEST);
            across = across * self.yaw.cos() - z * self.focal * self.yaw.sin();
        }
        (self.cx + across / depth, self.cy + (y - self.vy) / depth)
    }

    // What the ray through a dot of the stage hits.
    fn hit(&self, x: f64, y: f64) -> Hit {
        let (dx, dy) = (x - self.cx, y - self.cy);
        let (across, into) = self.ray(dx);

        let wall = |way: f64, low: f64, high: f64| match way {
            w if w > 0.0 => high / w,
            w if w < 0.0 => low / w,
            _ => f64::INFINITY,
        };
        let back = if into > 0.0 {
            1.0 / into
        } else {
            f64::INFINITY
        };
        let side = wall(across, self.xl - self.vx, self.xr - self.vx);
        let level = wall(dy, self.yt - self.vy, self.yb - self.vy);
        let far = back.min(side).min(level);

        let face = if far == back {
            Face::Back
        } else if side < level {
            if across > 0.0 {
                Face::Right
            } else {
                Face::Left
            }
        } else if dy > 0.0 {
            Face::Floor
        } else {
            Face::Ceiling
        };
        Hit {
            face,
            x: self.vx + across * far,
            y: self.vy + dy * far,
            z: (into * far).max(CLOSEST),
        }
    }

    /// The `z` of something `metres` from the eye, for a place measured in tenths of a
    /// metre: `x` across, `y` down with the ground at 0, so the camera's floor is 0.
    /// `z` above 1 is beyond the back plane.
    #[allow(dead_code)]
    pub(super) fn met(&self, metres: f64) -> f64 {
        metres * 10.0 / self.focal
    }

    /// A thing standing on the floor, so that nothing floats: `draw` paints it around
    /// `(0, 0)`, its foot, as large as it is in its own plane. It gets a shadow `rx` wide
    /// (none at 0). Add it to a [`DrawList`] at depth `z`.
    #[allow(dead_code)]
    pub(super) fn foot(
        &self,
        c: &mut Canvas,
        [x, z]: [f64; 2],
        rx: f64,
        draw: impl FnOnce(&mut Canvas),
    ) {
        if rx > 0.0 {
            self.floor_shadow(c, x, z, rx, 0.26);
        }
        let (at_x, at_y) = self.project([x, self.yb, z]);
        c.placed([0.0, 0.0], [at_x, at_y], 1.0 / z, draw);
    }

    /// Straw mats with dark borders, their seams at least a dot wide from any distance.
    #[allow(dead_code)]
    pub(super) fn tatami(&self, width: f64, length: f64) -> Surface<'static> {
        const SEAM: f64 = 0.09;
        let drop = self.yb - self.vy;
        Surface::dots(move |u, v, towards| {
            let z = 1.0 / (1.0 + towards);
            let thin = (1.1 * length * z * z / drop / 0.7).max(SEAM);
            let (x, d) = (u * width, v * length);
            let along = x + ((d / 2.0).floor() % 2.0) * 21.0;
            if along % 42.0 < 1.4 || d % 2.0 < thin {
                return (Mat::Dark, 0.34);
            }
            let weave = if (d * 14.0).floor() % 2.0 != 0.0 {
                0.035
            } else {
                0.0
            };
            let shade = ((along / 42.0).floor() % 2.0) * 0.05;
            (Mat::Green, 0.6 + weave - shade)
        })
    }

    /// The room: every dot of the stage looks up what it sees.
    pub(super) fn room(&self, c: &mut Canvas, room: &Room) {
        for cell in c.cells([0.0, 0.0, f64::from(STAGE_W), f64::from(STAGE_H)]) {
            let hit = self.hit(cell.x, cell.y);
            let (surface, u, v, lift) = self.look_up(room, &hit);
            c.own(cell.k, 0);
            match surface {
                Some(Surface::Sheet(sheet)) => {
                    c.paste(cell.k, sheet, sheet.at(u, v), lift, 0);
                }
                Some(Surface::Dots(dot)) => {
                    let (mat, light) = dot(u, v, 1.0 / hit.z - 1.0);
                    c.stamp(cell.k, paint(mat, light + lift).on(0), cell.x, cell.y);
                }
                None => {}
            }
        }
    }

    // The surface hit, where on it, and how its corners darken it.
    fn look_up<'r, 'a>(
        &self,
        room: &'r Room<'a>,
        hit: &Hit,
    ) -> (&'r Option<Surface<'a>>, f64, f64, f64) {
        const CORNER_DARK: f64 = 0.13;
        const CORNER_REACH: f64 = 3.4;
        const SIDE_DARK: f64 = 0.07;
        // Units along a side wall per unit of `1 / z`.
        const ALONG: f64 = 16.0;
        let Hit { face, x, y, z } = *hit;
        let corner = |q: f64| -CORNER_DARK * (1.0 - q / CORNER_REACH).max(0.0);
        let towards = ((1.0 - z) / (1.0 - self.near)).clamp(0.0, 0.999);
        let across = (x - self.xl) / (self.xr - self.xl);
        let down = (y - self.yt) / (self.yb - self.yt);
        let from_back = (1.0 / z - 1.0) * ALONG;

        match face {
            Face::Back => {
                let edge = (x - self.xl)
                    .min(self.xr - x)
                    .min(self.yb - y)
                    .min(y - self.yt);
                (&room.back, across, down, corner(edge))
            }
            Face::Left | Face::Right => {
                let surface = if face == Face::Left {
                    &room.left
                } else {
                    &room.right
                };
                let edge = (self.yb - y).min(y - self.yt).min(from_back);
                let lift = -SIDE_DARK + (1.0 - z) * 0.05 + corner(edge);
                (surface, towards, down, lift)
            }
            Face::Floor | Face::Ceiling => {
                let surface = if face == Face::Floor {
                    &room.floor
                } else {
                    &room.ceiling
                };
                let edge = (x - self.xl).min(self.xr - x).min(from_back);
                (surface, across, towards, corner(edge))
            }
        }
    }

    /// Dark under and beside a thing on the floor, `rx` wide on the back wall.
    pub(super) fn floor_shadow(&self, c: &mut Canvas, x: f64, z: f64, rx: f64, by: f64) {
        let (cx, cy) = self.project([x, self.yb, z]);
        let r = rx / self.depth(x, z);
        let h = r * ((self.yb - self.vy) / 150.0).clamp(0.08, 0.6);
        for cell in c.cells([cx - r, cy - h, cx + r, cy + h]) {
            let q = hypot((cell.x - cx) / r, (cell.y - cy) / h);
            if q < 1.0 {
                c.brighten(cell.k, -by * ((1.0 - q) * 2.4).min(1.0));
            }
        }
    }

    /// Patches of sunlight on the floor from `x1` to `x0`, at each `z` and `width` deep.
    /// None at night.
    pub(super) fn sun_floor(&self, c: &mut Canvas, [x0, x1]: [f64; 2], zs: &[f64], width: f64) {
        const SLANT: f64 = 0.03;
        if c.light().night {
            return;
        }
        for &z in zs {
            let at = |x, z| {
                let (x, y) = self.project([x, self.yb, z]);
                [x, y]
            };
            let patch = [
                at(x1, z),
                at(x1, z - width),
                at(x0, z - width - SLANT),
                at(x0, z - SLANT),
            ];
            c.sunlight(patch.as_flattened());
        }
    }

    /// A box on the floor or up in the air, with the faces the eye can see.
    pub(super) fn cuboid(&self, c: &mut Canvas, b: &Cuboid) {
        let ([x0, x1], [y0, y1], [z0, z1]) = (b.x, b.y, b.z);
        let p = |x, y, z| self.project([x, y, z]);
        let light = b.light;

        if y0 > self.vy {
            let top = [p(x0, y0, z1), p(x1, y0, z1), p(x1, y0, z0), p(x0, y0, z0)];
            quad(c, top, b.top, light + 0.16);
        } else if y1 < self.vy {
            let under = [p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, z0), p(x0, y1, z0)];
            quad(c, under, b.mat, light - 0.16);
        }
        // A side shows if the eye is beyond its plane.
        if x0 > self.vx {
            let left = [p(x0, y0, z1), p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1)];
            quad(c, left, b.mat, light - 0.15);
        }
        if x1 < self.vx {
            let right = [p(x1, y0, z1), p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1)];
            quad(c, right, b.mat, light + b.right);
        }

        let front = [p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0)];
        quad(c, front, b.mat, light);
        if b.edged {
            let ((ax, ay), (bx, by)) = (p(x0, y0, z0), p(x1, y0, z0));
            let edge = paint(b.top, light + 0.3);
            c.stroke(&[ax, ay, bx, by], 0.8, edge, &super::canvas::flat);
        }
    }

    /// Draws things given in the back wall's own coordinates, as seen head on, where
    /// the camera shows the wall; `z` other than 1 puts them nearer or farther.
    pub(super) fn wall(&self, c: &mut Canvas, z: f64, draw: impl FnOnce(&mut Canvas)) {
        let to = self.project([self.vx, self.vy, 1.0]);
        c.placed([self.vx, self.vy], [to.0, to.1], 1.0 / z, draw);
    }

    /// Something flat that hangs along a wall and may move: `draw` paints a sheet of
    /// `size` dots, which is seen through the camera across `span` and `rows` (`y`).
    /// Example, a screen on the right wall:
    /// `CAM.hang(c, Wall::Side(180.0), [0.92, 0.7], [34.0, 57.0], [34, 25], tv)`.
    pub(super) fn hang(
        &self,
        c: &mut Canvas,
        wall: Wall,
        [a, b]: [f64; 2],
        [y0, y1]: [f64; 2],
        size: [i32; 2],
        draw: impl FnOnce(&mut Canvas),
    ) {
        let sheet = c.sheet(size, draw);
        let corner = |along: f64, y| match wall {
            Wall::Back(z) => self.project([along, y, z]),
            Wall::Side(x) => self.project([x, y, along]),
        };
        let corners = [corner(a, y0), corner(b, y0), corner(a, y1), corner(b, y1)];
        let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for (x, y) in corners {
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
        }

        for cell in c.cells(bounds) {
            let (dx, dy) = (cell.x - self.cx, cell.y - self.cy);
            let (across, into) = self.ray(dx);
            let (far, along) = match wall {
                Wall::Back(z) => {
                    let far = z / into;
                    (far, self.vx + across * far)
                }
                Wall::Side(x) => {
                    let far = (x - self.vx) / across;
                    (far, far * into)
                }
            };
            let u = (along - a) / (b - a);
            let v = (self.vy + dy * far - y0) / (y1 - y0);
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let dot = sheet.at(u, v);
            c.paste(cell.k, &sheet, dot, 0.0, sheet.owner(dot));
        }
    }

    // The way across and into the room of the ray `dx` dots beside the vanishing point,
    // per unit of `z` head on.
    fn ray(&self, dx: f64) -> (f64, f64) {
        if self.yaw == 0.0 {
            return (dx, 1.0);
        }
        let (sin, cos) = self.yaw.sin_cos();
        let u = dx / self.focal;
        ((u * cos + sin) * self.focal, cos - u * sin)
    }

    /// Draws a flat thing, made around `anchor`, standing at a position and sized by its
    /// depth, `k` times as large.
    pub(super) fn stand(
        &self,
        c: &mut Canvas,
        anchor: [f64; 2],
        at: [f64; 3],
        k: f64,
        draw: impl FnOnce(&mut Canvas),
    ) {
        let (x, y) = self.project(at);
        c.placed(anchor, [x, y], k / self.depth(at[0], at[2]), draw);
    }
}

/// A wall [`Camera::hang`] can hang things along.
#[derive(Clone, Copy)]
pub(super) enum Wall {
    /// The back wall or one in front of it, at this `z`; spans are `x`.
    Back(f64),
    /// A side wall at this `x`; spans are `z`.
    Side(f64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Back,
    Left,
    Right,
    Floor,
    Ceiling,
}

struct Hit {
    face: Face,
    x: f64,
    y: f64,
    z: f64,
}

/// What covers one side of a room.
pub(super) enum Surface<'a> {
    /// A sheet stretched over it; along side walls, floor and ceiling from the back
    /// towards the eye.
    Sheet(&'a Sheet),
    /// Material and light at `(u, v)`, 0..1 across it; the third number is the way from
    /// the back wall towards the eye, `1 / z - 1`.
    Dots(Box<dyn Fn(f64, f64, f64) -> (Mat, f64) + 'a>),
}

impl<'a> Surface<'a> {
    pub(super) fn dots(dot: impl Fn(f64, f64, f64) -> (Mat, f64) + 'a) -> Self {
        Surface::Dots(Box::new(dot))
    }

    /// Floor boards, seen lengthwise; `length` is how many units the floor is deep.
    #[allow(dead_code)]
    pub(super) fn planks(width: f64, length: f64) -> Self {
        Self::dots(move |u, v, _| {
            let x = u * width;
            let row = (x / 7.0).floor();
            let gap = if (x / 7.0) % 1.0 < 0.07 { 0.16 } else { 0.0 };
            let end = (v * length + hash(row) * 20.0) % 17.0 < 0.5;
            let light = 0.58 + hash(row) * 0.1 - gap - if end { 0.14 } else { 0.0 };
            (Mat::Wood, light)
        })
    }

    /// Square tiles, every other one `checker` lighter.
    #[allow(dead_code)]
    pub(super) fn tiles(width: f64, rows: f64, mat: Mat, light: f64, checker: f64) -> Self {
        Self::dots(move |u, v, _| {
            let odd = ((u * width / 9.0).floor() + (v * rows).floor()) % 2.0 != 0.0;
            (mat, light + if odd { checker } else { 0.0 })
        })
    }
}

/// The sides of a room; a side left out keeps what was painted before.
#[derive(Default)]
pub(super) struct Room<'a> {
    pub(super) back: Option<Surface<'a>>,
    pub(super) left: Option<Surface<'a>>,
    pub(super) right: Option<Surface<'a>>,
    pub(super) floor: Option<Surface<'a>>,
    pub(super) ceiling: Option<Surface<'a>>,
}

/// A box for [`Camera::cuboid`].
#[derive(Clone, Copy)]
pub(super) struct Cuboid {
    x: [f64; 2],
    y: [f64; 2],
    z: [f64; 2],
    mat: Mat,
    light: f64,
    top: Mat,
    // Light of the right side against the front.
    right: f64,
    edged: bool,
}

impl Cuboid {
    /// From `x`, `y`, `z` ranges; `z` is `[near, far]`.
    pub(super) fn new(x: [f64; 2], y: [f64; 2], z: [f64; 2], mat: Mat, light: f64) -> Self {
        Self {
            x,
            y,
            z,
            mat,
            light,
            top: mat,
            right: -0.1,
            edged: false,
        }
    }

    pub(super) fn top(self, top: Mat) -> Self {
        Self { top, ..self }
    }

    /// How much lighter than the front the right side is.
    #[allow(dead_code)]
    pub(super) fn right_side(self, right: f64) -> Self {
        Self { right, ..self }
    }

    /// With a bright line along the front of the top.
    pub(super) fn edged(self) -> Self {
        Self {
            edged: true,
            ..self
        }
    }
}

/// Four corners on the stage, filled.
pub(super) fn quad(c: &mut Canvas, corners: [(f64, f64); 4], mat: Mat, light: f64) {
    let points = corners.map(|(x, y)| [x, y]);
    c.fill(
        &[points.as_flattened()],
        paint(mat, light),
        &super::canvas::flat,
    );
}

/// What a place draws in front of one another: add in any order, painted farthest first.
/// Things equally near keep the order they were added in.
#[derive(Default)]
pub(super) struct DrawList<'a>(Vec<(f64, Draw<'a>)>);

type Draw<'a> = Box<dyn FnOnce(&mut Canvas) + 'a>;

impl<'a> DrawList<'a> {
    /// `depth` is [`Camera::depth`]; head on it is `z`.
    pub(super) fn add(&mut self, depth: f64, draw: impl FnOnce(&mut Canvas) + 'a) {
        self.0.push((depth, Box::new(draw)));
    }

    pub(super) fn paint(mut self, c: &mut Canvas) {
        self.0.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, draw) in self.0 {
            draw(c);
        }
    }
}
