//! Words the dictionaries read in a rarer way than people say them (私 わたくし, 温める
//! ぬくめる), found by comparing every N5 to N3 word and the scenarios' own furigana.

/// What to put over a word instead of the dictionary's reading.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// The word as markup.
    As(String),
    /// Two everyday readings, told apart by the sentence only: none is better than a guess
    /// (owner, 9.11.2026).
    Unsure,
}

/// A whole word: 私 but not 私立.
const WHOLE: &[(&str, &str)] = &[
    ("私", "わたし"),
    ("箱", "はこ"),
    ("米", "こめ"),
    ("辺", "へん"),
    ("語", "ご"),
    ("種", "たね"),
    ("大勢", "おおぜい"),
    ("一昨年", "おととし"),
];

/// The kanji, its reading, and how the word goes on: every form of it begins like this.
const STEMS: &[(&str, &str, &str)] = &[
    ("温", "あたた", "め"),
    ("温", "ぬる", "い"),
    ("汚", "よご", "れ"),
    ("過", "す", "ぎ"),
    ("放", "はな", "す"),
    ("預", "あず", "け"),
    ("深", "ふか", "い"),
    ("深", "ふか", "く"),
    ("深", "ふか", "か"),
    ("込", "こ", "む"),
    ("割", "わ", "る"),
    ("就", "つ", "く"),
    ("被", "かぶ", "る"),
    ("解", "と", "け"),
    ("命", "めい", "じ"),
    ("応", "おう", "じ"),
    ("生", "しょう", "じ"),
    ("通", "つう", "じ"),
];

/// 窓が開く (あく) or 本を開く (ひらく); 雨が降り (ふり) or 駅で降り (おり).
const UNSURE: &[&str] = &["開か", "開き", "開い", "開く", "開こ", "降り"];

/// How the word `surface` is said; `None` when the dictionary's reading is right.
pub(crate) fn said(surface: &str) -> Option<Said> {
    if UNSURE.iter().any(|w| surface.starts_with(w)) {
        return Some(Said::Unsure);
    }
    if let Some((word, reading)) = WHOLE.iter().find(|(w, _)| *w == surface) {
        return Some(Said::As(format!("{{{word}|{reading}}}")));
    }

    STEMS.iter().find_map(|(kanji, reading, next)| {
        let rest = surface.strip_prefix(kanji)?;
        rest.starts_with(next)
            .then(|| Said::As(format!("{{{kanji}|{reading}}}{rest}")))
    })
}
