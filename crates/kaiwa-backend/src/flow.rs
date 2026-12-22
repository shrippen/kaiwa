//! The flow of one talk, once (ARCHITECTURE.md): choose the scenario, start or continue,
//! take a turn, keep it, record the finished talk, book what it cost, keep the learner's
//! marks. The app's talk and the short talk both use it; a front end only shows the result.
//!
//! ```text
//!  start / resume ─► ask ─► Asking::run (no lock) ─► take ─► save, or record at the end
//!                                                             └─► book costs
//! ```
//!
//! What was booked is never lost to a later failure: a result carries what was done and,
//! apart from it, the failures that came with it (`failed`), which the front end shows.

use kaiwa_ai::Correction;
use kaiwa_core::difficulty::Knob;
use kaiwa_core::session::{Answer, Asking};
use kaiwa_core::{Day, Event, Input, Moment, Session, TurnOutcome};
use kaiwa_store::Recorded;

use crate::Backend;
use crate::journal::{self, JournalError};
use crate::surprise::SURPRISE;

mod aids;
pub use aids::{Fetched, Hear, Heard, Helped, Translated, Translation, VoiceState};

/// The scenario when the path is played through.
const FALLBACK: &str = "n5-02-jikoshoukai";

/// The longest sitting that counts as time spent in one go.
const MAX_SITTING_SECS: u32 = 3600;

/// How many goals a talk plays.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Length {
    /// What the learner's difficulty says.
    Full,
    /// Two goals (/LF501/).
    Short,
}

/// A talk in progress, stored in the profile or not (a placement stage is not).
pub struct Talk {
    session: Session,
    /// The id of the talk's start event.
    id: Option<String>,
    began: Moment,
    demo: bool,
    finished: bool,
    /// A turn is with the tutor ([`Talk::ask`] until it is taken or failed).
    asking: bool,
    /// The line of a translation that arrived while a turn was with the tutor: it counts if
    /// that turn fails (the line stays open), not if it is taken.
    held: Option<usize>,
    /// The goals the last turn met, until [`Talk::take_fresh`] hands them out (/LF124/).
    fresh: Vec<String>,
}

/// A talk that opened, with what went wrong on the way: the brake not armed, the talk not
/// stored (it then runs unstored), the path unreadable (the default scenario stands).
pub struct Opened {
    pub talk: Talk,
    pub failed: Vec<anyhow::Error>,
}

/// A talk asked for by the page: it opened, or not, and what went wrong on the way.
pub struct Started {
    /// `None` for a scenario that does not exist or an offer that is gone.
    pub opened: Option<anyhow::Result<Opened>>,
    pub failed: Vec<anyhow::Error>,
}

/// What a turn did, and what went wrong with keeping it.
pub struct Turned {
    /// What the learner said, as the session has it (trimmed, rōmaji as kana).
    pub said: String,
    pub outcome: TurnOutcome,
    /// The record of the talk when this turn finished it.
    pub recorded: Option<Recorded>,
    /// Not saved, not tracked, costs not booked. The turn is in the session regardless.
    pub failed: Vec<anyhow::Error>,
}

/// A mark of the learner, kept.
pub struct Marked {
    /// The disputed correction.
    pub correction: Option<Correction>,
    /// The corrected record, when the talk was finished.
    pub recorded: Option<Recorded>,
    /// The mark is in the session regardless; this is what could not be kept.
    pub failed: Vec<anyhow::Error>,
}

/// What the learner typed or said as the session takes it (/LF120/): trimmed, and typed
/// rōmaji as kana ("watashi" becomes "わたし").
pub fn prepare(text: &str, input: Input) -> String {
    let text = text.trim();
    if input == Input::Typed && kaiwa_core::romaji::has_romaji(text) {
        return kaiwa_core::romaji::to_kana(text);
    }
    text.to_string()
}

impl Talk {
    /// The next scenario of the learner's path; the path played through gives
    /// self-introduction, and so does a profile whose course cannot be read (reported).
    pub fn next_scenario(b: &Backend) -> (String, Vec<anyhow::Error>) {
        let (learning, failed) = match b.store.learning() {
            Ok(l) => (l, Vec::new()),
            Err(e) => (Default::default(), vec![e.into()]),
        };
        let id = b
            .curriculum
            .next_scenario(&learning.course)
            .unwrap_or_else(|| FALLBACK.into());
        (id, failed)
    }

    /// The open talk of the profile, continued; `None` when there is none.
    pub fn resume(b: &Backend, now: Moment) -> anyhow::Result<Option<Opened>> {
        let Some(row) = b.store.open_session()? else {
            return Ok(None);
        };
        let state = b.store.session_state(&row.id)?;
        let Some(scenario) = b.scenarios.get(&state.scenario).cloned() else {
            return Ok(None);
        };
        let (session, demo) = b.continued_talk(scenario, state)?;
        let failed = b.arm_brake(now).err().into_iter().collect();
        let talk = Self {
            session,
            id: Some(row.id),
            began: now,
            demo,
            finished: false,
            asking: false,
            held: None,
            fresh: Vec::new(),
        };
        Ok(Some(Opened { talk, failed }))
    }

    /// The talk the page asks for: `wanted` is a scenario, empty for the next one of the path,
    /// or [`SURPRISE`] for today's surprise (/LF609/): a short talk that uses the offer up.
    pub fn start(b: &Backend, wanted: &str, now: Moment) -> Started {
        let mut failed = Vec::new();
        let (id, length) = match wanted {
            SURPRISE => {
                let (id, kept) = b.take_surprise(now);
                failed.extend(kept);
                (id.unwrap_or_default(), Length::Short)
            }
            "" => {
                let (id, next_failed) = Self::next_scenario(b);
                failed.extend(next_failed);
                (id, Length::Full)
            }
            id => (id.to_string(), Length::Full),
        };
        // Nothing opens for a scenario that does not exist.
        let opened = b
            .has_scenario(&id)
            .then(|| Self::begin(b, &id, now, length));
        Started { opened, failed }
    }

    /// The open talk continued, or the next scenario of the path begun.
    pub fn open_or_next(b: &Backend, now: Moment, length: Length) -> anyhow::Result<Opened> {
        if let Some(opened) = Self::resume(b, now)? {
            return Ok(opened);
        }
        let (id, mut failed) = Self::next_scenario(b);
        let mut opened = Self::begin(b, &id, now, length)?;
        failed.append(&mut opened.failed);
        opened.failed = failed;
        Ok(opened)
    }

    /// A new talk on `scenario`, stored at once; when it cannot be stored it runs unstored.
    pub fn begin(
        b: &Backend,
        scenario: &str,
        now: Moment,
        length: Length,
    ) -> anyhow::Result<Opened> {
        let scenario = b
            .scenarios
            .get(scenario)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("no scenario {scenario}"))?;
        let (mut session, demo) = b.new_talk(scenario)?;
        if length == Length::Short {
            let mut difficulty = session.difficulty.clone();
            difficulty.set(Knob::Goals, 0);
            session = session.with_difficulty(difficulty);
        }
        let mut failed: Vec<anyhow::Error> = b.arm_brake(now).err().into_iter().collect();
        let begun = Event::TalkBegun {
            state: session.snapshot(),
        };
        let id = match journal::record(b, &begun, now) {
            Ok(logged) => Some(logged.id),
            Err(e) => {
                failed.push(e.into());
                None
            }
        };
        let talk = Self {
            session,
            id,
            began: now,
            demo,
            finished: false,
            asking: false,
            held: None,
            fresh: Vec::new(),
        };
        Ok(Opened { talk, failed })
    }

    /// A talk the profile does not keep (a placement stage): no saving, no record.
    pub fn unstored(b: &Backend, session: Session, demo: bool, now: Moment) -> Opened {
        let talk = Self {
            session,
            id: None,
            began: now,
            demo,
            finished: false,
            asking: false,
            held: None,
            fresh: Vec::new(),
        };
        let failed = b.arm_brake(now).err().into_iter().collect();
        Opened { talk, failed }
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn id(&self) -> Option<String> {
        self.id.clone()
    }

    pub fn demo(&self) -> bool {
        self.demo
    }

    /// Whether the talk was recorded.
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Time the learner spent in the talk, counted into its record: at most an hour per
    /// sitting, for a window left open.
    pub fn spend(&mut self, secs: u32) {
        self.session.spend(secs.min(MAX_SITTING_SECS));
    }

    /// Seconds from `since` to `now` as a sitting counts, at most an hour.
    pub fn sitting(since: Moment, now: Moment) -> u32 {
        let secs = (now.unix - since.unix).clamp(0, i64::from(MAX_SITTING_SECS));
        u32::try_from(secs).unwrap_or(0)
    }

    /// Whether a turn with `text` may go to the tutor: something was said and the talk is
    /// not recorded yet.
    pub fn may_say(&self, text: &str) -> bool {
        !text.trim().is_empty() && !self.finished
    }

    /// Keeps the state of a running talk: after help, an aid, a translation, a failed
    /// call. A turn is kept by [`Talk::take`]. Nothing for an unstored or finished talk.
    pub fn save(&self, b: &Backend) -> anyhow::Result<()> {
        Ok(self.save_at(b, crate::now())?)
    }

    fn save_at(&self, b: &Backend, now: Moment) -> Result<(), JournalError> {
        let Some(id) = self.id.as_deref().filter(|_| !self.finished) else {
            return Ok(());
        };
        self.journal_state(b, id, now)
    }

    /// Journals the state of the talk `id`.
    fn journal_state(&self, b: &Backend, id: &str, now: Moment) -> Result<(), JournalError> {
        let saved = Event::TalkSaved {
            talk: id.into(),
            state: self.session.snapshot(),
        };
        journal::record(b, &saved, now)?;
        Ok(())
    }

    /// What the tutor is asked about `text`; run it outside any lock. No aid counts until the
    /// answer is taken ([`Talk::take`]) or the call failed ([`Talk::failed_call`]). The brake
    /// is re-armed from the profile first: another process may have booked since (/LF714/).
    pub fn ask(&mut self, b: &Backend, now: Moment, text: &str) -> Asking {
        // A brake that cannot arm keeps the last budget; the booking after the call reports it.
        let _ = b.arm_brake(now);
        self.asking = true;
        self.session.ask(text)
    }

    /// The tutor's whole turn in one call, for a front end that has no lock to avoid.
    /// `None` when [`Talk::may_say`] says no. The caller adds the time spent first
    /// ([`Talk::spend`]). A failed call is the error; its cost is booked and the state
    /// saved (the session may have changed since the last save).
    pub fn say(
        &mut self,
        b: &Backend,
        text: &str,
        input: Input,
        now: Moment,
    ) -> anyhow::Result<Option<Turned>> {
        let text = prepare(text, input);
        if !self.may_say(&text) {
            return Ok(None);
        }
        let answer = match self.ask(b, now, &text).run() {
            Ok(answer) => answer,
            Err(e) => {
                let e = anyhow::Error::from(e);
                return Err(self
                    .failed_call(b, now)
                    .into_iter()
                    .fold(e, |e, f| e.context(f)));
            }
        };
        Ok(Some(self.take(b, &text, input, answer, now)))
    }

    /// The tutor did not answer: books the cost and keeps the state. What failed on top of
    /// that is returned; a front end that runs the call itself ([`Talk::ask`]) calls this.
    pub fn failed_call(&mut self, b: &Backend, now: Moment) -> Vec<anyhow::Error> {
        self.asking = false;
        if let Some(line) = self.held.take() {
            self.session.aid(kaiwa_core::session::Aid::Translate, line);
        }
        let booked = b.book_costs(now, false).err();
        booked
            .into_iter()
            .chain(self.save_at(b, now).err().map(Into::into))
            .collect()
    }

    /// Takes the tutor's answer into the session, keeps the talk (the state, or the record
    /// once the goals are reached), then books the cost of the turn. The caller adds the
    /// time spent in the talk before ([`Talk::spend`]): the record counts it.
    pub fn take(
        &mut self,
        b: &Backend,
        text: &str,
        input: Input,
        answer: Answer,
        now: Moment,
    ) -> Turned {
        self.asking = false;
        self.held = None;
        let outcome = self.session.take(text, input, answer);
        self.fresh.clone_from(&outcome.goals_met_now);
        let mut failed = Vec::new();
        let recorded = self.keep(b, now, &mut failed);
        failed.extend(b.book_costs(now, self.finished).err());
        Turned {
            said: text.to_string(),
            outcome,
            recorded,
            failed,
        }
    }

    /// The goals the last turn met, once: a talk reopened has none, and the next call is empty
    /// (a goal is new for one showing, /LF124/).
    pub fn take_fresh(&mut self) -> Vec<String> {
        std::mem::take(&mut self.fresh)
    }

    /// The learner marks `turn` as not what was said (/LF113/) and the mark is kept.
    /// `None` when there is no such turn.
    pub fn mark_misrecognized(&mut self, b: &Backend, turn: usize) -> Option<Marked> {
        if !self.session.mark_misrecognized(turn) {
            return None;
        }
        let mut failed = Vec::new();
        let recorded = self.keep_marks(b, &mut failed);
        Some(Marked {
            correction: None,
            recorded,
            failed,
        })
    }

    /// The learner disputes the correction `better` of `turn` (/LF307/); it goes to the QA
    /// list and the mark is kept. `None` when there is no such correction.
    pub fn dispute(&mut self, b: &Backend, turn: usize, better: &str) -> Option<Marked> {
        let learner = self.session.turns().get(turn)?.learner.clone();
        let c = self.session.dispute(turn, better)?;
        let mut failed = Vec::new();
        let event = Event::Disputed {
            scenario: self.session.scenario.id.clone(),
            learner,
            original: c.original.clone(),
            better: c.better.clone(),
            explanation: c.explanation.clone(),
        };
        let listed = journal::record(b, &event, crate::now());
        failed.extend(listed.err().map(anyhow::Error::from));
        // The mark is kept even when the list is not.
        let recorded = self.keep_marks(b, &mut failed);
        Some(Marked {
            correction: Some(c),
            recorded,
            failed,
        })
    }

    /// The state after a turn, or the record at the end of the talk.
    fn keep(
        &mut self,
        b: &Backend,
        now: Moment,
        failed: &mut Vec<anyhow::Error>,
    ) -> Option<Recorded> {
        let id = self.id.as_deref()?;
        if !self.session.done() {
            failed.extend(self.journal_state(b, id, now).err().map(Into::into));
            return None;
        }
        if self.finished {
            return None;
        }

        // The time spent over every sitting, counted for the day this one began (a talk
        // begun before midnight and finished after counts for the day it was continued).
        let begun = now.plus_secs(-i64::from(self.session.spent_secs()));
        let day: Day = self.began.day();
        let finished = Event::TalkFinished {
            talk: id.into(),
            state: self.session.snapshot(),
            started: begun,
            ended: now,
            day,
        };
        // Recording also tracks the grammar and, for a profile kept open for days, honours
        // the keep deadline (/LF712/).
        let logged = match journal::record(b, &finished, now) {
            Ok(logged) => logged,
            Err(e) => {
                failed.push(e.into());
                return None;
            }
        };
        self.finished = true;
        failed.extend(logged.applied.failed);
        logged.applied.recorded
    }

    /// Keeps the marks: the state of a running talk, the corrected record of a finished one.
    /// A correction that fails (a later talk was recorded) still saves the marks.
    fn keep_marks(&self, b: &Backend, failed: &mut Vec<anyhow::Error>) -> Option<Recorded> {
        let id = self.id.as_deref()?;
        let now = crate::now();
        if self.finished {
            let corrected = Event::TalkCorrected {
                talk: id.into(),
                state: self.session.snapshot(),
            };
            match journal::record(b, &corrected, now) {
                Ok(logged) => return logged.applied.recorded,
                Err(e) => failed.push(e.into()),
            }
        }
        failed.extend(self.journal_state(b, id, now).err().map(Into::into));
        None
    }
}

#[cfg(test)]
mod tests;
