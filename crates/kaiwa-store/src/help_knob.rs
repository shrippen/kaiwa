//! Brings what older versions stored to today's form.
//!
//! Migration 10: help is no longer offered after a silence (/LF114/, owner 23.12.2026), so the
//! knob that set when leaves every stored JSON text. The journals other devices left in the
//! place to sync with get this and what migrations 8, 9 and 11 do ([`upgrade_events`]).

use rusqlite::{Connection, params};
use serde_json::Value;

use crate::migrations::rename_in;
use crate::{EXPORT_SCHEMA, Result};

/// The knob's name in stored texts.
const KNOB: &str = "help";

/// Where a difficulty or one of its changes is stored: the learning state, the talks with
/// what their end changed, and the journal.
const PLACES: [(&str, &str); 4] = [
    ("learning", "value"),
    ("sessions", "state"),
    ("sessions", "recording"),
    ("events", "body"),
];

/// Takes the knob out of the profile. A text without it stays as it is, byte by byte.
pub(super) fn drop_help_knob(db: &Connection) -> Result<()> {
    for (table, col) in PLACES {
        let rows: Vec<(rusqlite::types::Value, String)> = db
            .prepare(&format!(
                "SELECT id, {col} FROM {table} WHERE {col} IS NOT NULL"
            ))?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, text) in rows {
            let old: Value = serde_json::from_str(&text)?;
            let mut new = old.clone();
            strip(&mut new);
            if new == old {
                continue;
            }

            db.execute(
                &format!("UPDATE {table} SET {col} = ?1 WHERE id = ?2"),
                params![new.to_string(), id],
            )?;
        }
    }
    Ok(())
}

/// Lists a journal's start lacks if it was begun before migrations 8 and 9.
const LATER_LISTS: [&str; 2] = ["memory", "meanings"];

/// Brings the events of another device's journal to today's form, as migrations 8 to 11 do
/// with the profile's own.
pub fn upgrade_events(events: &mut [Value]) {
    for e in events {
        strip(e);
        rename_in(e);
        if e["body"]["kind"] == "base" {
            let state = &mut e["body"]["state"];
            state["schema"] = EXPORT_SCHEMA.into();
            for list in LATER_LISTS {
                if state[list].is_null() {
                    state[list] = Value::Array(Vec::new());
                }
            }
        }
    }
}

/// Removes the knob at any depth: its step (`"steps": {"help": 1}`), its changes in a list,
/// and a single change (`"change": {"knob": "help"}` becomes `null`).
fn strip(v: &mut Value) {
    match v {
        Value::Array(all) => {
            all.retain(|x| !is_change(x));
            all.iter_mut().for_each(strip);
        }
        Value::Object(fields) => {
            if let Some(Value::Object(steps)) = fields.get_mut("steps") {
                steps.remove(KNOB);
            }

            for x in fields.values_mut() {
                if is_change(x) {
                    *x = Value::Null;
                    continue;
                }
                strip(x);
            }
        }
        _ => {}
    }
}

fn is_change(v: &Value) -> bool {
    v["knob"] == KNOB
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Learning, Store};

    /// The migrations before this one.
    const BEFORE: usize = 9;

    fn old_profile() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        for sql in &crate::MIGRATIONS[..BEFORE] {
            db.execute_batch(sql).unwrap();
        }
        db.pragma_update(None, "user_version", BEFORE as i64)
            .unwrap();
        db
    }

    /// Today's learning state with the knob as it was stored before.
    fn old_learning() -> Value {
        let mut l = serde_json::to_value(Learning::default()).unwrap();
        l["regulator"]["difficulty"]["steps"][KNOB] = json!(1);
        l["regulator"]["changes"] = json!([
            [{ "knob": KNOB, "from": 0, "to": 1, "by_learner": false }],
            [{ "knob": "speed", "from": 0, "to": 1, "by_learner": true }],
        ]);
        l
    }

    #[test]
    fn a_learning_state_with_the_knob_still_loads() {
        let db = old_profile();
        db.execute(
            "INSERT INTO learning (id, value) VALUES (1, ?1)",
            [old_learning().to_string()],
        )
        .unwrap();

        let l = Store::init(db).unwrap().learning().unwrap();

        assert_eq!(
            l.regulator.difficulty,
            Learning::default().regulator.difficulty
        );
        // One entry per talk stays, also for the talk that had moved the knob.
        assert_eq!(l.regulator.changes.len(), 2);
        assert!(l.regulator.changes[0].is_empty());
        assert_eq!(l.regulator.changes[1].len(), 1);
    }

    #[test]
    fn a_journal_start_with_the_knob_still_loads() {
        let mut state = Store::in_memory()
            .unwrap()
            .export(crate::tests::at(0, 9))
            .unwrap();
        let o = state.as_object_mut().unwrap();
        o.remove("events");
        o.remove("exported_at");
        o.insert("schema".into(), "kaiwa-export/6".into());
        o.insert("learning".into(), old_learning());
        let db = old_profile();
        db.execute(
            "INSERT INTO events (id, device, seq, at, offset_min, body)
             VALUES ('d-1', 'd', 1, 0, 0, ?1)",
            [json!({ "kind": "base", "state": state }).to_string()],
        )
        .unwrap();

        let s = Store::init(db).unwrap();

        let base = &s.events_json().unwrap()[0]["body"]["state"];
        assert_eq!(base["schema"], EXPORT_SCHEMA);
        Store::in_memory().unwrap().load_state(base).unwrap();
    }

    /// Each stored place of a talk: its state, what its end changed, its events.
    #[test]
    fn stored_talks_lose_the_knob() {
        let db = old_profile();
        let state = json!({ "difficulty": { "steps": { "help": 2, "speed": 1 } } });
        let recording = json!({ "learning": old_learning() });
        let event = json!({ "kind": "talk_begun", "state": state });
        db.execute(
            "INSERT INTO sessions (id, scenario, started, offset_min, state, recording)
             VALUES ('d-1', 's', 0, 0, ?1, ?2), ('d-2', 's', 0, 0, '{}', NULL)",
            [state.to_string(), recording.to_string()],
        )
        .unwrap();
        db.execute(
            "INSERT INTO events (id, device, seq, at, offset_min, body)
             VALUES ('d-1', 'd', 1, 0, 0, ?1)",
            [event.to_string()],
        )
        .unwrap();

        let s = Store::init(db).unwrap();

        for (table, col) in PLACES {
            let left: i64 =
                s.db.query_row(
                    &format!("SELECT count(*) FROM {table} WHERE instr({col}, '\"help\"')"),
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(left, 0, "{table}.{col}");
        }
    }

    #[test]
    fn the_knob_leaves_a_talk_and_what_its_end_changed() {
        let mut v = json!({
            "difficulty": { "steps": { "help": 2, "speed": 1 } },
            "live": { "eased": { "steps": { "help": 0 } } },
            "change": { "knob": "help", "from": 1, "to": 2, "by_learner": false },
            "messages": [{ "text": "help" }],
            "help_level": 2,
        });

        strip(&mut v);

        assert_eq!(
            v,
            json!({
                "difficulty": { "steps": { "speed": 1 } },
                "live": { "eased": { "steps": {} } },
                "change": null,
                "messages": [{ "text": "help" }],
                "help_level": 2,
            })
        );
    }

    /// A journal begun before the figures remembered anything has no such lists.
    #[test]
    fn a_start_from_before_the_memories_is_taken() {
        let store = Store::in_memory().unwrap();
        let now = kaiwa_core::clock::Moment::new(0, 0);
        let mut state = store.export(now).unwrap();
        for list in ["memory", "meanings"] {
            state.as_object_mut().unwrap().remove(list);
        }
        let mut events = [json!({ "body": { "kind": "base", "state": state } })];

        upgrade_events(&mut events);

        let joining = Store::in_memory().unwrap();
        joining.load_state(&events[0]["body"]["state"]).unwrap();
    }
}
