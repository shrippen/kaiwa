//! "Deine Wörter" (/LF611/, F-7): every word and phrase of the review, searched and filtered, and
//! a review round of exactly the selection. The page shows the rows; what is firm
//! ([`Item::is_sure`]), what a search matches and which items a round holds is decided here.

use std::path::Path;

use kaiwa_core::Lang;
use kaiwa_core::clock::Moment;
use kaiwa_core::srs::{Item, WordFilter};
use serde_json::{Value, json};

use crate::Backend;

/// An item with what a search looks in.
struct Entry {
    item: Item,
    markup: String,
    meaning: String,
}

impl Entry {
    /// Whether the folded `query` is in the text, its reading or its meaning.
    fn matches(&self, query: &str) -> bool {
        let reading = kaiwa_core::spoken(&self.markup);
        [
            kaiwa_core::plain(&self.markup),
            reading,
            self.meaning.clone(),
        ]
        .iter()
        .any(|field| fold(field).contains(query))
    }
}

/// Lower case, katakana as hiragana: ガッコウ finds がっこう and 学校.
fn fold(s: &str) -> String {
    kaiwa_lang::words::hiragana(&s.to_lowercase())
}

/// The items for a filter and a search, the newest on top, equal ones by text.
fn select(
    st: &Backend,
    dict: &Path,
    now: Moment,
    filter: WordFilter,
    query: &str,
    lang: Lang,
) -> anyhow::Result<Vec<Entry>> {
    let query = fold(query.trim());
    let mut items = st.store.items()?;
    items.retain(|i| filter.admits(i, now));
    items.sort_by(|a, b| b.added.unix.cmp(&a.added.unix).then(a.text.cmp(&b.text)));
    // A phrase has no dictionary entry: the tutor's translation, once asked (/LF611/).
    let told = st.store.meanings_in(lang.code())?;
    let entries = items.into_iter().map(|item| {
        let mut meaning = crate::lookup::meaning_in(dict, &item.text, lang);
        if meaning.is_empty() {
            meaning = told.get(&item.text).cloned().unwrap_or_default();
        }
        Entry {
            markup: kaiwa_lang::complete(crate::lookup::words(), &item.text),
            meaning,
            item,
        }
    });
    Ok(entries.filter(|e| e.matches(&query)).collect())
}

/// The words page: {"filters": ["all", "unsure", "sure"], "rows": [{"text", "markup", "meaning",
/// "sure", "lastSure", "kind", "voice"}]}; `lastSure` is an ISO date, empty when the word was
/// never firm; `markup` and `voice` are what "Anhören" says (/LF611/). `filter` is one of `filters`.
pub fn words(st: &Backend, now: Moment, filter: &str, query: &str) -> anyhow::Result<Value> {
    words_in(st, &kaiwa_lang::dictionary_path(), now, filter, query)
}

/// [`words`] with the dictionary at `dict`.
pub fn words_in(
    st: &Backend,
    dict: &Path,
    now: Moment,
    filter: &str,
    query: &str,
) -> anyhow::Result<Value> {
    let lang = st.store.profile()?.ui_lang;
    let entries = select(st, dict, now, WordFilter::parse(filter), query, lang)?;
    let rows = Value::Array(
        entries
            .iter()
            .map(|e| {
                json!({
                    "text": e.item.text,
                    "markup": e.markup,
                    "meaning": e.meaning,
                    "sure": e.item.is_sure(now),
                    "lastSure": e.item.last_sure().map(|d| d.iso()).unwrap_or_default(),
                    "kind": e.item.kind,
                    "voice": crate::daily::DEFAULT_VOICE,
                })
            })
            .collect(),
    );
    Ok(json!({ "filters": WordFilter::NAMES, "rows": rows }))
}

impl Backend {
    /// "Diese wiederholen": a review round of exactly the words the filter and the search show,
    /// the least recalled first. Returns how many; none starts nothing.
    pub fn review_these(&self, now: Moment, filter: &str, query: &str) -> anyhow::Result<usize> {
        let dict = kaiwa_lang::dictionary_path();
        let lang = self.store.profile()?.ui_lang;
        let mut items: Vec<Item> =
            select(self, &dict, now, WordFilter::parse(filter), query, lang)?
                .into_iter()
                .map(|e| e.item)
                .collect();
        if items.is_empty() {
            return Ok(0);
        }
        items.sort_by(|a, b| a.retrievability(now).total_cmp(&b.retrievability(now)));
        let n = items.len();
        self.start_pick(items.into_iter().map(|i| i.text).collect(), now);
        Ok(n)
    }

    /// Ends the round picked from the words (leaving the review).
    pub fn end_review_pick(&self) {
        self.end_pick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiwa_core::srs::{Grade, ItemKind, Source};

    fn put(b: &Backend, text: &str, grade: Option<Grade>, added: Moment) -> Item {
        let mut item = Item::new(text, ItemKind::Word, Source::NewWord, added);
        if let Some(g) = grade {
            item.review(g, added);
        }
        b.store.put_item(&item).unwrap();
        item
    }

    fn texts(v: &Value) -> Vec<&str> {
        v["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["text"].as_str().unwrap())
            .collect()
    }

    fn backend(name: &str) -> (crate::TempBackend, Moment) {
        let b = crate::TempBackend::new(name, false).unwrap();
        let now = crate::now();
        put(&b, "学校", Some(Grade::Good), now);
        put(&b, "先生", Some(Grade::Again), now.plus_secs(-86_400));
        put(&b, "コーヒー", None, now.plus_secs(-2 * 86_400));
        (b, now)
    }

    #[test]
    fn the_profile_counts_sure_words_as_the_word_list() {
        let b = crate::TempBackend::new("stats-sure", false).unwrap();
        let now = crate::now();
        // Two just answered "good": firm, far from three weeks of stability. One stable for
        // a month but not seen for a year: due, not firm.
        put(&b, "駅", Some(Grade::Good), now);
        put(&b, "本", Some(Grade::Good), now);
        let year = now.plus_secs(-365 * 86_400);
        let mut forgotten = put(&b, "水", Some(Grade::Good), year);
        forgotten.stability = Some(30.0);
        b.store.put_item(&forgotten).unwrap();
        assert_eq!(crate::views::stats(&b, now).unwrap()["learnt"], 2);
    }

    #[test]
    fn the_filter_shows_firm_or_unsure_words() {
        let (b, now) = backend("words-filter");
        assert_eq!(
            texts(&words(&b, now, "all", "").unwrap()),
            ["学校", "先生", "コーヒー"],
            "all, the newest first"
        );
        assert_eq!(texts(&words(&b, now, "sure", "").unwrap()), ["学校"]);
        assert_eq!(
            texts(&words(&b, now, "unsure", "").unwrap()),
            ["先生", "コーヒー"]
        );
        let v = words(&b, now, "all", "").unwrap();
        assert_eq!(v["filters"], json!(["all", "unsure", "sure"]));
        let rows = &v["rows"];
        assert_eq!(rows[0]["sure"], true);
        assert_eq!(rows[0]["lastSure"], now.day().iso());
        assert_eq!(rows[1]["lastSure"], "", "never firm: no date");
        assert!(rows[0]["markup"].as_str().unwrap().contains("{学校|"));
        for r in rows.as_array().unwrap() {
            assert!(!r["markup"].as_str().unwrap().is_empty());
            assert_eq!(r["voice"], crate::daily::DEFAULT_VOICE, "{r}");
        }
    }

    #[test]
    fn a_search_matches_kanji_kana_and_the_filter_too() {
        let (b, now) = backend("words-search");
        assert_eq!(texts(&words(&b, now, "all", "学").unwrap()), ["学校"]);
        assert_eq!(texts(&words(&b, now, "all", "がっこう").unwrap()), ["学校"]);
        assert_eq!(
            texts(&words(&b, now, "all", "ガッコウ").unwrap()),
            ["学校"],
            "katakana finds hiragana"
        );
        assert_eq!(
            texts(&words(&b, now, "all", "こーひー").unwrap()),
            ["コーヒー"]
        );
        assert_eq!(
            texts(&words(&b, now, "sure", "先生").unwrap()),
            Vec::<&str>::new()
        );
        assert_eq!(
            texts(&words(&b, now, "unsure", " 先生 ").unwrap()),
            ["先生"]
        );
    }

    #[test]
    fn a_search_matches_the_meaning() {
        let b = crate::TempBackend::new("words-meaning", false).unwrap();
        let now = crate::now();
        put(&b, "駅", Some(Grade::Good), now);
        put(&b, "学校", Some(Grade::Good), now);
        let dict =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/dict/kaiwa-dict-excerpt.sqlite");
        let found = |q: &str| words_in(&b, &dict, now, "all", q).unwrap();
        let eki = found("")["rows"]
            .as_array()
            .and_then(|r| r.iter().find(|r| r["text"] == "駅").cloned())
            .unwrap();
        assert_eq!(eki["meaning"], "Bahnhof, Station");
        assert_eq!(texts(&found("bahnhof")), ["駅"], "the meaning, any case");
        assert_eq!(texts(&found("Station")), ["駅"]);
        assert_eq!(texts(&found("nichts davon")), Vec::<&str>::new());
    }

    #[test]
    fn a_round_holds_exactly_the_selection() {
        let (b, now) = backend("words-round");
        assert_eq!(b.review_these(now, "sure", "zzz").unwrap(), 0);
        assert!(b.picked().is_none(), "nothing selected starts nothing");

        assert_eq!(b.review_these(now, "unsure", "").unwrap(), 2);
        let shown = json!({ "rows": crate::views::review(&b, now, 10).unwrap() });
        let mut got = texts(&shown);
        got.sort();
        assert_eq!(got, ["コーヒー", "先生"]);
        let r = b.review_round(now, "").unwrap();
        assert_eq!(
            (r["total"].as_u64(), r["done"].as_u64()),
            (Some(2), Some(0))
        );

        b.answer_review("先生", "先生", false, now);
        let r = b.review_round(now, "").unwrap();
        assert_eq!(
            (r["total"].as_u64(), r["done"].as_u64()),
            (Some(2), Some(1))
        );
        assert_eq!(
            texts(&json!({ "rows": crate::views::review(&b, now, 10).unwrap() })),
            ["コーヒー"]
        );
        assert_eq!(r["finished"], false);

        b.answer_review("コーヒー", "", false, now);
        let r = b.review_round(now, "").unwrap();
        assert_eq!(r["finished"], true);
        assert_eq!(r["total"], 2);

        b.close_round(now);
        assert!(b.picked().is_none(), "leaving the result ends the round");
    }

    #[test]
    fn leaving_the_review_ends_a_round_under_way() {
        let (b, now) = backend("words-leave");
        b.review_these(now, "all", "").unwrap();
        b.end_review_pick();
        assert!(b.picked().is_none());
    }
}
