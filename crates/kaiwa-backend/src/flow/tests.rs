use super::*;
use crate::TempBackend;
use kaiwa_store::StoreError;

const SCENARIO: &str = "n5-02-jikoshoukai";

/// 23:00 on some day, UTC: two hours on it is the next day.
fn evening() -> Moment {
    Moment::new(1_791_100_000 - 1_791_100_000 % 86_400 + 23 * 3600, 0)
}

fn open(b: &Backend, scenario: &str, now: Moment, length: Length) -> Talk {
    let opened = Talk::begin(b, scenario, now, length).unwrap();
    assert!(opened.failed.is_empty(), "{:?}", opened.failed);
    opened.talk
}

fn backend(name: &str) -> TempBackend {
    TempBackend::new(name, true).unwrap()
}

/// Says the goals' example lines until the talk is done.
fn finish(b: &Backend, t: &mut Talk, now: Moment) -> Option<Recorded> {
    let goals = t.session().goals().to_vec();
    let mut recorded = None;
    for g in &goals {
        let turned = say(b, t, &g.help.example, now);
        assert!(turned.failed.is_empty(), "{:?}", turned.failed);
        recorded = turned.recorded.or(recorded);
    }
    assert!(t.session().done());
    recorded
}

fn say(b: &Backend, t: &mut Talk, text: &str, now: Moment) -> Turned {
    t.say(b, text, Input::Spoken, now)
        .unwrap()
        .expect("may say")
}

/// /LF124/: the goals a turn met are handed out once, in the order they are met.
#[test]
fn the_goals_a_turn_met_are_handed_out_once() {
    let b = backend("flow-fresh");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    let goals = t.session().goals().to_vec();
    assert!(t.take_fresh().is_empty(), "a talk just opened");

    // The second goal first: it is the new one, then the first.
    let second = say(&b, &mut t, &goals[1].help.example, now);
    assert_eq!(second.outcome.goals_met_now, vec![goals[1].id.clone()]);
    assert_eq!(t.take_fresh(), vec![goals[1].id.clone()]);
    assert!(t.take_fresh().is_empty(), "handed out once");
    say(&b, &mut t, &goals[0].help.example, now);
    assert_eq!(t.take_fresh(), vec![goals[0].id.clone()]);
}

#[test]
fn the_next_scenario_is_the_paths_or_self_introduction() {
    let b = backend("flow-next");
    let on_path = b
        .curriculum
        .next_scenario(&b.store.learning().unwrap().course)
        .expect("an unplayed path has a next scenario");
    let (id, failed) = Talk::next_scenario(&b);
    assert_eq!(id, on_path);
    assert!(failed.is_empty());

    let mut l = b.store.learning().unwrap();
    l.course.scenarios_done = b.scenarios.keys().cloned().collect();
    b.store.set_learning(&l).unwrap();
    assert_eq!(Talk::next_scenario(&b).0, FALLBACK);
}

#[test]
fn a_new_talk_is_stored_and_saved_after_a_turn() {
    let b = backend("flow-save");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    assert_eq!(t.session().goals().len(), 2);
    assert!(!t.session().grammar().is_empty(), "the unit's grammar");
    let id = t.id().expect("stored at once").to_string();
    assert_eq!(b.store.session_state(&id).unwrap().turns.len(), 0);

    let turned = t.say(&b, "はい", Input::Typed, now).unwrap().unwrap();
    assert!(turned.recorded.is_none() && turned.failed.is_empty());
    assert_eq!(b.store.session_state(&id).unwrap().turns.len(), 1);
}

#[test]
fn a_sitting_counts_at_most_an_hour() {
    // A window left open overnight books an hour, not the night.
    let b = backend("flow-sitting");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    t.spend(8 * 3600);
    t.spend(60);
    assert_eq!(t.session().spent_secs(), 3600 + 60);
}

#[test]
fn a_full_talk_plays_the_goals_of_the_difficulty() {
    let b = backend("flow-full");
    let now = Moment::new(1_791_100_000, 120);
    let full = open(&b, SCENARIO, now, Length::Full);
    let short = open(&b, SCENARIO, now, Length::Short);
    assert!(full.session().goals().len() >= short.session().goals().len());
    assert!(Talk::begin(&b, "no-such", now, Length::Full).is_err());
}

#[test]
fn a_finished_talk_is_recorded_with_its_spent_time_on_its_day() {
    let b = backend("flow-record");
    let began = evening();
    let end = began.plus_secs(2 * 3600);
    let mut t = open(&b, SCENARIO, began, Length::Short);
    t.spend(600);
    let before = b.store.day(began.day()).unwrap().speaking_secs;

    let r = finish(&b, &mut t, end).expect("recorded at the end");

    assert!(t.finished());
    assert_ne!(began.day(), end.day());
    let spoken = b.store.day(began.day()).unwrap().speaking_secs - before;
    assert_eq!(spoken, r.day.speaking_secs - before);
    assert_eq!(spoken, 600, "the time spent, on the day it began");
    let row = (b.store.sessions(100).unwrap().into_iter())
        .find(|r| Some(&r.id) == t.id().as_ref())
        .expect("the talk's row");
    assert_eq!(row.ended, Some(end));
    assert!(row.finished);
}

#[test]
fn finishing_a_talk_deletes_expired_recordings() {
    // A profile kept open for days: the deadline holds at the end of a talk (/LF712/).
    let b = backend("flow-purge");
    let now = Moment::new(1_791_100_000, 120);
    b.store
        .update_profile(|p| p.keep_recordings_days = Some(7))
        .unwrap();
    let old = b
        .keep_recording("t1", 0, &[0.1; 1600], 16_000, now)
        .unwrap()
        .unwrap();
    let later = now.plus_secs(8 * 86_400);
    let mut t = open(&b, SCENARIO, later, Length::Short);

    finish(&b, &mut t, later);

    assert!(!old.exists(), "expired recording still there");
}

#[test]
fn an_open_talk_is_continued() {
    let b = backend("flow-resume");
    let now = Moment::new(1_791_100_000, 120);
    assert!(Talk::resume(&b, now).unwrap().is_none());
    let mut t = Talk::open_or_next(&b, now, Length::Short).unwrap().talk;
    say(&b, &mut t, "はい", now);

    let again = Talk::open_or_next(&b, now, Length::Full).unwrap().talk;
    assert_eq!(again.id(), t.id());
    assert_eq!(again.session().turns().len(), 1);
    assert_eq!(again.session().goals().len(), 2, "its own goals stay");
}

#[test]
fn typed_romaji_becomes_kana_after_trimming() {
    assert_eq!(prepare("  watashi ", Input::Typed), "わたし");
    assert_eq!(prepare(" はい ", Input::Typed), "はい");
    assert_eq!(prepare(" watashi ", Input::Spoken), "watashi");
}

#[test]
fn a_unit_talk_tells_the_tutor_its_level() {
    // The unit's level from its curriculum file, started and continued.
    let b = backend("flow-unit-level");
    let n4 = b.scenarios.get("n4-01-keiken").cloned().unwrap();
    let (started, _) = b.new_talk(n4.clone()).unwrap();
    assert!(started.reply_instructions().contains("JLPT N4"));

    let (continued, _) = b.continued_talk(n4, started.snapshot()).unwrap();
    assert!(continued.reply_instructions().contains("JLPT N4"));
}

#[test]
fn an_unstored_talk_saves_nothing() {
    let b = backend("flow-unstored");
    let now = Moment::new(1_791_100_000, 120);
    let (session, demo) = b
        .new_talk(b.scenarios.get(SCENARIO).cloned().unwrap())
        .unwrap();
    let mut t = Talk::unstored(&b, session, demo, now).talk;
    let sessions = b.store.sessions(10).unwrap().len();

    let goals = t.session().goals().to_vec();
    for g in &goals {
        let turned = say(&b, &mut t, &g.help.example, now);
        assert!(turned.recorded.is_none() && turned.failed.is_empty());
    }

    assert!(t.session().done());
    assert!(t.id().is_none() && !t.finished());
    assert_eq!(b.store.sessions(10).unwrap().len(), sessions);
    assert!(b.store.open_session().unwrap().is_none());
    let marked = t.mark_misrecognized(&b, 0).expect("marked");
    assert!(marked.recorded.is_none() && marked.failed.is_empty());
}

#[test]
fn a_failed_correction_still_saves_the_marks() {
    let b = backend("flow-superseded");
    let now = Moment::new(1_791_100_000, 120);
    let mut first = open(&b, SCENARIO, now, Length::Short);
    finish(&b, &mut first, now);
    // A later talk is recorded: the first one can no longer be corrected.
    let mut later = open(&b, SCENARIO, now.plus_secs(60), Length::Short);
    finish(&b, &mut later, now.plus_secs(120));

    let marked = first.mark_misrecognized(&b, 0).expect("marked");

    let superseded = StoreError::Superseded(first.id().unwrap()).to_string();
    assert_eq!(marked.failed.len(), 1, "only the correction failed");
    assert!(marked.failed[0].to_string().contains(&superseded));
    assert!(marked.recorded.is_none());
    let kept = b.store.session_state(&first.id().unwrap()).unwrap();
    assert!(kept.turns[0].misrecognized, "the mark is saved");
}

#[test]
fn a_dispute_is_listed_and_corrects_the_record() {
    let b = backend("flow-dispute");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    finish(&b, &mut t, now);
    let found = t
        .session()
        .turns()
        .iter()
        .enumerate()
        .find_map(|(i, turn)| turn.corrections.first().map(|c| (i, c.better.clone())));
    let Some((turn, better)) = found else {
        // No correction in the recorded answers: nothing to dispute.
        assert!(t.dispute(&b, 0, "x").is_none());
        return;
    };

    let marked = t.dispute(&b, turn, &better).expect("disputed");

    assert!(marked.correction.is_some() && marked.recorded.is_some());
    assert!(marked.failed.is_empty());
    assert_eq!(b.store.disputes().unwrap().len(), 1);
}

/// Makes the month's cost entry unreadable: arming the brake and booking fail.
fn break_costs(b: &Backend, now: Moment) {
    let (y, m) = now.day().month();
    let key = format!("{}{y:04}-{m:02}", kaiwa_store::COST_STATE_PREFIX);
    b.store.set_state_value(&key, &"unreadable").unwrap();
}

#[test]
fn a_talk_opens_when_the_brake_cannot_be_armed() {
    let b = backend("flow-brake");
    let now = Moment::new(1_791_100_000, 120);
    break_costs(&b, now);

    let opened = Talk::begin(&b, SCENARIO, now, Length::Short).unwrap();

    assert_eq!(opened.failed.len(), 1, "reported");
    assert!(opened.talk.id().is_some(), "still stored");
}

#[test]
fn a_booked_finish_survives_a_failed_cost_booking() {
    let b = backend("flow-booked");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    break_costs(&b, now);

    let goals = t.session().goals().to_vec();
    let mut last = None;
    for g in &goals {
        last = Some(say(&b, &mut t, &g.help.example, now));
    }

    let last = last.unwrap();
    assert!(last.recorded.is_some(), "the record is not lost");
    assert!(t.finished());
    assert_eq!(last.failed.len(), 1, "the cost booking is reported");
}

#[test]
fn nothing_is_said_empty_or_after_the_end() {
    let b = backend("flow-guard");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    assert!(!t.may_say("  "));
    assert!(t.say(&b, " \n", Input::Typed, now).unwrap().is_none());
    assert!(t.session().turns().is_empty());

    finish(&b, &mut t, now);

    assert!(!t.may_say("はい"));
    assert!(t.say(&b, "はい", Input::Spoken, now).unwrap().is_none());
}

#[test]
fn a_change_outside_a_turn_is_saved_on_request() {
    let b = backend("flow-save-outside");
    let now = Moment::new(1_791_100_000, 120);
    let mut t = open(&b, SCENARIO, now, Length::Short);
    say(&b, &mut t, "はい", now);
    t.spend(42);

    t.save(&b).unwrap();

    let kept = b.store.session_state(&t.id().unwrap()).unwrap();
    assert_eq!(kept.spent_secs, 42);
}

/// /LF613/: the summary names a stamp only for the talk that earns it.
#[test]
fn the_summary_brings_a_stamp_once() {
    // The only talk at the konbini.
    const KONBINI: &str = "n5-04-konbini";
    let b = backend("flow-stamp");
    let now = Moment::new(1_791_100_000, 120);
    let mut l = b.store.learning().unwrap();
    l.course = Default::default();
    b.store.set_learning(&l).unwrap();

    let play = |lang| {
        let mut t = open(&b, KONBINI, now, Length::Full);
        let recorded = finish(&b, &mut t, now).expect("recorded");
        let (view, unread) = b.recorded_view(&recorded, t.session(), lang);
        assert!(unread.is_none(), "{unread:?}");
        view
    };

    assert!(play(crate::Lang::De)["stamp"].is_null(), "once is luck");
    let second = play(crate::Lang::De);
    assert_eq!(
        second["stamp"],
        serde_json::json!({ "place": "konbini", "name": "Konbini", "markup": "コンビニ" })
    );
    assert!(
        play(crate::Lang::De)["stamp"].is_null(),
        "only the first time"
    );
}
