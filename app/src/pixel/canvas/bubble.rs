//! Speech bubbles: queued while a place draws, painted over everything afterwards.

use super::{Canvas, paint};
use crate::pixel::look::Mat;

const OWNER: u8 = 30;
const SIZE: f64 = 9.0;
// Right of the person in front, and inside the stage.
const LEFT: f64 = 88.0;
const RIGHT: f64 = 238.0;
const TOP: f64 = 2.0;
const BOTTOM: f64 = 98.0;

pub(super) struct Bubble {
    text: &'static str,
    x: f64,
    y: f64,
}

impl Canvas {
    /// Somebody at `(x, y)` says `text`; [`Canvas::bubbles`] shows it. The text needs
    /// glyphs at size 9.
    pub(in crate::pixel) fn say(&mut self, text: &'static str, x: f64, y: f64) {
        let (x, y) = self.view.point((x, y));
        self.said.push(Bubble { text, x, y });
    }

    /// Draws what has been said since the last call, each bubble kept on the stage.
    pub(in crate::pixel) fn bubbles(&mut self) {
        let mut said = std::mem::take(&mut self.said);
        for bubble in said.drain(..) {
            let width = SIZE * bubble.text.chars().count() as f64 + 6.0;
            let x = bubble.x.min(RIGHT - width).max(LEFT);
            self.bubble(bubble.text, x, bubble.y.clamp(TOP, BOTTOM));
        }
        self.said = said;
    }

    // White with a black outline and a tail.
    fn bubble(&mut self, text: &str, x: f64, y: f64) {
        let w = SIZE * text.chars().count() as f64 + 5.0;
        let ink = paint(Mat::Ink, 0.5).on(OWNER);
        self.rect([x + 1.0, y - 1.0, w - 2.0, SIZE + 8.0], ink);
        self.rect([x - 1.0, y + 1.0, w + 2.0, SIZE + 4.0], ink);
        self.rect([x, y, w, SIZE + 6.0], ink);

        let white = paint(Mat::White, 0.9).on(OWNER);
        self.rect([x + 1.0, y, w - 2.0, SIZE + 6.0], white);
        self.rect([x, y + 1.0, w, SIZE + 4.0], white);
        self.rect([x + 2.0, y + SIZE + 6.0, 3.0, 1.5], white);
        self.text(text, x + 3.0, y + 2.4, SIZE, paint(Mat::Ink, 0.5));
    }
}
