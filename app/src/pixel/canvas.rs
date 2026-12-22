//! The dot canvas: every dot holds a material, a light, an owner and a warmth. The shapes
//! write these; [`Canvas::finish`] turns them into colour.
//!
//! Coordinates are units of the 240 x 120 stage, one unit per dot.

use super::glyphs::GLYPHS;
use super::look::{CELLS, LIGHTS, Light, Mat, Table};
use super::math::{dots, round};

/// Owners from here on are the figure and what is in front of it; they get the rim light.
pub(super) const FIGURE: u8 = 20;
const RIM_DEPTH: usize = 2;
const WARMEST: u8 = 3;

/// The light of a shape: one value, or by position.
pub(super) trait Shade {
    fn at(&self, x: f64, y: f64) -> f64;
}

impl Shade for f64 {
    fn at(&self, _: f64, _: f64) -> f64 {
        *self
    }
}

impl<F: Fn(f64, f64) -> f64> Shade for F {
    fn at(&self, x: f64, y: f64) -> f64 {
        self(x, y)
    }
}

/// What a shape leaves behind.
#[derive(Clone, Copy)]
pub(super) struct Paint<S: Shade> {
    mat: Mat,
    light: S,
    owner: Option<u8>,
}

/// Example: `paint(Mat::Red, 0.6).on(30)`.
pub(super) fn paint<S: Shade>(mat: Mat, light: S) -> Paint<S> {
    Paint {
        mat,
        light,
        owner: None,
    }
}

impl<S: Shade> Paint<S> {
    /// Belonging to a part, so that edges between parts are known.
    pub(super) fn on(mut self, owner: u8) -> Self {
        self.owner = Some(owner);
        self
    }
}

/// Moves a shape's points, for what turns with a head or swings.
pub(super) type Warp<'a> = &'a dyn Fn(f64, f64) -> (f64, f64);

/// The warp that leaves points where they are.
pub(super) fn flat(x: f64, y: f64) -> (f64, f64) {
    (x, y)
}

/// One dot of an area: its index and its centre.
#[derive(Clone, Copy)]
pub(super) struct Cell {
    pub(super) k: usize,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) i: i32,
    pub(super) j: i32,
}

/// What is painted, without colour. Cheap to copy over from the static part of a place.
#[derive(Clone)]
pub(super) struct Layers {
    mat: Vec<u8>,
    light: Vec<f32>,
    owner: Vec<u8>,
    warmth: Vec<u8>,
}

pub(super) struct Canvas {
    w: i32,
    h: i32,
    dots: Layers,
    light: &'static Light,
    // Material ids as stored in `dots`, with their colours.
    mats: Vec<Mat>,
    tables: Vec<Table>,
}

impl Canvas {
    pub(super) fn new(w: i32, h: i32, light: &'static Light) -> Self {
        let n = (w * h) as usize;
        let dots = Layers {
            mat: vec![0; n],
            light: vec![0.0; n],
            owner: vec![0; n],
            warmth: vec![0; n],
        };
        Self {
            w,
            h,
            dots,
            light,
            mats: Vec::new(),
            tables: Vec::new(),
        }
    }

    pub(super) fn light(&self) -> &'static Light {
        self.light
    }

    pub(super) fn save(&self) -> Layers {
        self.dots.clone()
    }

    pub(super) fn restore(&mut self, saved: &Layers) {
        self.dots.clone_from(saved);
    }

    fn id(&mut self, mat: Mat) -> u8 {
        if let Some(id) = self.mats.iter().position(|m| *m == mat) {
            return id as u8;
        }

        self.mats.push(mat);
        self.tables.push(self.light.table(mat));
        (self.mats.len() - 1) as u8
    }

    // Writes a whole dot.
    fn set(&mut self, k: usize, mat: u8, light: f64, owner: Option<u8>) {
        self.dots.mat[k] = mat;
        self.dots.light[k] = light as f32;
        if let Some(owner) = owner {
            self.dots.owner[k] = owner;
        }
        self.dots.warmth[k] = 0;
    }

    pub(super) fn is(&self, k: usize, mat: Mat) -> bool {
        self.mats.get(usize::from(self.dots.mat[k])) == Some(&mat)
    }

    pub(super) fn owner(&self, k: usize) -> u8 {
        self.dots.owner[k]
    }

    /// Changes what a dot is made of; owner and warmth stay.
    pub(super) fn recast(&mut self, k: usize, mat: Mat, light: f64) {
        self.dots.mat[k] = self.id(mat);
        self.dots.light[k] = light as f32;
    }

    pub(super) fn brighten(&mut self, k: usize, by: f64) {
        self.dots.light[k] = (f64::from(self.dots.light[k]) + by) as f32;
    }

    /// Replaces a dot completely.
    pub(super) fn stamp<S: Shade>(&mut self, k: usize, p: Paint<S>, x: f64, y: f64) {
        let mat = self.id(p.mat);
        self.set(k, mat, p.light.at(x, y), p.owner);
    }

    /// The dots of the area `[x0, y0, x1, y1]`, row by row.
    pub(super) fn cells(&self, [x0, y0, x1, y1]: [f64; 4]) -> impl Iterator<Item = Cell> + use<> {
        let w = self.w;
        let columns = dots(x0).max(0)..dots(x1).min(w);
        (dots(y0).max(0)..dots(y1).min(self.h)).flat_map(move |j| {
            columns.clone().map(move |i| Cell {
                k: (j * w + i) as usize,
                x: f64::from(i) + 0.5,
                y: f64::from(j) + 0.5,
                i,
                j,
            })
        })
    }

    /// A rectangle `[x, y, width, height]`, at least one dot wide. Without an owner it
    /// clears the one below.
    pub(super) fn rect<S: Shade>(&mut self, [x, y, w, h]: [f64; 4], p: Paint<S>) {
        let (x0, y0) = (dots(x).max(0), dots(y).max(0));
        let x1 = self.w.min((dots(x) + 1).max(dots(x + w)));
        let y1 = self.h.min((dots(y) + 1).max(dots(y + h)));
        let mat = self.id(p.mat);
        for j in y0..y1 {
            for i in x0..x1 {
                let light = p.light.at(f64::from(i), f64::from(j));
                let k = (j * self.w + i) as usize;
                self.set(k, mat, light, Some(p.owner.unwrap_or(0)));
            }
        }
    }

    /// One dot by its column and row.
    pub(super) fn dot(&mut self, i: i32, j: i32, p: Paint<f64>) {
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return;
        }

        let mat = self.id(p.mat);
        self.set((j * self.w + i) as usize, mat, p.light, p.owner);
    }

    /// The dot at a position.
    pub(super) fn point(&mut self, x: f64, y: f64, p: Paint<f64>) {
        self.dot(dots(x), dots(y), p);
    }

    /// Fills outlines by non-zero winding.
    pub(super) fn fill<S: Shade, L: AsRef<[f64]>>(&mut self, lines: &[L], p: Paint<S>, warp: Warp) {
        let mat = self.id(p.mat);
        self.scan(lines, warp, |canvas, cell| {
            let light = p.light.at(cell.x, cell.y);
            canvas.set(cell.k, mat, light, p.owner);
        });
    }

    /// Like [`Canvas::fill`], but only changes the light of one material: a shadow.
    pub(super) fn shadow<L: AsRef<[f64]>>(&mut self, lines: &[L], by: f64, only: Mat, warp: Warp) {
        let only = self.id(only);
        self.scan(lines, warp, |canvas, cell| {
            if canvas.dots.mat[cell.k] == only {
                canvas.brighten(cell.k, by);
            }
        });
    }

    fn scan<L: AsRef<[f64]>>(
        &mut self,
        lines: &[L],
        warp: Warp,
        mut visit: impl FnMut(&mut Self, Cell),
    ) {
        let (edges, top, bottom) = edges(lines, warp);
        let mut crossings: Vec<(f64, i32)> = Vec::new();
        for j in (top.floor().max(0.0) as i32)..self.h.min(bottom.ceil() as i32) {
            let y = f64::from(j) + 0.5;
            crossings.clear();
            crossings.extend(
                edges
                    .iter()
                    .filter(|e| y >= e.top && y < e.bottom)
                    .map(|e| (e.x + (y - e.top) * e.slope, e.turn)),
            );
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));

            let mut winding = 0;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if winding == 0 {
                    continue;
                }
                for i in dots(pair[0].0).max(0)..dots(pair[1].0).min(self.w) {
                    let k = (j * self.w + i) as usize;
                    let x = f64::from(i) + 0.5;
                    visit(self, Cell { k, x, y, i, j });
                }
            }
        }
    }

    /// An ellipse.
    pub(super) fn oval<S: Shade>(&mut self, [cx, cy, rx, ry]: [f64; 4], p: Paint<S>, warp: Warp) {
        const CORNERS: u32 = 20;
        let line: Vec<f64> = (0..CORNERS)
            .flat_map(|i| {
                let a = f64::from(i) / f64::from(CORNERS) * std::f64::consts::TAU;
                [cx + a.cos() * rx, cy + a.sin() * ry]
            })
            .collect();
        self.fill(&[line], p, warp);
    }

    /// A line of some width through the points `x0, y0, x1, y1, …`.
    pub(super) fn stroke(&mut self, points: &[f64], width: f64, p: Paint<f64>, warp: Warp) {
        let mat = self.id(p.mat);
        self.trace(points, width, warp, |canvas, k| {
            canvas.set(k, mat, p.light, p.owner);
        });
    }

    /// A line that only darkens what is there: seams and strands.
    pub(super) fn crease(&mut self, points: &[f64], width: f64, warp: Warp) {
        const DARKER: f64 = -0.14;
        self.trace(points, width, warp, |canvas, k| canvas.brighten(k, DARKER));
    }

    fn trace(
        &mut self,
        points: &[f64],
        width: f64,
        warp: Warp,
        mut visit: impl FnMut(&mut Self, usize),
    ) {
        let thick = dots(width).max(1);
        let half = (thick - 1) / 2;
        let mut from = warp(points[0], points[1]);
        for point in points.chunks_exact(2).skip(1) {
            let to = warp(point[0], point[1]);
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let steps = (dx.abs().max(dy.abs()).ceil() as i32).max(1);
            for q in 0..=steps {
                let x = (from.0 + dx * f64::from(q) / f64::from(steps)).floor() as i32 - half;
                let y = (from.1 + dy * f64::from(q) / f64::from(steps)).floor() as i32 - half;
                self.square(x, y, thick, &mut visit);
            }
            from = to;
        }
    }

    // The pen of a stroke.
    fn square(&mut self, x: i32, y: i32, size: i32, visit: &mut impl FnMut(&mut Self, usize)) {
        for row in y.max(0)..(y + size).min(self.h) {
            for column in x.max(0)..(x + size).min(self.w) {
                visit(self, (row * self.w + column) as usize);
            }
        }
    }

    /// Letters as dots; `size` in units. Only what `tools/pixel-glyphs.sh` has made.
    pub(super) fn text(&mut self, text: &str, x: f64, y: f64, size: f64, p: Paint<f64>) {
        const SMALLEST: f64 = 7.0;
        let px = round(size).max(SMALLEST) as u32;
        let glyph = GLYPHS.iter().find(|g| g.0 == text && g.1 == px);
        debug_assert!(glyph.is_some(), "no glyphs for {text} at {px}");
        let Some((_, _, mask)) = glyph else {
            return;
        };

        for d in mask.chunks_exact(2) {
            self.dot(dots(x) + i32::from(d[0]), dots(y) + i32::from(d[1]), p);
        }
    }

    /// Light and warmth falling on what is there already.
    pub(super) fn glow(&mut self, area: [f64; 4], strength: impl Fn(f64, f64) -> f64) {
        for cell in self.cells(area) {
            let v = strength(cell.x, cell.y);
            if v <= 0.0 {
                continue;
            }
            self.brighten(cell.k, v * 0.34);
            let warmth = round(v * 3.0).min(f64::from(WARMEST)) as u8;
            self.dots.warmth[cell.k] = self.dots.warmth[cell.k].max(warmth);
        }
    }

    // Light on the right edge of the figure.
    fn rim(&mut self) {
        let ink = self.mats.iter().position(|m| *m == Mat::Ink);
        let (w, rim) = (self.w as usize, self.light.rim);
        for y in 1..self.h as usize {
            for x in 0..w - 2 {
                let k = y * w + x;
                let inked = ink == Some(usize::from(self.dots.mat[k]));
                if self.dots.owner[k] < FIGURE || inked {
                    continue;
                }

                let edge = (1..=RIM_DEPTH).find(|q| x + q < w && self.dots.owner[k + q] < FIGURE);
                if let Some(q) = edge {
                    let fade = 1.0 - (q - 1) as f64 / (RIM_DEPTH + 1) as f64;
                    self.brighten(k, rim * fade);
                    self.dots.warmth[k] = WARMEST;
                }
            }
        }
    }

    /// Rim light, then colour: RGBA into `out`, four bytes per dot.
    pub(super) fn finish(&mut self, out: &mut [u8]) {
        self.rim();
        let w = self.w as usize;
        for (k, pixel) in out.chunks_exact_mut(4).enumerate() {
            let v = f64::from(self.dots.light[k]);
            let top = (LIGHTS - 1) as f64;
            let level = if v <= 0.0 {
                0
            } else if v >= 1.0 {
                LIGHTS - 1
            } else {
                (v * top + 0.5) as usize
            };
            let cell = (((k / w) & 3) << 2) + ((k % w) & 3);
            let shade = usize::from(self.dots.warmth[k]) * LIGHTS + level;
            let table = &self.tables[usize::from(self.dots.mat[k])];
            pixel.copy_from_slice(&table[shade * CELLS + cell]);
        }
    }
}

struct Edge {
    top: f64,
    bottom: f64,
    x: f64,
    slope: f64,
    turn: i32,
}

// The non-flat edges of warped outlines, and the rows they span.
fn edges<L: AsRef<[f64]>>(lines: &[L], warp: Warp) -> (Vec<Edge>, f64, f64) {
    let mut edges = Vec::new();
    let (mut top, mut bottom) = (1e9_f64, -1e9_f64);
    for line in lines {
        let line = line.as_ref();
        let [.., x, y] = *line else {
            continue;
        };
        let mut a = warp(x, y);
        for point in line.chunks_exact(2) {
            let b = warp(point[0], point[1]);
            if a.1 != b.1 {
                let ((x0, y0), (_, y1), turn) = if a.1 < b.1 { (a, b, 1) } else { (b, a, -1) };
                let slope = (b.0 - a.0) / (b.1 - a.1);
                edges.push(Edge {
                    top: y0,
                    bottom: y1,
                    x: x0,
                    slope,
                    turn,
                });
            }
            top = top.min(b.1);
            bottom = bottom.max(b.1);
            a = b;
        }
    }
    (edges, top, bottom)
}
