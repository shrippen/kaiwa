//! The hair styles, as outlines in head units. `l` is how far the hair lags behind.

use super::cast::HairStyle;

/// What a style is made of, drawn from back to front.
#[derive(Default)]
pub(super) struct Hair {
    pub(super) back: String,
    pub(super) front: String,
    pub(super) side: Option<String>,
    pub(super) temple: Option<String>,
    pub(super) strands: Vec<String>,
    /// A round knot: x, y, radius.
    pub(super) knot: Option<[f64; 3]>,
    /// Curls as circles (x, y, radius); such hair is nothing else.
    pub(super) curls: Vec<[f64; 3]>,
    /// No hair over the forehead.
    pub(super) bald: bool,
}

// The three first styles keep their own head widths.
const BUN_W: f64 = 73.0;
const SHORT_W: f64 = 74.0;
const BOB_W: f64 = 74.0;

pub(super) fn hair(style: HairStyle, w: f64, l: f64) -> Hair {
    match style {
        HairStyle::Bun => bun(l),
        HairStyle::Short => short(),
        HairStyle::Bob => bob(l),
        HairStyle::Fringe => fringe(w, l),
        HairStyle::Long => long(w, l),
        HairStyle::Hime => hime(w, l),
        HairStyle::Part => part(w, l),
        HairStyle::Pony => pony(l),
        HairStyle::Low => low(w),
        HairStyle::Pixie => pixie(w),
        HairStyle::Messy => messy(w, l),
        HairStyle::Crop => crop(w),
        HairStyle::Swept => swept(w),
        HairStyle::Bald => bald(w),
        HairStyle::Curly => curly(l),
    }
}

fn strings<const N: usize>(lines: [String; N]) -> Vec<String> {
    lines.to_vec()
}

fn bun(l: f64) -> Hair {
    let w = BUN_W;
    Hair {
        knot: Some([10.0 + l * 0.6, -122.0, 31.0]),
        back: format!(
            "M{},-4C{},-88 -52,-112 2,-111C58,-112 {},-86 {},-2C{},26 {},44 {},50L{},50C{},42 \
             {},24 {},-4Z",
            -w - 5.0,
            -w - 16.0,
            w + 16.0,
            w + 5.0,
            w + 6.0,
            w - 2.0,
            w - 8.0,
            -w + 8.0,
            -w + 2.0,
            -w - 6.0,
            -w - 5.0
        ),
        front: format!(
            "M{},20C{},-72 -58,-113 2,-112C64,-113 {},-72 {},18C{},6 {},-14 {},-28C38,-42 \
             6,-54 -22,-82C-28,-58 -44,-38 {},-24C{},-12 {},4 {},20Z",
            -w - 4.0,
            -w - 17.0,
            w + 17.0,
            w + 4.0,
            w - 1.0 + l * 0.4,
            w - 6.0,
            w - 14.0,
            -w + 13.0,
            -w + 5.0,
            -w + 1.0,
            -w - 4.0
        ),
        side: Some(format!(
            "M{},-22C{},10 {},36 {},66C{},50 {},4 {},-24ZM{},-22C{},10 {},36 {},66C{},50 {},4 \
             {},-24Z",
            -w + 4.0,
            -w - 5.0,
            -w - 3.0 + l,
            -w + 5.0 + l * 1.6,
            -w - 12.0 + l * 1.3,
            -w - 15.0,
            -w - 6.0,
            w - 4.0,
            w + 5.0,
            w + 3.0 + l,
            w - 5.0 + l * 1.6,
            w + 12.0 + l * 1.3,
            w + 15.0,
            w + 6.0
        )),
        strands: strings([
            format!("M-22,-84C-30,-60 -46,-42 {},-28", -w + 12.0),
            format!("M-20,-86C10,-60 42,-48 {},-32", w - 12.0),
            format!("M-14,-94C16,-74 48,-64 {},-34", w - 2.0),
            format!("M-26,-95C-42,-74 -56,-58 {},-34", -w + 2.0),
            format!("M2,-103C34,-94 60,-76 {},-34", w + 5.0),
            format!("M-30,-101C-52,-88 -66,-66 {},-30", -w - 5.0),
        ]),
        ..Hair::default()
    }
}

fn short() -> Hair {
    let w = SHORT_W;
    Hair {
        back: format!(
            "M{},8C{},-80 -56,-116 6,-116C64,-116 {},-78 {},8Z",
            -w - 4.0,
            -w - 14.0,
            w + 14.0,
            w + 4.0
        ),
        front: format!(
            "M{},12C{},-44 {},-86 -38,-107C-10,-124 44,-122 62,-98C{},-82 {},-34 {},12L{},6C{},\
             -18 {},-38 {},-50C36,-50 -10,-52 -36,-74C-42,-60 {},-46 {},-28C{},-16 {},-6 {},6Z",
            -w - 3.0,
            -w - 13.0,
            -w - 6.0,
            w + 12.0,
            w + 10.0,
            w + 3.0,
            w - 5.0,
            w - 5.0,
            w - 10.0,
            w - 18.0,
            -w + 14.0,
            -w + 9.0,
            -w + 6.0,
            -w + 5.0,
            -w + 5.0
        ),
        strands: strings([
            format!("M-36,-76C-8,-58 32,-56 {},-54", w - 18.0),
            format!("M-34,-86C-4,-70 34,-68 {},-58", w - 10.0),
            format!("M-30,-96C2,-84 40,-82 {},-62", w - 4.0),
            format!("M-38,-78C-46,-62 -58,-50 {},-32", -w + 8.0),
            format!("M-20,-106C12,-100 46,-94 {},-62", w + 1.0),
        ]),
        temple: Some(format!(
            "M{},12C{},-8 {},-24 {},-38L{},-28L{},6ZM{},12C{},-8 {},-24 {},-38L{},-34L{},6Z",
            -w - 3.0,
            -w - 6.0,
            -w - 5.0,
            -w - 2.0,
            -w + 9.0,
            -w + 5.0,
            w + 3.0,
            w + 6.0,
            w + 5.0,
            w + 2.0,
            w - 10.0,
            w - 5.0
        )),
        ..Hair::default()
    }
}

fn bob_back(l: f64) -> String {
    let w = BOB_W;
    format!(
        "M{},66C{},0 {},-104 2,-109C{},-104 {},0 {},66C{},82 {},78 {},64L{},64C{},78 {},82 {},66Z",
        -w - 12.0 + l * 0.3,
        -w - 30.0,
        -w - 14.0,
        w + 18.0,
        w + 30.0,
        w + 12.0 + l * 0.3,
        w + 2.0,
        w - 16.0,
        w - 22.0,
        -w + 22.0,
        -w + 16.0,
        -w - 2.0,
        -w - 12.0
    )
}

fn bob(l: f64) -> Hair {
    let w = BOB_W;
    Hair {
        back: bob_back(l),
        front: format!(
            "M{},44C{},-22 {},-106 0,-110C{},-108 {},-22 {},44C{},22 {},-6 {},-26C36,-34 26,-52 \
             24,-66C6,-42 -34,-32 {},-24C{},-4 {},22 {},44Z",
            -w - 7.0 + l * 0.4,
            -w - 22.0,
            -w - 6.0,
            w + 8.0,
            w + 22.0,
            w + 7.0 + l * 0.4,
            w - 2.0,
            w - 4.0,
            w - 12.0,
            -w + 12.0,
            -w + 4.0,
            -w + 2.0,
            -w - 7.0
        ),
        strands: strings([
            format!("M24,-68C4,-46 -34,-37 {},-30", -w + 10.0),
            format!("M22,-80C-6,-56 -42,-50 {},-32", -w + 2.0),
            format!("M28,-68C32,-52 46,-38 {},-32", w - 10.0),
            format!("M30,-84C44,-62 60,-52 {},-26", w - 1.0),
            format!("M12,-98C-24,-84 -54,-66 {},-26", -w - 4.0),
            format!("M34,-98C58,-82 72,-54 {},-12", w + 5.0),
        ]),
        ..Hair::default()
    }
}

fn fringe(w: f64, l: f64) -> Hair {
    Hair {
        back: bob_back(l),
        front: format!(
            "M{},48C{},-24 {},-109 0,-111C{},-109 {},-24 {},48C{},24 {},0 {},-22C40,-15 -40,-15 \
             {},-22C{},0 {},24 {},48Z",
            -w - 7.0 + l * 0.4,
            -w - 21.0,
            -w - 6.0,
            w + 6.0,
            w + 21.0,
            w + 7.0 + l * 0.4,
            w - 1.0,
            w - 5.0,
            w - 7.0,
            -w + 7.0,
            -w + 5.0,
            -w + 1.0,
            -w - 7.0
        ),
        strands: strings([
            "M-4,-88L-8,-22".into(),
            "M-26,-84L-36,-22".into(),
            "M20,-86L24,-22".into(),
            "M44,-74L50,-24".into(),
            format!("M-52,-70L{},-26", -w + 10.0),
        ]),
        ..Hair::default()
    }
}

fn long_back(w: f64, l: f64) -> String {
    format!(
        "M{},142C{},60 {},-100 2,-111C{},-100 {},60 {},142C{},150 {},146 {},138L{},138C{},146 \
         {},150 {},142Z",
        -w - 14.0 + l,
        -w - 24.0,
        -w - 22.0,
        w + 22.0,
        w + 24.0,
        w + 14.0 + l,
        w - 4.0,
        w - 22.0,
        w - 28.0,
        -w + 28.0,
        -w + 22.0,
        -w + 4.0,
        -w - 14.0 + l
    )
}

fn long(w: f64, l: f64) -> Hair {
    let top = bun(l);
    Hair {
        back: long_back(w, l),
        front: top.front,
        strands: top.strands,
        ..Hair::default()
    }
}

fn hime(w: f64, l: f64) -> Hair {
    Hair {
        back: long_back(w, l),
        ..fringe(w, l)
    }
}

fn part(w: f64, l: f64) -> Hair {
    Hair {
        back: long_back(w, l),
        front: format!(
            "M{},70C{},-20 {},-108 0,-110C{},-108 {},-20 {},70C{},30 {},0 {},-30C40,-52 14,-66 \
             0,-88C-14,-66 -40,-52 {},-30C{},0 {},30 {},70Z",
            -w - 6.0 + l * 0.4,
            -w - 22.0,
            -w - 8.0,
            w + 8.0,
            w + 22.0,
            w + 6.0 + l * 0.4,
            w - 2.0,
            w - 2.0,
            w - 14.0,
            -w + 14.0,
            -w + 2.0,
            -w + 2.0,
            -w - 6.0 + l * 0.4
        ),
        strands: strings([
            format!("M0,-90C-20,-66 -46,-50 {},-26", -w + 6.0),
            format!("M0,-90C20,-66 46,-50 {},-26", w - 6.0),
            format!("M-6,-100C-36,-80 -60,-60 {},-14", -w - 3.0),
            format!("M6,-100C36,-80 60,-60 {},-14", w + 3.0),
        ]),
        ..Hair::default()
    }
}

/// The back of a ponytail's head; its tail is a chain of its own.
pub(super) fn tied_back(l: f64) -> String {
    bun(l).back
}

fn pony(l: f64) -> Hair {
    let top = bun(l);
    Hair {
        front: top.front,
        strands: top.strands,
        ..Hair::default()
    }
}

fn low(w: f64) -> Hair {
    Hair {
        knot: Some([w - 2.0, 58.0, 22.0]),
        back: format!(
            "M{},20C{},-86 -52,-111 2,-110C58,-111 {},-86 {},24L{},52L{},44Z",
            -w - 4.0,
            -w - 16.0,
            w + 16.0,
            w + 6.0,
            w - 4.0,
            -w + 8.0
        ),
        front: format!(
            "M{},26C{},-70 -58,-112 0,-111C60,-112 {},-70 {},30C{},8 {},-16 {},-36C36,-56 -8,-66 \
             -28,-84C-34,-62 -50,-44 {},-28C{},-8 {},8 {},26Z",
            -w - 4.0,
            -w - 17.0,
            w + 17.0,
            w + 5.0,
            w - 2.0,
            w - 6.0,
            w - 18.0,
            -w + 12.0,
            -w + 5.0,
            -w + 2.0,
            -w - 4.0
        ),
        strands: strings([
            format!("M-26,-86C10,-68 44,-54 {},-26", w - 8.0),
            format!("M-24,-95C16,-80 54,-62 {},-14", w + 1.0),
            format!("M-30,-86C-42,-62 -58,-46 {},-20", -w + 2.0),
        ]),
        ..Hair::default()
    }
}

fn pixie(w: f64) -> Hair {
    Hair {
        back: format!(
            "M{},26C{},-80 -56,-117 4,-116C62,-117 {},-80 {},26Z",
            -w - 6.0,
            -w - 18.0,
            w + 18.0,
            w + 6.0
        ),
        front: format!(
            "M{},30C{},-50 {},-100 -20,-114C24,-122 {},-104 {},-52C{},-20 {},14 {},30L{},4L{},\
             -20C40,-26 14,-40 2,-58C-4,-36 -30,-20 {},-12L{},-30L{},4Z",
            -w - 5.0,
            -w - 19.0,
            -w - 4.0,
            w + 2.0,
            w + 9.0,
            w + 13.0,
            w + 8.0,
            w + 2.0,
            w - 8.0,
            w - 10.0,
            -w + 14.0,
            -w + 12.0,
            -w + 5.0
        ),
        strands: strings([
            format!("M0,-62C-8,-44 -32,-28 {},-22", -w + 14.0),
            format!("M4,-76C20,-52 44,-38 {},-28", w - 4.0),
            format!("M-6,-88C-22,-62 -44,-48 {},-36", -w + 4.0),
            format!("M16,-100C44,-84 62,-66 {},-36", w + 3.0),
        ]),
        ..Hair::default()
    }
}

fn messy(w: f64, l: f64) -> Hair {
    Hair {
        back: format!(
            "M{},14C{},-80 -56,-120 6,-119C64,-119 {},-78 {},14Z",
            -w - 6.0,
            -w - 16.0,
            w + 16.0,
            w + 6.0
        ),
        front: format!(
            "M{},16L{},-20L{},-26L{},-62L-60,-78L{},-112L-32,-104L{},-132L10,-111L{},-128\
             L48,-102L{},-104L70,-76L{},-58L{},-26L{},-16L{},16L{},-8L{},-34L46,-22L32,-46\
             L14,-22L-4,-50L-22,-24L-36,-46L{},-20L{},0Z",
            -w - 4.0,
            -w - 16.0,
            -w - 6.0,
            -w - 18.0,
            -62.0 + l,
            -14.0 + l,
            40.0 + l,
            76.0 + l,
            w + 17.0,
            w + 7.0,
            w + 15.0,
            w + 4.0,
            w - 5.0,
            w - 14.0,
            -w + 16.0,
            -w + 5.0
        ),
        strands: strings([
            "M6,-100L-2,-56".into(),
            "M-28,-94L-36,-52".into(),
            "M34,-96L34,-52".into(),
            format!("M56,-84L{},-40", w - 14.0),
        ]),
        ..Hair::default()
    }
}

fn crop(w: f64) -> Hair {
    Hair {
        back: format!(
            "M{},6C{},-80 -52,-110 0,-110C52,-110 {},-80 {},6Z",
            -w - 2.0,
            -w - 9.0,
            w + 9.0,
            w + 2.0
        ),
        front: format!(
            "M{},8C{},-68 -52,-110 0,-110C52,-110 {},-68 {},8L{},2C{},-24 {},-40 {},-54C40,-66 \
             -40,-66 {},-54C{},-40 {},-24 {},2Z",
            -w - 2.0,
            -w - 9.0,
            w + 9.0,
            w + 2.0,
            w - 4.0,
            w - 4.0,
            w - 8.0,
            w - 14.0,
            -w + 14.0,
            -w + 8.0,
            -w + 4.0,
            -w + 4.0
        ),
        strands: strings([
            "M-30,-90L-32,-70".into(),
            "M0,-94L0,-72".into(),
            "M30,-90L32,-70".into(),
        ]),
        ..Hair::default()
    }
}

fn swept(w: f64) -> Hair {
    Hair {
        back: format!(
            "M{},8C{},-82 -54,-118 2,-118C58,-118 {},-82 {},8Z",
            -w - 3.0,
            -w - 12.0,
            w + 12.0,
            w + 3.0
        ),
        front: format!(
            "M{},12C{},-60 -56,-120 4,-120C60,-120 {},-60 {},12L{},4C{},-24 {},-52 40,-68\
             C24,-76 10,-72 0,-62C-10,-72 -24,-76 -40,-68C{},-52 {},-24 {},4Z",
            -w - 3.0,
            -w - 13.0,
            w + 13.0,
            w + 3.0,
            w - 5.0,
            w - 4.0,
            w - 12.0,
            -w + 12.0,
            -w + 4.0,
            -w + 5.0
        ),
        strands: strings([
            "M0,-64C-4,-84 -10,-100 -18,-114".into(),
            "M22,-72C20,-90 16,-102 10,-116".into(),
            "M-24,-72C-32,-88 -40,-98 -48,-104".into(),
            "M42,-66C46,-84 44,-96 38,-108".into(),
        ]),
        ..Hair::default()
    }
}

fn bald(w: f64) -> Hair {
    Hair {
        bald: true,
        back: format!(
            "M{},22C{},-10 {},-40 {},-52L{},-52C{},-40 {},-10 {},22Z",
            -w - 5.0,
            -w - 12.0,
            -w - 8.0,
            -w + 6.0,
            w - 6.0,
            w + 8.0,
            w + 12.0,
            w + 5.0
        ),
        front: format!(
            "M{},22C{},-12 {},-46 {},-62C{},-40 {},-12 {},14ZM{},22C{},-12 {},-46 {},-62C{},-40 \
             {},-12 {},14Z",
            -w - 5.0,
            -w - 14.0,
            -w - 9.0,
            -w + 9.0,
            -w + 3.0,
            -w + 6.0,
            -w + 5.0,
            w + 5.0,
            w + 14.0,
            w + 9.0,
            w - 9.0,
            w - 3.0,
            w - 6.0,
            w - 5.0
        ),
        ..Hair::default()
    }
}

fn curly(l: f64) -> Hair {
    #[rustfmt::skip]
    const CURLS: [[f64; 2]; 17] = [
        [-70.0, -30.0], [-76.0, -4.0], [-64.0, -60.0], [-46.0, -86.0], [-20.0, -102.0],
        [8.0, -106.0], [36.0, -98.0], [58.0, -78.0], [70.0, -52.0], [78.0, -22.0],
        [76.0, 4.0], [-34.0, -62.0], [-8.0, -72.0], [18.0, -72.0], [42.0, -58.0],
        [-54.0, -40.0], [58.0, -34.0],
    ];
    let radius = |i: usize| (19 + i * 5 % 6) as f64;
    Hair {
        curls: CURLS
            .iter()
            .enumerate()
            .map(|(i, &[x, y])| [x + l * 0.4, y, radius(i)])
            .collect(),
        ..Hair::default()
    }
}
