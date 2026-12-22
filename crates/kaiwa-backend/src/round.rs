//! The review round (/LF230/, D-7): how far the learner is through what was due when they began,
//! and how many answers were firm. The page shows "3 von 7" and the result; it counts nothing.

use kaiwa_core::clock::{Day, Moment};
use serde_json::{Value, json};

use crate::Backend;

/// The answers of today's round so far; a new day starts a new round.
#[derive(Default)]
pub(crate) struct Round {
    day: Option<Day>,
    done: usize,
    right: usize,
    /// The texts still to answer of a round picked on "Deine Wörter" (/LF611/); `None`: the
    /// round is what is due.
    picked: Option<Vec<String>>,
}

impl Backend {
    /// Books a saved review answer into today's round.
    pub(crate) fn count_answer(&self, right: bool, now: Moment) {
        let mut r = self.round.lock().unwrap();
        if r.day != Some(now.day()) {
            *r = Round {
                day: Some(now.day()),
                ..Round::default()
            };
        }
        r.done += 1;
        r.right += usize::from(right);
    }

    /// Starts a round of exactly these items (/LF611/), counted from zero.
    pub(crate) fn start_pick(&self, texts: Vec<String>, now: Moment) {
        *self.round.lock().unwrap() = Round {
            day: Some(now.day()),
            picked: Some(texts),
            ..Round::default()
        };
    }

    /// Takes a saved answer's item out of a picked round.
    pub(crate) fn answered_pick(&self, text: &str) {
        if let Some(p) = self.round.lock().unwrap().picked.as_mut() {
            p.retain(|t| t != text);
        }
    }

    /// The items of a picked round still to answer; `None` without one.
    pub(crate) fn picked(&self) -> Option<Vec<String>> {
        self.round.lock().unwrap().picked.clone()
    }

    /// Ends a picked round (leaving the review tab).
    pub(crate) fn end_pick(&self) {
        self.round.lock().unwrap().picked = None;
    }

    /// Items left in the round: those of `unit`, all due when none of the unit is.
    fn left(&self, unit: &str, now: Moment) -> anyhow::Result<usize> {
        if let Some(p) = self.picked() {
            return Ok(p.len());
        }
        if !unit.is_empty() {
            let own = self.due(Some(unit), now, usize::MAX)?.len();
            if own > 0 {
                return Ok(own);
            }
        }
        Ok(self.due(None, now, usize::MAX)?.len())
    }

    /// Today's round: {"done", "right", "left", "total", "finished"}: `total` is what was
    /// answered plus what is left, `finished` when something was answered and nothing is left.
    pub fn review_round(&self, now: Moment, unit: &str) -> anyhow::Result<Value> {
        let left = self.left(unit, now)?;
        let r = self.round.lock().unwrap();
        let (done, right) = match r.day == Some(now.day()) {
            true => (r.done, r.right),
            false => (0, 0),
        };
        Ok(json!({
            "done": done,
            "right": right,
            "left": left,
            "total": done + left,
            "finished": done > 0 && left == 0,
        }))
    }

    /// Ends a finished round when the learner leaves its result; a round under way stays.
    pub fn close_round(&self, now: Moment) {
        if self.left("", now).is_ok_and(|n| n == 0) {
            *self.round.lock().unwrap() = Round::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due_item(b: &Backend, text: &str, now: Moment) {
        let mut item = kaiwa_core::srs::Item::new(
            text,
            kaiwa_core::srs::ItemKind::Phrase,
            kaiwa_core::srs::Source::NewWord,
            now,
        );
        item.due = now.day();
        b.store.put_item(&item).unwrap();
    }

    #[test]
    fn a_round_counts_what_was_answered_and_what_is_left() {
        let b = crate::TempBackend::new("review-round", false).unwrap();
        let now = crate::now();
        for text in ["ありがとう", "すみません", "さようなら"] {
            due_item(&b, text, now);
        }
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["total"].as_u64()),
            (Some(0), Some(3))
        );
        assert_eq!(v["finished"], false);

        b.answer_review("ありがとう", "ありがとう", false, now);
        b.answer_review("すみません", "", false, now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(v["done"], 2);
        assert_eq!(v["right"], 1);
        assert_eq!(v["total"], 3, "the total does not change while answering");
        assert_eq!(v["finished"], false);

        b.close_round(now);
        assert_eq!(
            b.review_round(now, "").unwrap()["done"],
            2,
            "under way stays"
        );

        b.answer_review("さようなら", "さようなら", false, now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["right"].as_u64(), v["total"].as_u64()),
            (Some(2), Some(3))
        );
        assert_eq!(v["finished"], true);

        b.close_round(now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["finished"].as_bool()),
            (Some(0), Some(false))
        );
    }

    #[test]
    fn a_new_day_starts_a_new_round() {
        let b = crate::TempBackend::new("review-round-day", false).unwrap();
        let now = crate::now();
        due_item(&b, "ありがとう", now);
        b.answer_review("ありがとう", "ありがとう", false, now);
        let tomorrow = now.plus_secs(86_400);
        assert_eq!(b.review_round(tomorrow, "").unwrap()["done"], 0);
    }
}
