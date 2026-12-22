//! Clothes and accessories as shapes in head space.

use super::cast::{Extra, HairStyle, Person, Wear};
use super::look::Mat;
use super::math::*;

/// One piece: an outline to fill, or a line of some width.
pub(super) struct Piece {
    /// How far in front of the head's middle it sits.
    pub(super) depth: f64,
    pub(super) path: String,
    pub(super) mat: Mat,
    pub(super) line: Option<f64>,
}

#[derive(Default)]
struct Pieces(Vec<Piece>);

impl Pieces {
    fn push(&mut self, depth: f64, path: impl Into<String>, mat: Mat, line: Option<f64>) {
        self.0.push(Piece {
            depth,
            path: path.into(),
            mat,
            line,
        });
    }

    fn area(&mut self, depth: f64, path: impl Into<String>, mat: Mat) {
        self.push(depth, path, mat, None);
    }

    // An ellipse of 16 corners, as the reference cuts them.
    fn oval(&mut self, depth: f64, [x, y, rx, ry]: [f64; 4], mat: Mat) {
        const CORNERS: u32 = 16;
        let path: String = (0..CORNERS)
            .map(|i| {
                let a = f64::from(i) / f64::from(CORNERS) * std::f64::consts::TAU;
                let command = if i == 0 { 'M' } else { 'L' };
                format!("{command}{},{}", x + a.cos() * rx, y + a.sin() * ry)
            })
            .collect();
        self.area(depth, path, mat);
    }
}

fn own(hex: Hex) -> Mat {
    Mat::Own(hex)
}

/// What somebody wears, in drawing order. Depth plays no part for clothes.
pub(super) fn clothes(p: &Person) -> Vec<Piece> {
    let mut o = Pieces::default();
    match p.wear {
        Wear::Round => o.area(
            0.0,
            "M-36,140Q0,176 36,140L46,154Q0,204 -46,154Z",
            own(p.trim),
        ),
        Wear::Hood => hood(&mut o, p),
        Wear::Tie | Wear::Shirt | Wear::Bow => collar(&mut o, p),
        Wear::Polo => o.area(
            0.0,
            "M-40,138L0,176L40,138L52,156L6,196L0,184L-6,196L-52,156Z",
            own(mix(p.shirt, F0, 0.5)),
        ),
        Wear::Coat => coat(&mut o, p),
        Wear::Kimono => kimono(&mut o, p),
        Wear::Apron => apron(&mut o, p),
        Wear::Scarf => {
            let accent = own(p.accent);
            o.area(0.0, "M-34,136Q0,166 34,136L40,150Q0,186 -40,150Z", accent);
            o.area(0.0, "M0,164L-20,204L-4,196L2,212L18,190Z", accent);
        }
    }
    o.0
}

fn hood(o: &mut Pieces, p: &Person) {
    o.area(
        0.0,
        "M-58,152C-58,118 -34,112 -26,124Q0,170 26,124C34,112 58,118 58,152Q0,214 -58,152Z",
        own(mix(p.shirt, VOID, 0.28)),
    );
    o.push(
        0.0,
        "M-13,186L-15,220M13,186L15,220",
        own(p.trim),
        Some(5.0),
    );
}

// Shirt collar, with tie or bow tie.
fn collar(o: &mut Pieces, p: &Person) {
    if p.wear != Wear::Shirt {
        o.area(0.0, "M-34,142L0,232L34,142Z", own(F0));
    }
    let collar = if p.wear == Wear::Shirt { p.trim } else { F1 };
    o.area(
        0.0,
        "M-36,136L-4,170L-22,196L-54,152ZM36,136L4,170L22,196L54,152Z",
        own(collar),
    );
    if p.wear == Wear::Tie {
        o.area(
            0.0,
            "M-9,168L9,168L6,182L13,232L-13,232L-6,182Z",
            own(p.accent),
        );
    }
    if p.wear == Wear::Bow {
        o.area(
            0.0,
            "M0,176L-22,164L-22,190ZM0,176L22,164L22,190Z",
            own(p.accent),
        );
    }
}

fn coat(o: &mut Pieces, p: &Person) {
    let under = if p.has(Extra::RedGlasses) { CYAN_N } else { F1 };
    o.area(0.0, "M-30,142L0,226L30,142Z", own(under));
    let other = if p.shirt == F0 { B2 } else { F0 };
    o.area(
        0.0,
        "M-36,136L-8,206L-30,232L-66,158ZM36,136L8,206L30,232L66,158Z",
        own(mix(p.shirt, other, 0.2)),
    );
}

fn kimono(o: &mut Pieces, p: &Person) {
    o.area(
        0.0,
        "M-46,132L8,212L16,194L-32,122ZM46,132L-10,218L-18,200L32,122Z",
        own(p.trim),
    );
    o.area(
        0.0,
        "M-60,146L4,232L10,214L-46,132ZM60,146L-6,236L-12,218L46,132Z",
        own(p.accent),
    );
}

fn apron(o: &mut Pieces, p: &Person) {
    o.area(
        0.0,
        "M-34,138Q0,168 34,138L42,150Q0,186 -42,150Z",
        own(p.trim),
    );
    o.area(
        0.0,
        "M-52,150L-30,232L30,232L52,150L40,146L26,196L-26,196L-40,146Z",
        own(mix(p.accent, VOID, 0.15)),
    );
}

/// What somebody has on the head and face.
pub(super) fn accessories(p: &Person) -> Vec<Piece> {
    let mut o = Pieces::default();
    let w = p.face.w;
    if p.has(Extra::Earrings) {
        for s in [-1.0, 1.0] {
            o.oval(4.0, [s * (w + 1.0), 40.0, 5.0, 6.0], own(YELLOW));
        }
    }
    if p.has(Extra::Flower) {
        flower(&mut o, p);
    }
    if p.has(Extra::Pin) {
        o.push(26.0, "M34,-112L74,-84", own(YELLOW), Some(5.0));
        o.oval(27.0, [76.0, -82.0, 7.0, 7.0], own(RED));
    }
    if p.has(Extra::Band) {
        let path = format!(
            "M{},-46Q0,-116 {},-46L{},-60Q0,-130 {},-60Z",
            -w - 4.0,
            w + 4.0,
            w + 2.0,
            -w - 2.0
        );
        o.area(26.0, path, own(ORANGE));
    }
    if p.has(Extra::Headband) {
        let path = format!(
            "M{},-36Q0,-66 {},-36L{},-56Q0,-86 {},-56Z",
            -w - 3.0,
            w + 3.0,
            w + 3.0,
            -w - 3.0
        );
        o.area(26.0, path, own(F0));
    }
    if p.has(Extra::Cap) {
        cap(&mut o, p);
    }
    if p.has(Extra::Headset) {
        headset(&mut o, w);
    }
    facial_hair(&mut o, p);
    o.0
}

fn flower(o: &mut Pieces, p: &Person) {
    let s = if p.flip { 1.0 } else { -1.0 };
    for i in 0..5 {
        let a = f64::from(i) * std::f64::consts::TAU / 5.0;
        let at = [s * 56.0 + a.cos() * 10.0, -66.0 + a.sin() * 10.0, 8.0, 8.0];
        o.oval(30.0, at, own(RED));
    }
    o.oval(31.0, [s * 56.0, -66.0, 5.0, 5.0], own(YELLOW));
}

fn cap(o: &mut Pieces, p: &Person) {
    let w = p.face.w;
    let crown = format!(
        "M{},-56C{},-126 {},-126 {},-56Q0,-80 {},-56Z",
        -w - 8.0,
        -w - 14.0,
        w + 14.0,
        w + 8.0,
        -w - 8.0
    );
    o.area(28.0, crown, own(p.shirt));
    let rim = format!(
        "M{},-60Q0,-86 {},-60L{},-48Q0,-74 {},-48Z",
        -w - 8.0,
        w + 8.0,
        w + 8.0,
        -w - 8.0
    );
    o.area(29.0, rim, own(VOID));
    let peak = format!(
        "M{},-56Q0,-78 {},-56Q0,-34 {},-56Z",
        -w + 6.0,
        w - 6.0,
        -w + 6.0
    );
    o.area(30.0, peak, own(mix(p.shirt, VOID, 0.45)));
    o.oval(31.0, [0.0, -92.0, 8.0, 8.0], own(YELLOW));
}

fn headset(o: &mut Pieces, w: f64) {
    let bow = format!(
        "M{},4C{},-130 {},-130 {},4",
        -w - 6.0,
        -w - 14.0,
        w + 14.0,
        w + 6.0
    );
    o.push(28.0, bow, own(F3), Some(6.0));
    o.oval(28.0, [-w - 5.0, 12.0, 10.0, 16.0], own(B2));
    let arm = format!("M{},26Q-60,70 -26,68", -w - 2.0);
    o.push(34.0, arm, own(F3), Some(4.0));
    o.oval(35.0, [-24.0, 68.0, 5.0, 5.0], own(ORANGE));
}

fn facial_hair(o: &mut Pieces, p: &Person) {
    if p.has(Extra::Moustache) {
        let hex = if p.style == HairStyle::Bald {
            p.hair
        } else {
            mix(p.hair, VOID, 0.2)
        };
        o.area(
            33.0,
            "M0,45C-10,40 -24,44 -29,53C-18,53 -8,52 0,49C8,52 18,53 29,53C24,44 10,40 0,45Z",
            own(hex),
        );
    }
    if p.has(Extra::Beard) {
        let chin = p.face.chin + 9.0;
        let path = format!(
            "M-34,70C-32,96 -18,{chin} 0,{chin}C18,{chin} 32,96 34,70C22,80 14,82 0,82\
             C-14,82 -22,80 -34,70Z"
        );
        o.area(20.0, path, own(p.hair));
    }
}
