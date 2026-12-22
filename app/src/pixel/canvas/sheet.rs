//! Pictures of their own, and drawing only where the picture allows it.

use super::{CLEAR, Canvas, Layers, View};
use crate::pixel::look::Mat;

// The light of a sheet before anything is painted on it.
const BLANK_LIGHT: f32 = 0.5;

/// A flat picture painted once and looked up later: a wall seen at an angle, a train.
/// Dots nothing was painted on are transparent.
pub(in crate::pixel) struct Sheet {
    w: i32,
    h: i32,
    dots: Layers,
}

impl Sheet {
    /// The dot at `(u, v)`, both 0..1 across the sheet.
    pub(in crate::pixel) fn at(&self, u: f64, v: f64) -> usize {
        let pick = |part: f64, n: i32| (part * f64::from(n)).floor().clamp(0.0, f64::from(n - 1));
        (pick(v, self.h) * f64::from(self.w) + pick(u, self.w)) as usize
    }

    pub(in crate::pixel) fn owner(&self, dot: usize) -> u8 {
        self.dots.owner[dot]
    }
}

impl Canvas {
    /// Paints a sheet of `w` x `h` dots with the same shapes as the stage.
    pub(in crate::pixel) fn sheet(
        &mut self,
        [w, h]: [i32; 2],
        draw: impl FnOnce(&mut Canvas),
    ) -> Sheet {
        let n = (w * h) as usize;
        let blank = Layers {
            mat: vec![CLEAR; n],
            light: vec![BLANK_LIGHT; n],
            owner: vec![0; n],
            warmth: vec![0; n],
        };
        let outer = (
            std::mem::replace(&mut self.dots, blank),
            std::mem::replace(&mut self.w, w),
            std::mem::replace(&mut self.h, h),
            std::mem::replace(&mut self.view, View::STAGE),
        );
        draw(self);
        let dots;
        (dots, self.w, self.h, self.view) = (
            std::mem::replace(&mut self.dots, outer.0),
            outer.1,
            outer.2,
            outer.3,
        );
        Sheet { w, h, dots }
    }

    /// Copies a sheet's dot onto dot `k`, `lift` lighter. Transparent dots leave it as
    /// it is.
    pub(in crate::pixel) fn paste(
        &mut self,
        k: usize,
        sheet: &Sheet,
        dot: usize,
        lift: f64,
        owner: u8,
    ) {
        if sheet.dots.mat[dot] == CLEAR {
            return;
        }

        self.dots.mat[k] = sheet.dots.mat[dot];
        self.dots.light[k] = (f64::from(sheet.dots.light[dot]) + lift) as f32;
        self.dots.warmth[k] = sheet.dots.warmth[dot];
        self.dots.owner[k] = owner;
    }

    /// Draws only on the dots where `ok` holds for the picture as it is now: behind a
    /// window, onto the sky. Example: `c.through(on_sky, |c| clouds(c, t))`.
    pub(in crate::pixel) fn through(
        &mut self,
        ok: impl Fn(&Canvas, usize) -> bool,
        draw: impl FnOnce(&mut Canvas),
    ) {
        let hidden: Vec<usize> = (0..self.dots.mat.len()).filter(|&k| !ok(self, k)).collect();
        let mut before = self.spare.pop().unwrap_or_else(|| self.dots.clone());
        before.copy_from(&self.dots);
        draw(self);
        for k in hidden {
            self.dots.copy_dot(k, &before);
        }
        self.spare.push(before);
    }
}

/// For [`Canvas::through`]: the dots of `[x0, y0, x1, y1]`.
pub(in crate::pixel) fn inside([x0, y0, x1, y1]: [f64; 4]) -> impl Fn(&Canvas, usize) -> bool {
    move |c, k| {
        let (x, y) = ((k % c.w as usize) as f64, (k / c.w as usize) as f64);
        x >= x0 && x < x1 && y >= y0 && y < y1
    }
}

/// For [`Canvas::through`]: where the sky shows.
pub(in crate::pixel) fn on_sky(c: &Canvas, k: usize) -> bool {
    c.is(k, Mat::Sky)
}
