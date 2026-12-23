//! Words the dictionaries read in a rarer way than people say them (私 わたくし, 温める
//! ぬくめる), found by comparing every N5 to N3 word and the scenarios' own furigana.

/// What to put over a word instead of the dictionary's reading.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// The word as markup.
    As(String),
    /// Two everyday readings the dictionary cannot tell apart: none is better than a guess
    /// (owner, 9.11.2026).
    Unsure,
}

/// Who read the word: each has its own blind spots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reader {
    Ipadic,
    Unidic,
}

/// Where an entry holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Anywhere,
    /// At the start of a phrase or after one of [`LOOSE`]. As the second part of a compound it is
    /// voiced or read in the Chinese way (弁当箱, くすり箱: ばこ), and the dictionary knows.
    Alone,
}

/// A whole word: 私 but not 私立.
const WHOLE: &[(&str, &str, Place)] = &[
    ("私", "わたし", Place::Anywhere),
    ("大勢", "おおぜい", Place::Anywhere),
    ("箱", "はこ", Place::Alone),
    ("米", "こめ", Place::Alone),
    ("辺", "へん", Place::Alone),
    ("語", "ご", Place::Alone),
];

/// The kanji, its reading, and the kana one of which follows it.
const STEMS: &[(&str, &str, &str, Place)] = &[
    ("温", "あたた", "め", Place::Anywhere),
    ("温", "ぬる", "いく", Place::Anywhere),
    ("汚", "よご", "れ", Place::Anywhere),
    ("過", "す", "ぎ", Place::Anywhere),
    ("放", "はな", "さしすせそ", Place::Anywhere),
    ("預", "あず", "け", Place::Anywhere),
    ("込", "こ", "む", Place::Anywhere),
    ("割", "わ", "る", Place::Anywhere),
    ("就", "つ", "く", Place::Anywhere),
    ("深", "ふか", "いくか", Place::Alone),
    ("命", "めい", "じ", Place::Anywhere),
    ("応", "おう", "じ", Place::Anywhere),
    ("生", "しょう", "じ", Place::Anywhere),
    ("通", "つう", "じ", Place::Anywhere),
];

/// The last kana before a word on its own: a particle, or the end of an adjective or a verb
/// (大きい箱, きれいな箱, 買った箱).
const LOOSE: &str = "のをがはにともでいなるた";

/// How the word at `at` in `text`, `surface`, is said; `None` when the reading of `reader`
/// stands.
pub(crate) fn said(text: &str, at: usize, surface: &str, reader: Reader) -> Option<Said> {
    if unsure(&text[at..], surface, reader) {
        return Some(Said::Unsure);
    }

    let before = text[..at].chars().next_back();
    let alone = before.is_none_or(|c| !c.is_alphanumeric() || LOOSE.contains(c));
    let holds = |p: Place| p == Place::Anywhere || alone;
    if let Some((word, reading, _)) = WHOLE.iter().find(|(w, _, p)| *w == surface && holds(*p)) {
        return Some(Said::As(format!("{{{word}|{reading}}}")));
    }

    STEMS.iter().find_map(|(kanji, reading, next, place)| {
        let rest = surface.strip_prefix(kanji)?;
        // Another kanji in the word (過ぎ去る) has a reading only the dictionary gives; じゃ
        // is another word (生じゃがいも).
        let fits = rest.starts_with(|c| next.contains(c))
            && !rest.contains(crate::is_kanji)
            && !text[at + kanji.len()..].starts_with("じゃ");
        (fits && holds(*place)).then(|| Said::As(format!("{{{kanji}|{reading}}}{rest}")))
    })
}

/// Both readings are usual and `reader` takes one for all. `text` starts with the word.
fn unsure(text: &str, surface: &str, reader: Reader) -> bool {
    // この種 (しゅ), 花の種 (たね).
    if surface == "種" {
        return true;
    }
    // 窓が開く (あく), 本を開く (ひらく); but 開かれる is ひらかれる only.
    if begins(text, "開", "かきいくこ") {
        return !text.starts_with("開かれ");
    }
    // 帽子を被る (かぶる), 影響を被る (こうむる); 氷が解ける (とける), 紐が解ける (ほどける).
    if begins(text, "被", "らりるれろっ") || begins(text, "解", "け") {
        return true;
    }

    // 雨が降ります (ふり), 駅で降ります (おり): UniDic mostly tells them apart. 降りる, 降りて,
    // 降りない are おり only.
    let Some(rest) = text.strip_prefix("降り") else {
        return false;
    };
    let one_reading = [
        "る", "て", "た", "ない", "なか", "なけ", "ら", "れ", "ろ", "よ",
    ];
    reader == Reader::Ipadic && !one_reading.iter().any(|e| rest.starts_with(e))
}

fn begins(text: &str, kanji: &str, next: &str) -> bool {
    text.strip_prefix(kanji)
        .is_some_and(|rest| rest.starts_with(|c| next.contains(c)))
}
