//! The review round (/LF230/, D-7): how far the learner is through what was due when they began,
//! and how many answers were known without help. The page shows "3 von 7" and the result; it counts nothing.

use std::collections::BTreeMap;

use kaiwa_core::clock::{Day, Moment};
use serde_json::{Value, json};

use crate::Backend;

/// The answers of today's round so far, per scope: "" is everything due, otherwise a unit.
/// An answer counts in the scope of everything and in that of its unit. A new day starts anew.
#[derive(Default)]
pub(crate) struct Round {
    day: Option<Day>,
    scopes: BTreeMap<String, Count>,
    /// A round picked on "Deine Wörter" (/LF611/): beside the scopes, counted from zero.
    pick: Option<Pick>,
}

/// The items of a picked round still to answer and the answers so far.
struct Pick {
    left: Vec<String>,
    count: Count,
}

/// Answers given and known ones (right, without help).
#[derive(Default, Clone, Copy)]
struct Count {
    done: usize,
    known: usize,
}

impl Backend {
    /// Books a saved review answer into today's round; `known` when right without help.
    pub(crate) fn count_answer(&self, known: bool, unit: Option<String>, now: Moment) {
        let mut r = self.round.lock().unwrap();
        if r.day != Some(now.day()) {
            *r = Round {
                day: Some(now.day()),
                ..Round::default()
            };
        }
        for scope in [Some(String::new()), unit].into_iter().flatten() {
            let c = r.scopes.entry(scope).or_default();
            c.done += 1;
            c.known += usize::from(known);
        }
    }

    /// Starts a round of exactly these items (/LF611/), counted from zero.
    pub(crate) fn start_pick(&self, texts: Vec<String>, now: Moment) {
        let mut r = self.round.lock().unwrap();
        if r.day != Some(now.day()) {
            *r = Round {
                day: Some(now.day()),
                ..Round::default()
            };
        }
        r.pick = Some(Pick {
            left: texts,
            count: Count::default(),
        });
    }

    /// Books a saved answer of a picked item into the picked round, and only there; `known` as
    /// in [`Backend::count_answer`]. `false` when the item is not in a picked round.
    pub(crate) fn answered_pick(&self, text: &str, known: bool) -> bool {
        let mut r = self.round.lock().unwrap();
        let Some(p) = r.pick.as_mut().filter(|p| p.left.iter().any(|t| t == text)) else {
            return false;
        };
        p.left.retain(|t| t != text);
        p.count.done += 1;
        p.count.known += usize::from(known);
        true
    }

    /// The items of a picked round still to answer; `None` without one.
    pub(crate) fn picked(&self) -> Option<Vec<String>> {
        self.round
            .lock()
            .unwrap()
            .pick
            .as_ref()
            .map(|p| p.left.clone())
    }

    /// Ends a picked round (leaving the review tab).
    pub(crate) fn end_pick(&self) {
        self.round.lock().unwrap().pick = None;
    }

    /// Items left in a scope: counted in the store, not read ("" is everything due).
    fn left(&self, scope: &str, now: Moment) -> anyhow::Result<usize> {
        self.spread_break(now)?;
        Ok(match scope.is_empty() {
            true => self.store.due_count(now.day())?,
            false => self.store.due_count_in(now.day(), scope)?,
        })
    }

    /// Today's round of `unit` ("" for everything due): {"done", "right", "left", "total",
    /// "finished"}. `right` counts answers without help; `total` is what was answered plus
    /// what is left, `finished` when something was answered and nothing is left.
    pub fn review_round(&self, now: Moment, unit: &str) -> anyhow::Result<Value> {
        let left = match self.picked() {
            Some(p) => p.len(),
            None => self.left(unit, now)?,
        };
        let r = self.round.lock().unwrap();
        let c = match (&r.pick, r.day == Some(now.day())) {
            (Some(p), _) => p.count,
            (None, true) => r.scopes.get(unit).copied().unwrap_or_default(),
            (None, false) => Count::default(),
        };
        Ok(json!({
            "done": c.done,
            "right": c.known,
            "left": left,
            "total": c.done + left,
            "finished": c.done > 0 && left == 0,
        }))
    }

    /// Ends the rounds that are finished when the learner leaves their result; rounds under
    /// way stay.
    pub fn close_round(&self, now: Moment) {
        if self.picked().is_some_and(|p| p.is_empty()) {
            self.end_pick();
        }
        let scopes: Vec<String> = self.round.lock().unwrap().scopes.keys().cloned().collect();
        for scope in scopes {
            if self.left(&scope, now).is_ok_and(|n| n == 0) {
                self.round.lock().unwrap().scopes.remove(&scope);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due_item(b: &Backend, text: &str, now: Moment) {
        due_in(b, text, None, now);
    }

    fn due_in(b: &Backend, text: &str, unit: Option<&str>, now: Moment) {
        let mut item = kaiwa_core::srs::Item::new(
            text,
            kaiwa_core::srs::ItemKind::Phrase,
            kaiwa_core::srs::Source::NewWord,
            now,
        );
        item.unit = unit.map(String::from);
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

    #[test]
    fn a_unit_round_counts_only_its_own_answers() {
        let b = crate::TempBackend::new("review-round-unit", false).unwrap();
        let now = crate::now();
        for n in 0..6 {
            due_item(&b, &format!("語{n}"), now);
        }
        for n in 0..3 {
            due_in(&b, &format!("字{n}"), Some("u1"), now);
        }
        for n in 0..5 {
            let text = format!("語{n}");
            b.answer_review(&text, &text, false, now);
        }
        b.close_round(now);
        let v = b.review_round(now, "u1").unwrap();
        assert_eq!(v["done"], 0);
        assert_eq!(v["total"], 3);
        assert_eq!(v["right"], 0);
        // The general round still stands where it was.
        let all = b.review_round(now, "").unwrap();
        assert_eq!(
            (all["done"].as_u64(), all["total"].as_u64()),
            (Some(5), Some(9))
        );
    }

    #[test]
    fn a_picked_round_counts_only_its_items_and_known_without_help() {
        let b = crate::TempBackend::new("review-round-pick", false).unwrap();
        let now = crate::now();
        for text in ["語一", "語二", "語三", "語四"] {
            due_item(&b, text, now);
        }
        b.start_pick(vec!["語一".into(), "語二".into(), "語三".into()], now);
        b.answer_review("語四", "語四", false, now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["total"].as_u64()),
            (Some(0), Some(3)),
            "an item outside the pick does not count"
        );

        b.answer_review("語一", "語一", false, now);
        b.answer_review("語二", "語二", true, now);
        b.answer_review("語三", "", false, now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["right"].as_u64(), v["left"].as_u64()),
            (Some(3), Some(1), Some(0))
        );
        assert_eq!(v["finished"], true);

        b.close_round(now);
        assert!(b.picked().is_none(), "leaving the result ends the pick");
    }

    #[test]
    fn a_picked_round_does_not_count_in_the_due_round() {
        let b = crate::TempBackend::new("review-round-pick-apart", false).unwrap();
        let now = crate::now();
        due_item(&b, "語一", now);
        due_item(&b, "語二", now);
        let mut sure = kaiwa_core::srs::Item::new(
            "語三",
            kaiwa_core::srs::ItemKind::Word,
            kaiwa_core::srs::Source::NewWord,
            now,
        );
        sure.review(kaiwa_core::srs::Grade::Good, now);
        b.store.put_item(&sure).unwrap();

        assert_eq!(b.review_these(now, "sure", "").unwrap(), 1);
        b.answer_review("語三", "語三", false, now);
        b.end_pick();
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["left"].as_u64(), v["total"].as_u64()),
            (Some(0), Some(2), Some(2)),
            "the picked answer is not in the due round: {v}"
        );
    }

    #[test]
    fn only_answers_without_help_are_known() {
        let b = crate::TempBackend::new("review-round-known", false).unwrap();
        let now = crate::now();
        for text in ["語一", "語二", "語三"] {
            due_item(&b, text, now);
        }
        b.answer_review("語一", "語一", false, now);
        b.answer_review("語二", "語二", true, now);
        b.answer_review("語三", "", false, now);
        let v = b.review_round(now, "").unwrap();
        assert_eq!(
            (v["done"].as_u64(), v["right"].as_u64()),
            (Some(3), Some(1))
        );
    }
}
