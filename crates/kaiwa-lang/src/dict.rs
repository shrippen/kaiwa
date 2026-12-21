//! The dictionary of the data package kaiwa-data (L-06, ADR-007): JMdict with English and
//! German meanings, Kanjium accents, names from JMnedict (Q-13) and the JLPT levels of tanos
//! (Q-01). Opened read-only; the schema is described in the README of
//! kaiwa-data.

use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;

use crate::LangError;
use crate::accent::Accent;
use crate::pos;

/// The schema version this reader understands (kaiwa-data `SCHEMA_VERSION`).
pub const SCHEMA: u32 = 2;
/// Senses shown at most.
const MAX_SENSES: usize = 5;

pub struct Dictionary {
    db: Connection,
}

/// What the lookup shows for a word.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entry {
    /// JMdict ent_seq.
    pub id: i64,
    /// The spelling looked up (食べる).
    pub word: String,
    /// Its reading in kana (たべる); equal to `word` for a kana word.
    pub reading: String,
    /// Part of speech in the UI language (Verb (ichidan), transitiv).
    pub pos: Vec<String>,
    /// The meanings, one list of glosses per sense.
    pub senses: Vec<Vec<String>>,
    /// The language of the meanings ("de" or "en").
    pub lang: String,
    /// The meanings are English because JMdict has none in the UI language (M-01).
    pub fallback: bool,
    /// A common word (JMdict news1, ichi1, spec, gai1).
    pub common: bool,
    /// The target accent (Kanjium), if known.
    pub accent: Option<Accent>,
    /// Other verbs the inflected form may be (かって: かつ, かる after かう), common first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Other>,
}

/// A verb offered next to the one shown.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Other {
    /// The dictionary form (かつ).
    pub word: String,
    /// The first meaning in the UI language, or in English.
    pub meaning: String,
}

/// A name (JMnedict) for a word JMdict does not have: 田中, 新宿 (Q-13).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Name {
    /// The spelling looked up.
    pub word: String,
    /// Its reading in kana.
    pub reading: String,
    /// JMnedict kinds: surname, given, place, station …
    pub kinds: Vec<String>,
    /// The first romanisation or translation (Tanaka).
    pub trans: Option<String>,
}

/// Honorifics after a name and their reading: 田中さん is looked up as 田中.
const HONORIFICS: [(&str, &str); 6] = [
    ("さん", "さん"),
    ("様", "さま"),
    ("さま", "さま"),
    ("くん", "くん"),
    ("ちゃん", "ちゃん"),
    ("先生", "せんせい"),
];

/// Added in kana, where the tokenizer says 名詞 for a pronoun or a number: ここ is "here", not
/// 九 (nine); なん is 何, not 難; いち is 一, not 位置. A pronoun beats a number and any gap
/// in frequency, not a different part of speech or a matching reading.
const PRONOUN_BONUS: i64 = 60;
const NUMBER_BONUS: i64 = 40;

/// For a word in kana, an entry usually written in kana (JMdict's `uk`) with no common kanji
/// spelling: 居る for いる, not 射る or 要る.
const KANA_BONUS: i64 = 40;

/// The rank of a common entry without `nf` (it has another priority, as 為る and 何 have), and
/// of an entry without any priority: both after every `nf` of 1 to 48.
const COMMON_NF: i64 = 49;
const RARE_NF: i64 = 50;

/// What an inflected verb ends in when it is complete: し・た, い・て. A form without one
/// (みず, くち) may be a noun the tokenizer took for a verb stem.
const VERB_ENDINGS: [&str; 10] = [
    "た",
    "だ",
    "て",
    "で",
    "ない",
    "ます",
    "ません",
    "れば",
    "よう",
    "ば",
];

/// Whether an entry must be of the part of speech the tokenizer gave.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fit {
    Prefer,
    Require,
    /// Only a common expression or interjection (いらっしゃいませ, しまった, not 来た: きた).
    Phrase,
    /// Only a common entry, of any part of speech.
    Common,
    /// Only an entry of the part of speech that is usually written in kana (JMdict's `uk`):
    /// the formal noun こと is 事, not 琴.
    Formal,
}

/// JMdict codes tried for a particle IPADIC knows and JMdict has no particle of: じゃ
/// finds the copula (2851029, "be; is", right for じゃない), ちゃ the expression ては.
const PARTICLE_ALTERNATIVES: [&str; 2] = ["cop", "exp"];

/// What a kana verb may end in when its sound-changed form (かって, よんで) leaves the choice
/// open, with the JMdict code of the verb class: かう, かつ, かる. The tokenizer's own pick
/// outside of them (いって: 行く) stays.
const SOUND_CHANGES: [(&str, &[(&str, &str)]); 2] = [
    ("っ", &[("う", "v5u"), ("つ", "v5t"), ("る", "v5r")]),
    ("ん", &[("ぬ", "v5n"), ("ぶ", "v5b"), ("む", "v5m")]),
];

/// The IPADIC kinds of noun that lean on the word before: こと, もの (dependent), よう
/// (auxiliary stem).
const FORMAL_KINDS: [&str; 2] = ["非自立", "助動詞語幹"];

/// IPADIC takes そう after a stem (降りそう) for a noun suffix.
const STEM_SUFFIX: &str = "そう";

/// Kinds a conversation meets first, preferred when a spelling has several entries.
const COMMON_KINDS: [&str; 7] = [
    "surname", "given", "fem", "masc", "place", "station", "person",
];

struct Form {
    kind: String,
    text: String,
    restr: Option<Vec<String>>,
}

struct Sense {
    lang: String,
    pos: Vec<String>,
    stagk: Option<Vec<String>>,
    stagr: Option<Vec<String>>,
    glosses: Vec<String>,
}

/// ASCII letters and digits to their full-width forms (T → Ｔ), as JMdict writes them.
pub fn full_width(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' | 'A'..='Z' | 'a'..='z' => char::from_u32(c as u32 + 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

fn is_kanji(c: char) -> bool {
    matches!(c, '\u{4e00}'..='\u{9fff}')
}

fn json_list(s: Option<String>) -> Option<Vec<String>> {
    s.and_then(|s| serde_json::from_str(&s).ok())
}

impl Dictionary {
    pub fn open(path: &Path) -> Result<Self, LangError> {
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let schema: Option<String> = db
            .query_row("SELECT value FROM meta WHERE key = 'schema'", [], |r| {
                r.get(0)
            })
            .optional()?;
        match schema.and_then(|s| s.parse::<u32>().ok()) {
            Some(SCHEMA) => Ok(Self { db }),
            other => Err(LangError::Schema(other)),
        }
    }

    /// The version of the package (meta `version`).
    pub fn version(&self) -> Result<String, LangError> {
        Ok(self
            .db
            .query_row("SELECT value FROM meta WHERE key = 'version'", [], |r| {
                r.get(0)
            })?)
    }

    /// The sources with their licence and attribution, for "About" (/LD050/).
    pub fn sources(&self) -> Result<Vec<(String, String, String)>, LangError> {
        let mut st = self
            .db
            .prepare("SELECT name, licence, attribution FROM source ORDER BY id")?;
        let rows = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// The name a word of a line stands for, when JMdict has no entry (Q-13): the spelling as
    /// written or without an honorific (田中さん → 田中); among several readings the one of the
    /// line, among kinds the everyday ones first.
    pub fn lookup_name(&self, w: &crate::LineWord) -> Result<Option<Name>, LangError> {
        let line = w.reading.as_deref().map(crate::words::hiragana);
        let mut spellings = vec![(w.text.clone(), line.clone())];
        if let Some((bare, kana)) = HONORIFICS
            .iter()
            .find_map(|(h, kana)| w.text.strip_suffix(h).map(|b| (b, kana)))
            .filter(|(b, _)| !b.is_empty())
        {
            let reading = line
                .as_deref()
                .and_then(|l| l.strip_suffix(kana))
                .map(String::from);
            spellings.push((bare.to_string(), reading));
        }
        for (spelling, line) in spellings {
            let mut st = self.db.prepare(
                "SELECT reading, types, trans FROM name WHERE kanji = ?1
                 UNION ALL SELECT reading, types, trans FROM name
                     WHERE kanji IS NULL AND reading IN (?1, ?2)",
            )?;
            let rows: Vec<(String, String, Option<String>)> = st
                .query_map(params![spelling, crate::words::hiragana(&spelling)], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?
                .collect::<rusqlite::Result<_>>()?;
            let best = rows
                .into_iter()
                .enumerate()
                .map(|(i, (reading, types, trans))| {
                    let kinds: Vec<String> = serde_json::from_str(&types).unwrap_or_default();
                    let mut score = 0;
                    if line
                        .as_deref()
                        .is_some_and(|l| crate::words::hiragana(&reading) == l)
                    {
                        score += 100;
                    }
                    if kinds.iter().any(|k| COMMON_KINDS.contains(&k.as_str())) {
                        score += 10;
                    }
                    // On a tie the first row: JMnedict's own order.
                    ((score, std::cmp::Reverse(i)), reading, kinds, trans)
                })
                .max_by_key(|(key, ..)| *key);
            if let Some((_, reading, kinds, trans)) = best {
                return Ok(Some(Name {
                    word: spelling,
                    reading,
                    kinds,
                    trans,
                }));
            }
        }
        Ok(None)
    }

    /// The JLPT level of a word in the tanos lists (5 = N5 … 1 = N1), the easiest if it has
    /// several; an estimate, one source for Kaiwa's own level (Q-01) and the level check
    /// (/LF221/, `tests/levels.rs`). A word in kana also
    /// matches the reading of a kanji spelling (いる → 居る).
    pub fn jlpt(&self, word: &str, reading: &str) -> Result<Option<u8>, LangError> {
        Ok(self
            .db
            .query_row(
                "SELECT max(level) FROM jlpt WHERE (word = ?1 OR reading = ?1)
                     AND (reading = ?2 OR ?2 = '')",
                params![word, crate::words::hiragana(reading)],
                |r| r.get::<_, Option<u8>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Looks up a word of a line: as written first (いらっしゃいませ is an expression of its
    /// own), then in its dictionary form (食べました → 食べる). A verb, adjective or auxiliary in
    /// an inflected form is its dictionary form (した is する, not 舌), unless it is a common
    /// noun in kana and has no ending (みず is 水, IPADIC takes it for a stem of みる).
    pub fn lookup_word(&self, w: &crate::LineWord, lang: &str) -> Result<Option<Entry>, LangError> {
        let pos = pos::jmdict_prefix(&w.pos);
        let inflected = w.text != w.key;
        let reading = w.reading.as_deref();
        let verbal = inflected && matches!(w.pos.as_str(), "動詞" | "形容詞" | "助動詞");
        if verbal && let Some(e) = self.lookup_form(w, pos, lang)? {
            return Ok(Some(e));
        }
        if let Some(e) = self.lookup_particle(w, pos, lang)? {
            return Ok(Some(e));
        }
        if let Some(e) = self.lookup_formal(w, pos, lang)? {
            return Ok(Some(e));
        }
        if inflected && let Some(e) = self.lookup_with(&w.text, None, pos, Fit::Prefer, lang)? {
            return Ok(Some(e));
        }
        if let Some(e) = self.lookup_with(&w.key, reading, pos, Fit::Prefer, lang)? {
            return Ok(Some(e));
        }
        if let Some(f) = &w.fallback
            && let Some(e) = self.lookup_with(f, None, pos, Fit::Prefer, lang)?
        {
            return Ok(Some(e));
        }
        // JMdict writes latin letters in a word full width (Ｔシャツ).
        let wide = full_width(&w.key);
        if wide != w.key {
            return self.lookup_with(&wide, None, pos, Fit::Prefer, lang);
        }
        Ok(None)
    }

    /// A particle IPADIC knows and JMdict has no particle of (じゃ, ちゃ).
    fn lookup_particle(
        &self,
        w: &crate::LineWord,
        pos: Option<&str>,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        let reading = w.reading.as_deref();
        if w.pos != "助詞"
            || self
                .lookup_with(&w.key, reading, pos, Fit::Require, lang)?
                .is_some()
        {
            return Ok(None);
        }
        for tag in PARTICLE_ALTERNATIVES {
            if let Some(e) = self.lookup_with(&w.key, reading, Some(tag), Fit::Require, lang)? {
                return Ok(Some(e));
            }
        }
        Ok(None)
    }

    /// A noun that leans on the word before it: こと is 事, not 琴; よう is 様; そう after a
    /// verb or adjective stem (降りそう) is the auxiliary, not a noun.
    fn lookup_formal(
        &self,
        w: &crate::LineWord,
        pos: Option<&str>,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        if w.pos != "名詞" {
            return Ok(None);
        }
        let reading = w.reading.as_deref();
        if FORMAL_KINDS.contains(&w.sub.as_str()) {
            return self.lookup_with(&w.key, reading, pos, Fit::Formal, lang);
        }
        if w.sub == "接尾" && w.key == STEM_SUFFIX {
            return self.lookup_with(&w.key, reading, Some("aux"), Fit::Require, lang);
        }
        Ok(None)
    }

    /// An inflected verb, adjective or auxiliary as the entry of its own (貸してあげる,
    /// いらっしゃいませ) or in its dictionary form. One character is a particle or an ending,
    /// never an entry of its own: な is だ, not "don't".
    fn lookup_form(
        &self,
        w: &crate::LineWord,
        pos: Option<&str>,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        let long = w.text.chars().count() > 1;
        let kana = long && !w.text.chars().any(is_kanji);
        let ended = VERB_ENDINGS.iter().any(|e| w.text.ends_with(e));
        // An auxiliary is never a noun's stem: なら is not 奈良. A conditional that is an
        // entry of its own wins over the base form: a particle (たら) or a conjunction
        // (だったら, でしたら), not だ or です. なら is both: the conjunction (1009470) wins in the loop.
        let auxiliary = w.pos == "助動詞";
        for tag in ["prt", "conj"] {
            if kana
                && auxiliary
                && let Some(e) = self.lookup_with(&w.text, None, Some(tag), Fit::Require, lang)?
            {
                return Ok(Some(e));
            }
        }
        if kana
            && !auxiliary
            && !ended
            && let Some(e) = self.lookup_with(&w.text, None, Some("n"), Fit::Common, lang)?
        {
            return Ok(Some(e));
        }
        for fit in [Fit::Phrase, Fit::Require] {
            if long && let Some(e) = self.lookup_with(&w.text, None, pos, fit, lang)? {
                return Ok(Some(e));
            }
        }
        self.lookup_sound_change(w, pos, lang)
    }

    /// A kana verb with a sound change (かって, よんで): the tokenizer picks one dictionary form
    /// (かつ, よぶ) though several fit, and without kanji the line does not say which. Shows
    /// the tokenizer's verb and offers the others the form can be. Any other word: the entry
    /// of the tokenizer's dictionary form.
    fn lookup_sound_change(
        &self,
        w: &crate::LineWord,
        pos: Option<&str>,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        let plain = || self.lookup_with(&w.key, w.reading.as_deref(), pos, Fit::Require, lang);
        if w.pos != "動詞" || w.text.chars().chain(w.key.chars()).any(is_kanji) {
            return plain();
        }
        let stem: String = w
            .text
            .chars()
            .zip(w.key.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect();
        let rest = &w.text[stem.len()..];
        let picked = &w.key[stem.len()..];
        let Some((_, endings)) = SOUND_CHANGES.iter().find(|(c, _)| rest.starts_with(c)) else {
            return plain();
        };
        if !endings.iter().any(|(e, _)| *e == picked) {
            return plain();
        }
        let Some(mut best) = plain()? else {
            return Ok(None);
        };
        let mut found = Vec::new();
        for (ending, class) in endings.iter().filter(|(e, _)| *e != picked) {
            let form = format!("{stem}{ending}");
            if let Some(hit) = self.lookup_scored(&form, None, Some(class), Fit::Require, lang)? {
                found.push(hit);
            }
        }
        found.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        best.others = found
            .into_iter()
            .map(|(e, _)| Other {
                meaning: e
                    .senses
                    .first()
                    .map(|s| s.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
                    .unwrap_or_default(),
                word: e.word,
            })
            .collect();
        Ok(Some(best))
    }

    /// Looks a word up: `key` as written or in its dictionary form, `reading` (kana) to choose
    /// between entries with the same spelling, `lang` the UI language ("de", "en").
    pub fn lookup(
        &self,
        key: &str,
        reading: Option<&str>,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        self.lookup_with(key, reading, None, Fit::Prefer, lang)
    }

    /// `pos`: the start of the JMdict code the word's part of speech has (`prt` for a
    /// particle), to choose は the particle over 葉; with [`Fit::Require`] an entry of another
    /// kind does not count.
    fn lookup_with(
        &self,
        key: &str,
        reading: Option<&str>,
        pos: Option<&str>,
        fit: Fit,
        lang: &str,
    ) -> Result<Option<Entry>, LangError> {
        Ok(self
            .lookup_scored(key, reading, pos, fit, lang)?
            .map(|(e, _)| e))
    }

    /// [`Self::lookup_with`] and the score of the entry it chose, to rank hits of several keys.
    fn lookup_scored(
        &self,
        key: &str,
        reading: Option<&str>,
        pos: Option<&str>,
        fit: Fit,
        lang: &str,
    ) -> Result<Option<(Entry, i64)>, LangError> {
        let mut st = self.db.prepare(
            "SELECT e.id, e.common, e.nf FROM entry e
             WHERE e.id IN (SELECT entry FROM form WHERE text = ?1)",
        )?;
        let candidates: Vec<(i64, bool, Option<i64>)> = st
            .query_map([key], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut best: Option<(i64, i64, Vec<Form>, bool)> = None;
        for (id, common, nf) in candidates {
            let forms = self.forms(id)?;
            let reads = reading.is_some_and(|r| forms.iter().any(|f| f.kind == "r" && f.text == r));
            let kana_key = !key.chars().any(is_kanji);
            let noun = pos == Some("n");
            // A pronoun or a number in kana is a noun for the tokenizer (ここ, なん, さん); in
            // kanji the tokenizer's 何時 would take a pronoun (いつ) from the noun (なんじ).
            let kana_noun = noun && kana_key;
            let pronoun = kana_noun && self.has_pos(id, "pn").unwrap_or(false);
            // A number first of all (三 さん), not a word with a number among its senses
            // (京 きょう, the capital and 10¹⁶, would take 今日 from きょう).
            let number = kana_noun && self.first_pos(id, "num").unwrap_or(false);
            // An expression is as good as an interjection (やった, いってらっしゃい).
            let fits = pronoun
                || pos.is_some_and(|p| self.has_pos(id, p).unwrap_or(false))
                || pos == Some("int") && self.has_pos(id, "exp").unwrap_or(false);
            if fit == Fit::Phrase && !(common && self.is_phrase(id)) {
                continue;
            }
            if fit == Fit::Common && !common {
                continue;
            }
            if fit == Fit::Require && pos.is_some() && !fits {
                continue;
            }
            if fit == Fit::Formal && !(fits && self.has_uk(id)?) {
                continue;
            }
            let kana = kana_key && self.usually_kana(id).unwrap_or(false);
            // A matching reading first, then the part of speech, then common and frequent words.
            let score = i64::from(reads) * 1000
                + i64::from(fits) * 500
                + i64::from(common) * 100
                + i64::from(pronoun) * PRONOUN_BONUS
                + i64::from(number) * NUMBER_BONUS
                + i64::from(kana) * KANA_BONUS
                - nf.unwrap_or(if common { COMMON_NF } else { RARE_NF });
            if best.as_ref().is_none_or(|b| score > b.1) {
                best = Some((id, score, forms, common));
            }
        }
        let Some((id, score, forms, common)) = best else {
            return Ok(None);
        };
        Ok(Some((
            self.entry(id, &forms, key, reading, common, lang)?,
            score,
        )))
    }

    /// The entry `id`, shown for `key`: reading, senses in the UI language, part of speech, accent.
    fn entry(
        &self,
        id: i64,
        forms: &[Form],
        key: &str,
        reading: Option<&str>,
        common: bool,
        lang: &str,
    ) -> Result<Entry, LangError> {
        let is_kanji = forms.iter().any(|f| f.kind == "k" && f.text == key);
        let reading = forms
            .iter()
            .filter(|f| f.kind == "r")
            .find(|f| reading.is_some_and(|r| r == f.text))
            .or_else(|| {
                forms.iter().filter(|f| f.kind == "r").find(|f| {
                    !is_kanji && f.text == key
                        || is_kanji && f.restr.as_ref().is_none_or(|r| r.iter().any(|k| k == key))
                })
            })
            .map(|f| f.text.clone())
            .unwrap_or_else(|| key.to_string());

        let senses: Vec<Sense> = self
            .senses(id)?
            .into_iter()
            .filter(|s| {
                s.stagk
                    .as_ref()
                    .is_none_or(|k| !is_kanji || k.iter().any(|k| k == key))
                    && s.stagr.as_ref().is_none_or(|r| r.contains(&reading))
            })
            .collect();
        let pos_codes: Vec<String> = senses
            .iter()
            .find(|s| s.lang == "en" && !s.pos.is_empty())
            .map(|s| s.pos.clone())
            .unwrap_or_default();
        let own: Vec<&Sense> = senses.iter().filter(|s| s.lang == lang).collect();
        let (shown, used, fallback) = if own.is_empty() {
            (
                senses.iter().filter(|s| s.lang == "en").collect::<Vec<_>>(),
                "en",
                lang != "en",
            )
        } else {
            (own, lang, false)
        };
        let accent = self.accent_of(key, &reading, &pos_codes)?;
        Ok(Entry {
            id,
            word: key.to_string(),
            reading,
            pos: pos_codes
                .iter()
                .filter_map(|c| pos::label(c, lang).or_else(|| self.entity(c)))
                .collect(),
            senses: shown
                .into_iter()
                .take(MAX_SENSES)
                .map(|s| {
                    let mut seen = std::collections::HashSet::new();
                    s.glosses
                        .iter()
                        .filter(|g| seen.insert(g.as_str()))
                        .cloned()
                        .collect()
                })
                .collect(),
            lang: used.to_string(),
            fallback,
            common,
            accent,
            others: Vec::new(),
        })
    }

    /// Whether a sense of the entry is usually written in kana (JMdict's `uk`).
    fn has_uk(&self, id: i64) -> Result<bool, LangError> {
        Ok(self.db.query_row(
            "SELECT count(*) FROM sense WHERE entry = ?1 AND lang = 'en' AND misc LIKE '%\"uk\"%'",
            [id],
            |r| r.get::<_, i64>(0),
        )? > 0)
    }

    /// Whether the entry is usually written in kana (JMdict's `uk`) and has no common kanji spelling.
    fn usually_kana(&self, id: i64) -> Result<bool, LangError> {
        Ok(self.db.query_row(
            "SELECT count(*) FROM sense WHERE entry = ?1 AND lang = 'en' AND misc LIKE '%\"uk\"%'
                 AND NOT EXISTS (SELECT 1 FROM form WHERE entry = ?1 AND kind = 'k' AND common = 1)",
            [id],
            |r| r.get::<_, i64>(0),
        )? > 0)
    }

    /// Whether the entry is an expression or an interjection.
    fn is_phrase(&self, id: i64) -> bool {
        self.has_pos(id, "exp").unwrap_or(false) || self.has_pos(id, "int").unwrap_or(false)
    }

    /// Whether one of the entry's English senses has a part of speech of the kind `prefix`.
    fn has_pos(&self, id: i64, prefix: &str) -> Result<bool, LangError> {
        Ok(self
            .senses(id)?
            .iter()
            .filter(|s| s.lang == "en")
            .any(|s| s.pos.iter().any(|p| pos::fits(prefix, p))))
    }

    /// Whether the entry's first English sense has a part of speech of the kind `prefix`.
    fn first_pos(&self, id: i64, prefix: &str) -> Result<bool, LangError> {
        Ok(self
            .senses(id)?
            .iter()
            .find(|s| s.lang == "en")
            .is_some_and(|s| s.pos.iter().any(|p| pos::fits(prefix, p))))
    }

    fn forms(&self, id: i64) -> Result<Vec<Form>, LangError> {
        let mut st = self
            .db
            .prepare("SELECT kind, text, restr FROM form WHERE entry = ?1 ORDER BY kind, ord")?;
        let rows = st
            .query_map([id], |r| {
                Ok(Form {
                    kind: r.get(0)?,
                    text: r.get(1)?,
                    restr: json_list(r.get(2)?),
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    fn senses(&self, id: i64) -> Result<Vec<Sense>, LangError> {
        let mut st = self.db.prepare(
            "SELECT lang, pos, stagk, stagr, glosses FROM sense WHERE entry = ?1 ORDER BY lang, ord",
        )?;
        let rows = st
            .query_map([id], |r| {
                Ok(Sense {
                    lang: r.get(0)?,
                    pos: json_list(r.get(1)?).unwrap_or_default(),
                    stagk: json_list(r.get(2)?),
                    stagr: json_list(r.get(3)?),
                    glosses: json_list(r.get(4)?).unwrap_or_default(),
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// The English description of a JMdict code, for codes without a label of our own.
    fn entity(&self, code: &str) -> Option<String> {
        self.db
            .query_row(
                "SELECT description FROM entity WHERE code = ?1",
                [code],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// The accent of an entry with the JMdict codes `pos_codes`. Kanjium has no accent for
    /// particles and endings; its は is the noun 葉.
    fn accent_of(
        &self,
        word: &str,
        reading: &str,
        pos_codes: &[String],
    ) -> Result<Option<Accent>, LangError> {
        let bound = !pos_codes.is_empty()
            && pos_codes
                .iter()
                .all(|p| p.starts_with("prt") || p.starts_with("aux") || p == "cop");
        if bound {
            return Ok(None);
        }
        self.accent(word, reading)
    }

    fn accent(&self, word: &str, reading: &str) -> Result<Option<Accent>, LangError> {
        let pattern: Option<String> = self
            .db
            .query_row(
                "SELECT pattern FROM accent WHERE word = ?1 AND reading = ?2
                 UNION ALL SELECT pattern FROM accent WHERE word = ?2 AND reading = ?2
                 LIMIT 1",
                params![word, reading],
                |r| r.get(0),
            )
            .optional()?;
        Ok(pattern.and_then(|p| Accent::new(reading, &p)))
    }
}
