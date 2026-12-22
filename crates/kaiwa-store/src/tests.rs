use std::sync::Arc;

use kaiwa_ai::ChatProvider;
use kaiwa_ai::mock::MockProvider;
use kaiwa_core::Scenario;
use kaiwa_core::session::Input;

use super::*;

pub(crate) fn scenario() -> Scenario {
    Scenario::from_json(include_str!(
        "../../../data/scenarios/n5-02-jikoshoukai.json"
    ))
    .unwrap()
}

pub(crate) fn curriculum() -> Curriculum {
    Curriculum::from_json(include_str!("../../../data/curriculum/n5.json")).unwrap()
}

pub(crate) fn provider() -> Arc<dyn ChatProvider> {
    Arc::new(
        MockProvider::from_json(include_str!("../../../qa/fixtures/n5-02-jikoshoukai.json"))
            .unwrap()
            .with_fallback("すみません、もう一度お願いします。"),
    )
}

pub(crate) fn at(day: i64, hour: i64) -> Moment {
    Day::from_ymd(2026, 10, 5)
        .plus(day)
        .start(120)
        .plus_secs(hour * 3600)
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kaiwa-store-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("test.kaiwa")
}

/// Thirty-four words met on day 0, the first answered on `last`.
pub(crate) fn words_before_a_break(store: &Store, last: Moment) {
    for n in 0..34 {
        let item = Item::new(
            format!("ことば{n}"),
            srs::ItemKind::Word,
            srs::Source::NewWord,
            at(0, 9),
        );
        store.put_item(&item).unwrap();
    }
    store.review("ことば0", Grade::Again, last).unwrap();
}

pub(crate) fn schema_version(s: &Store) -> usize {
    let v: i64 =
        s.db.pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
    v as usize
}

#[test]
fn a_new_profile_has_defaults_and_the_schema() {
    let s = Store::in_memory().unwrap();
    assert_eq!(schema_version(&s), MIGRATIONS.len());
    let p = s.profile().unwrap();
    assert_eq!(p.daily_goal, DailyGoal::Minutes(5));
    assert_eq!(p.feedback, Amount::Little);
    assert_eq!(p.keep_recordings_days, None, "no recordings without opt-in");
    assert!(p.mora_hints, "mora hints are on by default (L-01)");
    let mut p = p;
    p.name = "Mara".into();
    p.gamification = false;
    s.set_profile(&p).unwrap();
    assert_eq!(s.profile().unwrap(), p);
}

#[test]
fn a_new_profile_starts_in_kante_and_a_stored_style_stays() {
    let s = Store::in_memory().unwrap();
    assert_eq!(s.profile().unwrap().style, STYLE_KANTE);

    let system = s.update_profile(|p| p.style = 0).unwrap();
    assert_eq!(s.profile().unwrap(), system);
    assert_eq!(s.profile().unwrap().style, 0);

    let mut stored = serde_json::to_value(Profile::default()).unwrap();
    stored["style"] = 2.into();
    let p: Profile = serde_json::from_value(stored).unwrap();
    assert_eq!(p.style, 2);
}

#[test]
fn a_profile_from_before_the_mora_hints_reads() {
    let mut old = serde_json::to_value(Profile::default()).unwrap();
    old.as_object_mut().unwrap().remove("mora_hints");
    let p: Profile = serde_json::from_value(old).unwrap();
    assert!(p.mora_hints);
}

#[test]
fn a_placement_sets_the_feedback_until_the_learner_chose() {
    let n4 = || kaiwa_core::LearnerModel::placed(&[(kaiwa_core::learner::Skill::Speaking, "n4")]);
    let n3 = || kaiwa_core::LearnerModel::placed(&[(kaiwa_core::learner::Skill::Speaking, "n3")]);

    // Not chosen: the level sets it, again on a new placement.
    let s = Store::in_memory().unwrap();
    s.set_placement(n4()).unwrap();
    let p = s.profile().unwrap();
    assert_eq!(p.feedback, Amount::Normal);
    assert_eq!(p.feedback_source, FeedbackSource::Level);
    s.set_placement(n3()).unwrap();
    assert_eq!(s.profile().unwrap().feedback, Amount::Much);

    // Chosen: it stays, even when the choice is the old default.
    let s = Store::in_memory().unwrap();
    s.set_feedback(Amount::Little).unwrap();
    assert_eq!(s.profile().unwrap().feedback_source, FeedbackSource::Chosen);
    s.set_placement(n4()).unwrap();
    assert_eq!(s.profile().unwrap().feedback, Amount::Little);
}

/// A profile row as an older version wrote it: no `feedback_source`.
fn old_profile(amount: &str, placed: bool) -> serde_json::Value {
    let mut old = serde_json::to_value(Profile::default()).unwrap();
    let o = old.as_object_mut().unwrap();
    o.remove("feedback_source");
    o.insert("feedback".into(), amount.into());
    o.insert("placed".into(), placed.into());
    old
}

/// A profile file of schema 5 holding `profile`, opened now: migration 6 runs.
fn before_6(profile: &serde_json::Value) -> Store {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    for sql in &crate::MIGRATIONS[..5] {
        db.execute_batch(sql).unwrap();
    }
    db.pragma_update(None, "user_version", 5).unwrap();
    db.execute(
        "INSERT INTO settings (key, value) VALUES ('profile', ?1)",
        [profile.to_string()],
    )
    .unwrap();
    Store::init(db).unwrap()
}

fn with_row(profile: &serde_json::Value, speaking: &str) -> Store {
    let s = before_6(profile);
    let mut l = s.learning().unwrap();
    l.model = kaiwa_core::LearnerModel::placed(&[(kaiwa_core::learner::Skill::Speaking, speaking)]);
    s.set_learning(&l).unwrap();
    s
}

#[test]
fn migration_6_sets_the_feedback_source() {
    // A pick is a pick.
    for amount in ["normal", "much"] {
        let p = with_row(&old_profile(amount, true), "n3")
            .profile()
            .unwrap();
        assert_eq!(p.feedback_source, FeedbackSource::Chosen, "{amount}");
    }
    // The old default after a placement or a skip: no telling them apart, so the default.
    let p = with_row(&old_profile("little", true), "n3")
        .profile()
        .unwrap();
    assert_eq!(
        (p.feedback, p.feedback_source),
        (Amount::Little, FeedbackSource::Default)
    );
    // The old default without a placement: nobody set it.
    let p = with_row(&old_profile("little", false), "n3")
        .profile()
        .unwrap();
    assert_eq!(
        (p.feedback, p.feedback_source),
        (Amount::Little, FeedbackSource::Default)
    );
}

#[test]
fn migration_6_keeps_a_feedback_source_already_set() {
    let mut row = old_profile("normal", true);
    row["feedback_source"] = "level".into();
    let p = before_6(&row).profile().unwrap();
    assert_eq!(p.feedback_source, FeedbackSource::Level);
}

#[test]
fn an_old_skipped_placement_is_not_a_placement() {
    // Skipping sets `placed` only.
    let p = before_6(&old_profile("little", true)).profile().unwrap();
    assert_eq!(
        (p.feedback, p.feedback_source),
        (Amount::Little, FeedbackSource::Default)
    );

    // Skipped, then talked: every talk moves the speaking level off the start.
    let p = with_row(&old_profile("little", true), "n4")
        .profile()
        .unwrap();
    assert_eq!(
        (p.feedback, p.feedback_source),
        (Amount::Little, FeedbackSource::Default)
    );
}

#[test]
fn a_skipped_placement_leaves_the_feedback_default() {
    let s = Store::in_memory().unwrap();
    s.update_profile(|p| p.placed = true).unwrap();
    let p = s.profile().unwrap();
    assert_eq!(
        (p.feedback, p.feedback_source),
        (Amount::Little, FeedbackSource::Default)
    );
}

#[test]
fn an_interrupted_session_continues_where_it_stopped() {
    let path = temp("resume");
    {
        let store = Store::open(&path).unwrap();
        let mut session = Session::new(scenario(), provider(), Amount::Little, Lang::De);
        let id = store.begin_local(&session.snapshot(), at(0, 9)).unwrap();
        assert!(store.open_session().unwrap().is_none(), "nothing said yet");
        session
            .turn("マラです。よろしくおねがいします。", Input::Spoken)
            .unwrap();
        store.save_session(&id, &session.snapshot()).unwrap();
        // The plasmoid closes here.
    }
    let store = Store::open(&path).unwrap();
    let open = store.open_session().unwrap().unwrap();
    let state = store.session_state(&open.id).unwrap();
    let session = Session::restore(scenario(), provider(), state);
    assert_eq!(
        session.current_goal().unwrap().id,
        "origin",
        "not from the start"
    );
    delete_profile(&path).unwrap();
    std::fs::remove_dir(path.parent().unwrap()).unwrap();
}

#[test]
fn export_and_import_carry_everything() {
    let a = Store::in_memory().unwrap();
    let p = Profile {
        name: "Lena".into(),
        ..Default::default()
    };
    a.set_profile(&p).unwrap();
    let mut session = Session::new(scenario(), provider(), Amount::Little, Lang::De);
    let id = a.begin_local(&session.snapshot(), at(0, 9)).unwrap();
    session.turn("コーヒーを好きです。", Input::Spoken).unwrap();
    a.record(
        &id,
        &session,
        at(0, 9),
        at(0, 9).plus_secs(300),
        Some(&curriculum()),
    )
    .unwrap();
    a.add_pause(Pause {
        from: at(3, 0).day(),
        to: at(5, 0).day(),
    })
    .unwrap();
    a.add_dispute(&Dispute {
        at: at(0, 9),
        scenario: "n5-02-jikoshoukai".into(),
        learner: "コーヒーを好きです。".into(),
        original: "コーヒーを".into(),
        better: "コーヒーが".into(),
        explanation: "…".into(),
    })
    .unwrap();
    a.set_memories(&[kaiwa_core::memory::Memory {
        character: "田中 · Tanaka".into(),
        keyword: "コーヒー".into(),
        reading: "こーひー".into(),
        day: at(0, 9).day(),
        talk: "dev-1".into(),
    }])
    .unwrap();
    let json = a.export(at(1, 9)).unwrap();
    assert_eq!(json["memory"][0]["keyword"], "コーヒー");
    assert_eq!(json["schema"], EXPORT_SCHEMA);
    let text = serde_json::to_string(&json).unwrap();
    let b = Store::in_memory().unwrap();
    b.import(&serde_json::from_str(&text).unwrap()).unwrap();
    assert_eq!(b.export(at(1, 9)).unwrap(), json);
    assert_eq!(b.memories().unwrap(), a.memories().unwrap());
    assert!(matches!(b.import(&json), Err(StoreError::NotEmpty)));
    let mut wrong = json.clone();
    wrong["schema"] = "other/1".into();
    assert!(matches!(
        Store::in_memory().unwrap().import(&wrong),
        Err(StoreError::WrongFormat(_))
    ));
}

#[test]
fn import_keeps_that_the_learner_reviewed() {
    let a = Store::in_memory().unwrap();
    let mut session = Session::new(scenario(), provider(), Amount::Little, Lang::De);
    let id = a.begin_local(&session.snapshot(), at(0, 9)).unwrap();
    session.turn("コーヒーを好きです。", Input::Spoken).unwrap();
    a.record(&id, &session, at(0, 9), at(0, 9).plus_secs(300), None)
        .unwrap();
    words_before_a_break(&a, at(1, 9));
    for day in 2..=9 {
        a.review("ことば0", Grade::Good, at(day, 9)).unwrap();
    }

    // Reviewing daily is no break: the import must not start a refresher.
    let b = Store::in_memory().unwrap();
    b.import(&a.export(at(9, 10)).unwrap()).unwrap();
    assert_eq!(b.last_practice().unwrap(), a.last_practice().unwrap());
    assert!(!b.today(at(9, 11)).unwrap().refresher);
}

#[test]
fn import_rejects_a_file_missing_an_array() {
    let a = Store::in_memory().unwrap();
    // A profile unlike the default, so a profile left behind by the import would show.
    let mut p = a.profile().unwrap();
    p.name = "Lena".into();
    a.set_profile(&p).unwrap();
    words_before_a_break(&a, at(1, 9));
    let json = a.export(at(2, 9)).unwrap();

    for key in ["sessions", "items", "days", "pauses", "disputes", "memory"] {
        let mut part = json.clone();
        part.as_object_mut().unwrap().remove(key);
        let b = Store::in_memory().unwrap();
        assert!(b.import(&part).is_err(), "{key} missing was accepted");
        // Rolled back: nothing of the file stays.
        assert!(b.items().unwrap().is_empty(), "{key}: items stayed");
        assert_eq!(b.profile().unwrap(), Profile::default(), "{key}: profile");
        assert_eq!(b.last_practice().unwrap(), None, "{key}: practice");
    }
}

#[test]
fn deleting_a_profile_leaves_no_file() {
    let path = temp("delete");
    {
        let s = Store::open(&path).unwrap();
        s.set_profile(&Profile::default()).unwrap();
    }
    let dir = path.parent().unwrap().to_path_buf();
    assert_eq!(profiles_in(&dir), vec![path.clone()]);
    delete_profile(&path).unwrap();
    assert!(
        std::fs::read_dir(&dir).unwrap().next().is_none(),
        "no database, no side files"
    );
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn migration_2_moves_old_unit_ids_to_path_order() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(super::MIGRATIONS[0]).unwrap();
    db.pragma_update(None, "user_version", 1).unwrap();
    db.execute(
        "INSERT INTO learning VALUES (1, ?1)",
        [r#"{"course":{"scenarios_done":["n5-13-jugyou","n5-03-konbini"],"skipped_units":["n5-12"],"reviews":{"n4-11":[3,2]}}}"#],
    )
    .unwrap();
    db.execute(
        "INSERT INTO sessions (scenario, started, offset_min, state) VALUES ('n5-16-onsen', 0, 0, '{\"scenario\":\"n5-16-onsen\"}')",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO items VALUES ('駅', 0, '{\"text\":\"駅\",\"unit\":\"n5-10\"}')",
        [],
    )
    .unwrap();
    let store = Store::init(db).unwrap();
    assert_eq!(schema_version(&store), super::MIGRATIONS.len());
    let l: String = store
        .db
        .query_row("SELECT value FROM learning", [], |r| r.get(0))
        .unwrap();
    assert!(
        l.contains("\"n5-03-jugyou\"") && l.contains("\"n5-04-konbini\""),
        "{l}"
    );
    assert!(l.contains("\"n5-16\"") && l.contains("\"n4-13\""), "{l}");
    let (sc, state): (String, String) = store
        .db
        .query_row("SELECT scenario, state FROM sessions", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(sc, "n5-08-onsen");
    assert!(state.contains("n5-08-onsen"));
    let item: String = store
        .db
        .query_row("SELECT value FROM items", [], |r| r.get(0))
        .unwrap();
    assert!(item.contains("\"n5-13\""), "{item}");
    assert_eq!(
        super::migrations::renamed("2026-10-13 n5-131 an5-13"),
        "2026-10-13 n5-131 an5-13"
    );
}

#[test]
fn migration_3_names_the_tutor_by_its_preset() {
    let stored = |provider: &str, base: &str| {
        let mut v = serde_json::to_value(Profile::default()).unwrap();
        v["name"] = "Mara".into();
        v["tutor"] =
            serde_json::json!({ "provider": provider, "model": "qwen3:14b", "base_url": base });
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(super::MIGRATIONS[0]).unwrap();
        db.pragma_update(None, "user_version", 2).unwrap();
        db.execute(
            "INSERT INTO settings VALUES ('profile', ?1)",
            [v.to_string()],
        )
        .unwrap();
        Store::init(db).unwrap().profile().unwrap()
    };
    for (provider, base, after) in [
        ("openai", "", "ollama"),
        ("openai", "http://gpu.lan:8080/v1", "custom"),
        ("anthropic", "", "anthropic"),
    ] {
        let p = stored(provider, base);
        assert_eq!(p.tutor.provider, after);
        assert_eq!(p.tutor.model, "qwen3:14b");
        assert_eq!(p.tutor.base_url, base);
        assert_eq!(p.name, "Mara");
    }
}

#[test]
fn an_export_of_an_older_format_is_refused() {
    let mut old = Store::in_memory().unwrap().export(at(1, 9)).unwrap();
    for n in 0..5 {
        old["schema"] = format!("kaiwa-export/{n}").into();
        assert!(
            Store::in_memory().unwrap().import(&old).is_err(),
            "kaiwa-export/{n}"
        );
    }
}

#[test]
fn a_new_placement_keeps_the_history() {
    use kaiwa_core::learner::{ErrorStat, Skill};
    let store = Store::in_memory().unwrap();

    // Mistakes, the learner's own corrections and pronunciation from talks so far.
    let mut l = store.learning().unwrap();
    l.model.errors.insert(
        "particle".into(),
        ErrorStat {
            corrected: 7,
            rate: 0.4,
        },
    );
    l.model.corrections_by_learner = 3;
    l.model.set(Skill::Pronunciation, 3.5);
    store.set_learning(&l).unwrap();

    // Placing again sets the levels it measured, nothing else (/LF200/, /LF202/).
    let placed = kaiwa_core::LearnerModel::placed(&[(Skill::Speaking, "n4")]);
    store.set_placement(placed.clone()).unwrap();
    let m = store.learning().unwrap().model;
    assert_eq!(m.level(Skill::Speaking), placed.level(Skill::Speaking));
    assert_eq!(m.errors["particle"].corrected, 7);
    assert_eq!(m.corrections_by_learner, 3);
    assert_eq!(m.level(Skill::Pronunciation), 3.5);
}

/// A profile row that does not parse (a bad import, a hand edit).
fn break_profile(s: &Store) {
    s.db.execute(
        "INSERT INTO settings (key, value) VALUES ('profile', '{\"gamification\": 3}')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .unwrap();
}

fn profile_row(s: &Store) -> String {
    s.db.query_row(
        "SELECT value FROM settings WHERE key = 'profile'",
        [],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn an_unreadable_profile_is_not_written_over() {
    let s = Store::in_memory().unwrap();
    break_profile(&s);
    let before = profile_row(&s);

    let r = s.update_profile(|p| p.name = "Mara".into());

    assert!(r.is_err(), "the read error comes back");
    assert_eq!(profile_row(&s), before, "the row stays as it was");
}

#[test]
fn update_profile_changes_a_readable_profile() {
    let s = Store::in_memory().unwrap();
    s.update_profile(|p| p.name = "Mara".into()).unwrap();
    assert_eq!(s.profile().unwrap().name, "Mara");
}

#[test]
fn a_failing_review_leaves_nothing_behind() {
    let s = Store::in_memory().unwrap();
    let text = "コーヒーが好きです";
    let item = Item::new(text, srs::ItemKind::Word, srs::Source::NewWord, at(0, 9));
    s.put_item(&item).unwrap();
    // The profile is read last: the writes before it must not stay.
    break_profile(&s);

    let r = s.review(text, Grade::Good, at(1, 9));

    assert!(r.is_err());
    assert_eq!(s.item(text).unwrap().unwrap(), item, "item unchanged");
    assert!(s.state_value::<Moment>("reviewed").unwrap().is_none());
}

#[test]
fn only_the_default_profiles_dir_has_keyring_homes() {
    // KAIWA_DATA set: no directory has keyring homes (their ids would collide with the real ones).
    assert_eq!(keyring_dir_for(true), None);
    assert_eq!(keyring_dir_for(false), Some(profiles_dir()));
}

#[test]
fn export_carries_the_costs_per_month() {
    let a = Store::in_memory().unwrap();
    a.set_state_value("cost.2026-10", &month(12.5, 3)).unwrap();
    a.set_state_value("cost.2026-11", &month(60.0, 8)).unwrap();
    a.set_state_value("reviewed", &at(0, 9)).unwrap();
    let json = a.export(at(1, 9)).unwrap();
    assert_eq!(json["costs"]["2026-11"]["cents"], 60.0);
    assert!(json["costs"].get("reviewed").is_none(), "only the costs");

    let b = Store::in_memory().unwrap();
    b.import(&json).unwrap();
    assert_eq!(b.export(at(1, 9)).unwrap()["costs"], json["costs"]);
}

#[test]
fn an_export_without_costs_is_refused() {
    // The costs are required, like the arrays.
    let a = Store::in_memory().unwrap();
    let mut cut = a.export(at(1, 9)).unwrap();
    cut.as_object_mut().unwrap().remove("costs");
    assert!(Store::in_memory().unwrap().import(&cut).is_err());
}

fn month(cents: f64, calls: u32) -> serde_json::Value {
    serde_json::json!({ "cents": cents, "calls": calls, "unknown_calls": 1, "sessions": 2, "paid": false })
}

#[test]
fn import_rejects_costs_that_are_no_months() {
    let a = Store::in_memory().unwrap();
    let json = a.export(at(1, 9)).unwrap();
    let bad = [
        ("2026-10", serde_json::json!({ "cents": 60.0 })),
        ("2026-1", month(1.0, 1)),
        ("x", month(1.0, 1)),
        ("2026-13", month(1.0, 1)),
    ];
    for (key, value) in bad {
        let mut part = json.clone();
        part["costs"] = serde_json::json!({ key: value });
        let b = Store::in_memory().unwrap();
        assert!(
            matches!(b.import(&part), Err(StoreError::WrongFormat(_))),
            "{key} was accepted"
        );
        assert!(b.state_values(COST_STATE_PREFIX).unwrap().is_empty());
    }
}

#[test]
fn import_adds_to_the_costs_already_booked() {
    let a = Store::in_memory().unwrap();
    a.set_state_value("cost.2026-11", &month(60.0, 8)).unwrap();
    let json = a.export(at(1, 9)).unwrap();

    // A placement with a cloud tutor booked costs before the import.
    let b = Store::in_memory().unwrap();
    b.set_state_value("cost.2026-11", &month(5.0, 2)).unwrap();
    b.import(&json).unwrap();
    let sum: serde_json::Value = b.state_value("cost.2026-11").unwrap().unwrap();
    assert_eq!(sum["cents"], 65.0);
    assert_eq!(sum["calls"], 10);
    assert_eq!(sum["unknown_calls"], 2);
    assert_eq!(sum["sessions"], 4);
}

#[test]
fn a_second_import_is_refused() {
    let a = Store::in_memory().unwrap();
    a.set_state_value("cost.2026-11", &month(60.0, 8)).unwrap();
    let json = a.export(at(1, 9)).unwrap();

    // The file has no sessions or items, so only a marker tells the profile took an import.
    let b = Store::in_memory().unwrap();
    b.import(&json).unwrap();
    assert!(matches!(b.import(&json), Err(StoreError::NotEmpty)));
    let sum: serde_json::Value = b.state_value("cost.2026-11").unwrap().unwrap();
    assert_eq!(sum["cents"], 60.0, "counted once");
}

/// Every kind of event the journal writes is one the export's schema knows.
#[test]
fn the_export_schema_lists_every_event_kind() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/export.schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let listed = &schema["properties"]["events"]["items"]["properties"]["body"]["properties"];
    let listed: Vec<&str> = listed["kind"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    // serde names all kinds when it rejects one: "unknown variant `?`, expected one of `a`, …".
    let error = serde_json::from_str::<kaiwa_core::Event>(r#"{"kind":"?"}"#)
        .unwrap_err()
        .to_string();
    let (_, expected) = error.split_once("expected one of").unwrap();
    let missing: Vec<&str> = expected
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|kind| !listed.contains(kind))
        .collect();
    assert!(missing.is_empty(), "not in the schema: {missing:?}");
}

/// A profile and a journal start of format 6 (no face look) get the pixel portrait.
#[test]
fn migration_10_adds_the_face_look() {
    let mut state = Store::in_memory().unwrap().export(at(0, 9)).unwrap();
    let mut profile = state["profile"].clone();
    profile.as_object_mut().unwrap().remove("face_look");
    let o = state.as_object_mut().unwrap();
    for k in ["events", "exported_at"] {
        o.remove(k);
    }
    o.insert("schema".into(), "kaiwa-export/6".into());
    o.insert("profile".into(), profile.clone());
    let body = serde_json::json!({ "kind": "base", "state": state });

    let db = rusqlite::Connection::open_in_memory().unwrap();
    for sql in &crate::MIGRATIONS[..9] {
        db.execute_batch(sql).unwrap();
    }
    db.pragma_update(None, "user_version", 9).unwrap();
    db.execute(
        "INSERT INTO settings (key, value) VALUES ('profile', ?1)",
        [profile.to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO events (id, device, seq, at, offset_min, body)
         VALUES ('d-1', 'd', 1, 0, 0, ?1)",
        [body.to_string()],
    )
    .unwrap();

    let s = Store::init(db).unwrap();
    assert_eq!(s.profile().unwrap().face_look, crate::FaceLook::Pixel);
    let exported = s.export(at(1, 9)).unwrap();
    assert_eq!(exported["profile"]["face_look"], "pixel");
    let base = &exported["events"][0]["body"]["state"];
    assert_eq!(base["schema"], EXPORT_SCHEMA);
    assert_eq!(base["profile"]["face_look"], "pixel");
}
