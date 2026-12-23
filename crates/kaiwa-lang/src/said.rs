//! Words the dictionaries read in a rarer way than people say them (私 わたくし, 温める
//! ぬくめる), found by comparing every N5 to N3 word and the scenarios' own furigana.

use crate::words::Tie;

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
    /// Where the word before does not bind ([`Tie::Loose`]). As the second part of a compound it
    /// is voiced or read in the Chinese way (弁当箱, くすり箱: ばこ), and the dictionary knows.
    Alone,
}

/// A whole word: 私 but not 私立.
const WHOLE: &[(&str, &str, Place)] = &[
    ("私", "わたし", Place::Anywhere),
    ("大勢", "おおぜい", Place::Anywhere),
    ("箱", "はこ", Place::Alone),
    ("米", "こめ", Place::Alone),
    ("辺", "へん", Place::Alone),
    ("語", "ご", Place::Anywhere),
    ("時々", "ときどき", Place::Anywhere),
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

/// How the word at `at` in `text`, `surface`, is said after a word that is `before` to it;
/// `None` when the reading of `reader` stands.
pub(crate) fn said(
    text: &str,
    at: usize,
    surface: &str,
    reader: Reader,
    before: Tie,
) -> Option<Said> {
    if unsure(&text[at..], surface, reader) {
        return Some(Said::Unsure);
    }

    let holds = |p: Place| p == Place::Anywhere || before == Tie::Loose;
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

#[cfg(test)]
mod tests {
    use crate::words::Tie;
    use crate::{Words, complete, furigana, unidic, with_ipadic, with_unidic};

    /// A token as UniDic gives it: surface, reading, what it is to the next one.
    type Built = (&'static str, Option<&'static str>, Tie);

    /// [`with_unidic`] over tokens built by hand, as CI has no UniDic.
    fn built(parts: &[Built]) -> String {
        let mut text = String::new();
        let tokens: Vec<unidic::Token> = parts
            .iter()
            .map(|&(surface, reading, tie)| {
                let start = text.len();
                text.push_str(surface);
                unidic::Token {
                    surface: surface.into(),
                    start,
                    end: text.len(),
                    reading: reading.map(Into::into),
                    counted: false,
                    suffix: false,
                    tie,
                }
            })
            .collect();
        with_unidic(&text, &tokens, None, &|s: &str| s.to_string())
    }

    #[test]
    fn unidic_s_rare_readings_are_replaced() {
        let one = |surface, reading| built(&[(surface, Some(reading), Tie::Loose)]);
        assert_eq!(one("私", "わたくし"), "{私|わたし}");
        assert_eq!(one("通じる", "つうずる"), "{通|つう}じる");
        assert_eq!(one("開い", "ひらい"), "開い");
        assert_eq!(one("種", "しゅ"), "種");
        assert_eq!(one("時々", "じじ"), "{時々|ときどき}");
        assert_eq!(one("解ける", "とける"), "解ける");
        // UniDic tells おり from ふり by the sentence.
        assert_eq!(one("降り", "ふり"), "{降|ふ}り");
        // Only the word itself.
        assert_eq!(one("私立", "しりつ"), "{私立|しりつ}");
    }

    #[test]
    fn the_word_before_decides_between_list_and_dictionary() {
        for (surface, reading, listed, kept) in [
            ("箱", "ばこ", "{箱|はこ}", "{箱|ばこ}"),
            ("米", "べい", "{米|こめ}", "{米|べい}"),
            ("深い", "ぶかい", "{深|ふか}い", "{深|ぶか}い"),
            ("辺", "べ", "{辺|へん}", "{辺|べ}"),
        ] {
            let word = (surface, Some(reading), Tie::Loose);
            assert_eq!(built(&[word]), listed);
            for (tie, want) in [(Tie::Loose, listed), (Tie::Binds, kept)] {
                assert_eq!(built(&[("た", None, tie), word]), format!("た{want}"));
            }
        }
    }

    /// The ties of IPADIC, which CI has.
    #[test]
    fn ipadic_knows_what_binds() {
        let words = Words::new().unwrap();
        for (head, tie) in [
            ("学校のげた", Tie::Binds),
            ("くすり", Tie::Binds),
            ("うたぐり", Tie::Binds),
            ("日本", Tie::Binds),
            ("3", Tie::Binds),
            ("買った", Tie::Loose),
            ("大きい", Tie::Loose),
            ("きれいな", Tie::Loose),
            ("この", Tie::Loose),
            ("これ", Tie::Loose),
            ("すごく", Tie::Loose),
            ("広くて", Tie::Loose),
            ("少し", Tie::Loose),
            ("まず", Tie::Loose),
            ("それから", Tie::Loose),
            ("肉より", Tie::Loose),
            ("はい、", Tie::Loose),
            ("はい ", Tie::Loose),
        ] {
            assert_eq!(crate::tie_at(&words.words(head), head), tie, "{head}");
        }

        let read = |text| with_ipadic(&words, text, None, &|s: &str| s.to_string());
        for (text, want) in [
            ("学校のげた箱", "げた{箱|ばこ}"),
            ("くすり箱", "くすり{箱|ばこ}"),
            ("うたぐり深い", "{深|ぶか}い"),
            ("買った箱", "{箱|はこ}"),
            ("すごく深い", "{深|ふか}い"),
            ("フランス語", "{語|ご}"),
        ] {
            let got = read(text);
            assert!(got.contains(want), "{text}: {got}");
        }
    }

    /// The word list reads 箱, 米 and 深い alone; only real UniDic shows these.
    #[test]
    fn unidic_reads_by_the_word_before() {
        if !unidic::available() {
            return;
        }
        let words = Words::new().unwrap();
        let mut wrong = Vec::new();
        for (want, texts) in [
            (
                "{深|ふか}",
                &[
                    "この川はすごく深いです。",
                    "川は広くて深いです。",
                    "この池は少し深いです。",
                ][..],
            ),
            (
                "{米|こめ}",
                &[
                    "肉より米が好きです。",
                    "やっぱり米がいい。",
                    "毎日米を食べます。",
                ],
            ),
            (
                "{箱|はこ}",
                &[
                    "それから箱を閉めます。",
                    "まず箱を開けます。",
                    "買った箱",
                    "大きい箱",
                    "きれいな箱",
                    "この箱",
                    "全部箱に入れました。",
                    "今箱を開けます。",
                ],
            ),
            (
                "{箱|ばこ}",
                &["学校のげた箱", "ひも箱", "くすり箱", "おかし箱", "弁当箱"],
            ),
            ("{深|ぶか}", &["うたぐり深い", "つつしみ深い"]),
            ("{辺|へん}", &["この辺は静かです。", "その辺に置いて。"]),
            (
                "{語|ご}",
                &[
                    "その語の意味は何ですか。",
                    "この語は難しいです。",
                    "日本語",
                    "ドイツ語",
                ],
            ),
        ] {
            for text in texts {
                let got = furigana(&words, text);
                if !got.contains(want) {
                    wrong.push(got);
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// A reply that marks only the first part: the rest is still read after it.
    #[test]
    fn a_part_without_markup_knows_the_word_before() {
        let words = Words::new().unwrap();
        let tie = |line| crate::tie_before(Some((&words, line)), "箱", 0, || Tie::Loose);
        assert_eq!(tie("弁当"), Tie::Binds);
        assert_eq!(tie("大きい"), Tie::Loose);

        // As a word of its own 語 is ご after a noun, too; 物語 is one word.
        let line = Some((&words, "日本"));
        let read = with_ipadic(&words, "語", line, &|s: &str| s.to_string());
        assert_eq!(read, "{語|ご}");

        // IPADIC reads 箱 alone はこ anyway.
        if !unidic::available() {
            return;
        }
        for (markup, want) in [
            ("{弁当|べんとう}箱", "{箱|ばこ}"),
            ("{大|おお}きい箱", "{箱|はこ}"),
            ("{買|か}った箱", "{箱|はこ}"),
            ("これは{学校|がっこう}のげた箱", "{箱|ばこ}"),
        ] {
            let got = complete(&words, markup);
            assert!(got.ends_with(want), "{markup}: {got}");
        }
    }
}
