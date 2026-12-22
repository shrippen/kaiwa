//! What the characters remember (/LF123/): the keywords of `kaiwa_core::memory`, oldest
//! first. The core decides which keywords stay; the store keeps the list it is given.

use kaiwa_core::memory::Memory;
use rusqlite::params;

use crate::{Result, Store};

impl Store {
    /// Every character's keywords, oldest first.
    pub fn memories(&self) -> Result<Vec<Memory>> {
        let mut stmt = self
            .db
            .prepare("SELECT character, keyword, reading, day, talk FROM memory ORDER BY id")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Memory {
                    character: r.get(0)?,
                    keyword: r.get(1)?,
                    reading: r.get(2)?,
                    day: kaiwa_core::Day(r.get(3)?),
                    talk: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Replaces the list: what a talk's end or a deletion left of it.
    pub fn set_memories(&self, all: &[Memory]) -> Result<()> {
        self.batch(|st| {
            st.db.execute("DELETE FROM memory", [])?;
            for m in all {
                st.db.execute(
                    "INSERT INTO memory (character, keyword, reading, day, talk)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![m.character, m.keyword, m.reading, m.day.0, m.talk],
                )?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use kaiwa_core::Day;

    use super::*;

    fn memory(keyword: &str) -> Memory {
        Memory {
            character: "田中 · Tanaka".into(),
            keyword: keyword.into(),
            reading: String::new(),
            day: Day(20_800),
            talk: "dev-1".into(),
        }
    }

    #[test]
    fn the_list_comes_back_as_it_was_given() {
        let s = Store::in_memory().unwrap();
        assert!(s.memories().unwrap().is_empty());
        let all = [memory("b"), memory("a")];
        s.set_memories(&all).unwrap();
        assert_eq!(s.memories().unwrap(), all);
        s.set_memories(&all[1..]).unwrap();
        assert_eq!(s.memories().unwrap(), all[1..]);
    }

    #[test]
    fn folding_the_journal_empties_it() {
        let s = Store::in_memory().unwrap();
        s.set_memories(&[memory("a")]).unwrap();
        s.clear_folded().unwrap();
        assert!(s.memories().unwrap().is_empty());
    }

    #[test]
    fn a_profile_from_before_the_memory_gets_its_table() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..7] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 7).unwrap();
        let s = Store::init(db).unwrap();
        assert!(s.memories().unwrap().is_empty());
        s.set_memories(&[memory("a")]).unwrap();
        assert_eq!(s.memories().unwrap().len(), 1);
    }
}
