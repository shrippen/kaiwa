//! What the tutor said a phrase means (/LF611/), per text and UI language. The backend decides
//! which phrase is asked; the store keeps the answers.

use std::collections::HashMap;

use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::{Result, Store};

/// A phrase and its meaning in one UI language (`lang` is "de" or "en").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meaning {
    pub text: String,
    pub lang: String,
    pub meaning: String,
}

impl Store {
    /// Every remembered meaning, by text and language.
    pub fn meanings(&self) -> Result<Vec<Meaning>> {
        let mut stmt = self
            .db
            .prepare("SELECT text, lang, meaning FROM meanings ORDER BY text, lang")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Meaning {
                    text: r.get(0)?,
                    lang: r.get(1)?,
                    meaning: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// The meanings in one language, by text.
    pub fn meanings_in(&self, lang: &str) -> Result<HashMap<String, String>> {
        let mut stmt = self
            .db
            .prepare("SELECT text, meaning FROM meanings WHERE lang = ?1")?;
        let rows = stmt
            .query_map([lang], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Remembers a meaning; a later one for the same text and language replaces it.
    pub fn put_meaning(&self, m: &Meaning) -> Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO meanings (text, lang, meaning) VALUES (?1, ?2, ?3)",
            params![m.text, m.lang, m.meaning],
        )?;
        Ok(())
    }

    /// Replaces the list (an import).
    pub fn set_meanings(&self, all: &[Meaning]) -> Result<()> {
        self.batch(|st| {
            st.db.execute("DELETE FROM meanings", [])?;
            all.iter().try_for_each(|m| st.put_meaning(m))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meaning(text: &str, lang: &str, meaning: &str) -> Meaning {
        Meaning {
            text: text.into(),
            lang: lang.into(),
            meaning: meaning.into(),
        }
    }

    #[test]
    fn a_meaning_is_kept_per_language_and_the_later_one_wins() {
        let s = Store::in_memory().unwrap();
        s.put_meaning(&meaning("ありがとうございます", "de", "Danke"))
            .unwrap();
        s.put_meaning(&meaning("ありがとうございます", "en", "Thank you"))
            .unwrap();
        assert_eq!(
            s.meanings_in("de").unwrap()["ありがとうございます"],
            "Danke"
        );
        assert_eq!(
            s.meanings_in("en").unwrap()["ありがとうございます"],
            "Thank you"
        );

        s.put_meaning(&meaning("ありがとうございます", "de", "Vielen Dank"))
            .unwrap();
        assert_eq!(s.meanings().unwrap().len(), 2);
        assert_eq!(
            s.meanings_in("de").unwrap()["ありがとうございます"],
            "Vielen Dank"
        );
    }

    #[test]
    fn folding_the_journal_empties_them() {
        let s = Store::in_memory().unwrap();
        s.put_meaning(&meaning("a b", "de", "x")).unwrap();
        s.clear_folded().unwrap();
        assert!(s.meanings().unwrap().is_empty());
    }

    #[test]
    fn they_survive_export_and_import() {
        let s = Store::in_memory().unwrap();
        s.put_meaning(&meaning("a b", "de", "x")).unwrap();
        let v = s.export(crate::tests::at(0, 9)).unwrap();
        assert_eq!(v["meanings"][0]["meaning"], "x");

        let t = Store::in_memory().unwrap();
        t.import(&v).unwrap();
        assert_eq!(t.meanings().unwrap(), s.meanings().unwrap());
    }

    #[test]
    fn a_profile_from_before_the_meanings_gets_its_table() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..8] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 8).unwrap();
        let s = Store::init(db).unwrap();
        assert!(s.meanings().unwrap().is_empty());
        s.put_meaning(&meaning("a b", "de", "x")).unwrap();
        assert_eq!(s.meanings().unwrap().len(), 1);
    }

    /// A journal's start of format 5 (no `meanings`) must still fold: migration 9 rewrites it.
    #[test]
    fn a_stored_journal_start_from_before_the_meanings_still_loads() {
        let mut state = Store::in_memory()
            .unwrap()
            .export(crate::tests::at(0, 9))
            .unwrap();
        let o = state.as_object_mut().unwrap();
        for k in ["meanings", "events", "exported_at"] {
            o.remove(k);
        }
        o.insert("schema".into(), "kaiwa-export/5".into());
        let body = serde_json::json!({ "kind": "base", "state": state });

        let db = rusqlite::Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..8] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 8).unwrap();
        db.execute(
            "INSERT INTO events (id, device, seq, at, offset_min, body)
             VALUES ('d-1', 'd', 1, 0, 0, ?1)",
            [body.to_string()],
        )
        .unwrap();

        let s = Store::init(db).unwrap();
        let base = &s.events_json().unwrap()[0]["body"]["state"];
        assert_eq!(base["schema"], crate::EXPORT_SCHEMA);
        assert_eq!(base["meanings"], serde_json::json!([]));
        Store::in_memory().unwrap().load_state(base).unwrap();
    }
}
