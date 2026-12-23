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

    /// A journal's start written before the memory has no `memory`; folding it must still
    /// load. Migration 8 rewrites it, so the reader needs no second format.
    #[test]
    fn a_stored_journal_start_from_before_the_memory_still_loads() {
        let mut state = Store::in_memory()
            .unwrap()
            .export(crate::tests::at(0, 9))
            .unwrap();
        let o = state.as_object_mut().unwrap();
        for k in ["memory", "events", "exported_at"] {
            o.remove(k);
        }
        o.insert("schema".into(), "kaiwa-export/4".into());
        let body = serde_json::json!({ "kind": "base", "state": state });

        let db = rusqlite::Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..7] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 7).unwrap();
        db.execute(
            "INSERT INTO events (id, device, seq, at, offset_min, body)
             VALUES ('d-1', 'd', 1, 0, 0, ?1)",
            [body.to_string()],
        )
        .unwrap();

        let s = Store::init(db).unwrap();
        let events = s.events_json().unwrap();
        assert_eq!(events[0]["body"]["state"]["schema"], crate::EXPORT_SCHEMA);
        let base = &events[0]["body"]["state"];
        assert_eq!(base["memory"], serde_json::json!([]));
        Store::in_memory().unwrap().load_state(base).unwrap();
    }

    /// A figure called by its job before migration 11 keeps what it remembers, and what the
    /// learner deleted stays deleted when the journal is folded.
    #[test]
    fn what_a_figure_remembers_moves_to_its_new_name() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..10] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", 10).unwrap();
        for (i, character) in ["店員 · Kellner", "店員 · Kellnerin", "田中 · Tanaka"]
            .iter()
            .enumerate()
        {
            db.execute(
                "INSERT INTO memory (character, keyword, reading, day, talk)
                 VALUES (?1, 'x', '', 1, 't')",
                [character],
            )
            .unwrap();
            let body = serde_json::json!({ "kind": "forgot", "character": character });
            db.execute(
                "INSERT INTO events (id, device, seq, at, offset_min, body)
                 VALUES (?1, 'd', ?2, 0, 0, ?3)",
                rusqlite::params![format!("d-{i}"), i as i64, body.to_string()],
            )
            .unwrap();
        }

        let s = Store::init(db).unwrap();

        let want = ["西村 · Nishimura", "吉田 · Yoshida", "田中 · Tanaka"];
        let kept: Vec<String> = s
            .memories()
            .unwrap()
            .into_iter()
            .map(|m| m.character)
            .collect();
        assert_eq!(kept, want);
        let events = s.events_json().unwrap();
        for (event, name) in events.iter().zip(want) {
            assert_eq!(event["body"]["character"], name);
        }
    }

    #[test]
    fn another_devices_journal_gets_the_new_names() {
        let mut events = [
            serde_json::json!({ "body": { "kind": "forgot", "character": "店員 · Kasse" } }),
            serde_json::json!({ "body": { "kind": "base", "state": { "memory": [{ "character": "店員 · Kellnerin" }] } } }),
        ];
        crate::upgrade_events(&mut events);
        assert_eq!(events[0]["body"]["character"], "原田 · Harada");
        assert_eq!(
            events[1]["body"]["state"]["memory"][0]["character"],
            "吉田 · Yoshida"
        );
    }
}
