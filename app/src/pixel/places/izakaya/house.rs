//! What never moves: the walls, the open door, the menu on the wall.

use super::*;
use crate::pixel::space::{Room, Surface};

pub(super) fn still(c: &mut Canvas) -> Vec<Sheet> {
    let back = c.sheet([176, 88], back_wall);
    let left = c.sheet([140, 88], left_wall);
    let right = c.sheet([140, 88], bottle_wall);
    let room = Room {
        back: Some(Surface::Sheet(&back)),
        left: Some(Surface::Sheet(&left)),
        right: Some(Surface::Sheet(&right)),
        floor: Some(Surface::dots(|u, _, towards| {
            let (x, d) = (u * 176.0, towards * 170.0);
            let odd = ((x / 14.0).floor() + (d / 14.0).floor()) % 2.0;
            (Mat::Road, 0.44 + odd * 0.06)
        })),
        ceiling: Some(Surface::dots(|u, _, _| {
            let beam = if (u * 11.0) % 1.0 < 0.1 { 0.08 } else { 0.0 };
            (Mat::Wood, 0.28 + beam)
        })),
    };
    CAM.room(c, &room);
    doorway(c);
    menu(c);
    for [x, y, r] in [[118.0, 60.0, 46.0], [178.0, 60.0, 60.0]] {
        c.glow([x - r, 0.0, x + r, 120.0], |a, b| {
            (0.4 - hypot(a - x, b - y) / r * 0.4).clamp(0.0, 0.4)
        });
    }
    Vec::new()
}

fn back_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 176.0, 88.0], Mat::Wood, 0.46);
    for i in 0..20 {
        rect(c, [f64::from(i) * 9.0, 0.0, 0.7, 88.0], Mat::Wood, 0.34);
    }
    rect(c, [0.0, 0.0, 176.0, 5.0], Mat::Wood, 0.3);
    rect(c, [0.0, 60.0, 176.0, 28.0], Mat::Wood, 0.36);
    rect(c, [0.0, 59.0, 176.0, 1.6], Mat::Wood, 0.6);
}

fn left_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 140.0, 88.0], Mat::Cream, 0.5);
    rect(c, [0.0, 0.0, 140.0, 5.0], Mat::Wood, 0.3);
    rect(c, [0.0, 58.0, 140.0, 30.0], Mat::Wood, 0.4);
    rect(c, [0.0, 57.0, 140.0, 1.6], Mat::Wood, 0.6);
    for i in 0..24 {
        rect(c, [f64::from(i) * 6.0, 59.0, 0.7, 29.0], Mat::Wood, 0.3);
    }
    for i in 0..4 {
        rect(c, [f64::from(i) * 40.0, 0.0, 3.0, 88.0], Mat::Wood, 0.36);
    }
}

// The wall behind the cook: bottles on two boards, cups on the third.
fn bottle_wall(c: &mut Canvas) {
    rect(c, [0.0, 0.0, 140.0, 88.0], Mat::Wood, 0.34);
    for r in 0..3 {
        let board = 27.0 + f64::from(r) * 17.0;
        rect(c, [0.0, board, 140.0, 1.6], Mat::Wood, 0.68);
    }
    for r in 0..2 {
        for i in 0..17 {
            bottle(c, r, i);
        }
    }
    for i in 0..17 {
        let mat = if i % 4 != 0 { Mat::Cream } else { Mat::Blue };
        let cup = [2.0 + f64::from(i) * 8.0, 57.0, 5.6, 4.0];
        rect(c, cup, mat, 0.72);
    }
}

// The `i`-th bottle on board `r`, three of a kind side by side.
fn bottle(c: &mut Canvas, r: u32, i: u32) {
    const KINDS: [Mat; 3] = [Mat::Leaf, Mat::Wood, Mat::Teal];
    let mat = KINDS[(i as usize / 3) % 3];
    let x = 2.0 + f64::from(i) * 8.0;
    let h = 9.0 + hash(f64::from(i + r * 9)) * 3.0;
    let row = f64::from(r) * 17.0;
    rect(c, [x, 27.0 + row - h, 5.4, h], mat, 0.46);
    rect(c, [x + 1.7, 24.0 + row - h, 2.0, 3.4], mat, 0.5);
    let label = [x, 27.0 + row - h * 0.7, 5.4, h * 0.44];
    rect(c, label, Mat::White, 0.86);
    let ink = if i % 3 != 0 { Mat::Red } else { Mat::Navy };
    let mark = [x + 1.7, 27.0 + row - h * 0.62, 2.0, h * 0.26];
    rect(c, mark, ink, 0.5);
}

// The open door: rain in the lane, the lit bar across.
fn doorway(c: &mut Canvas) {
    rect(c, [88.0, 14.0, 46.0, 70.0], Mat::Wood, 0.3);
    for cell in c.cells(DOOR) {
        c.recast(cell.k, Mat::Sky, ((cell.y - 10.0) / 60.0).clamp(0.0, 0.6));
    }
    for house in [
        [91.0, 13.0, 58.0, 0.3],
        [104.0, 9.0, 40.0, 0.24],
        [113.0, 18.0, 62.0, 0.34],
    ] {
        across_the_lane(c, house);
    }
    #[rustfmt::skip]
    let road = [91.0, 74.0, 131.0, 74.0, 131.0, 84.0, 91.0, 84.0];
    area(c, &road, Mat::Road, 0.34);
    for i in 0..16 {
        let mat = if i % 3 != 0 { Mat::Win } else { Mat::Red };
        let i = f64::from(i);
        let x = 92.0 + hash(i) * 34.0;
        let y = 75.0 + hash(i + 8.0) * 8.0;
        rect(c, [x, y, 3.0 + hash(i + 3.0) * 4.0, 0.8], mat, 0.5);
    }
    rect(c, [117.0, 52.0, 9.0, 22.0], Mat::Win, 0.7);
    rect(c, [121.0, 52.0, 0.8, 22.0], Mat::Wood, 0.4);
}

// A house of the lane as `[x, width, height, light]`.
fn across_the_lane(c: &mut Canvas, [x, w, h, light]: [f64; 4]) {
    rect(c, [x, 76.0 - h, w, h], Mat::House, light);
    for i in 0..4 {
        let i = f64::from(i);
        if h > 14.0 + i * 12.0 {
            let window = [x + 2.4, 80.0 - h + i * 12.0, (w - 5.0).min(6.0), 5.0];
            rect(c, window, Mat::Win, 0.5 + hash(i + x) * 0.3);
        }
    }
}

// The dishes on strips of paper, written top down.
fn menu(c: &mut Canvas) {
    let beside_door: [&[&str]; 3] = [
        &["や", "き", "と", "り"],
        &["え", "だ", "ま", "め"],
        &["さ", "し", "み"],
    ];
    for (i, dish) in beside_door.into_iter().enumerate() {
        strip(c, [46.0 + i as f64 * 14.0, 14.0], dish);
    }
    let by_the_cook: [&[&str]; 2] = [&["お", "で", "ん"], &["か", "ら", "あ", "げ"]];
    for (i, dish) in by_the_cook.into_iter().enumerate() {
        strip(c, [157.0 + i as f64 * 14.0, 12.0], dish);
    }
}

fn strip(c: &mut Canvas, [x, y]: [f64; 2], letters: &[&str]) {
    rect(c, [x, y, 11.0, 40.0], Mat::White, 0.9);
    rect(c, [x, y, 11.0, 1.6], Mat::Red, 0.5);
    for (q, letter) in letters.iter().enumerate() {
        let top = y + 2.0 + q as f64 * 9.0;
        c.text(letter, x + 1.0, top, 9.0, paint(Mat::Ink, 0.5));
    }
}
