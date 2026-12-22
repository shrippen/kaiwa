//! The review round (/LF230/, D-7): how far the learner is through what was due when they began,
//! and how many answers were firm. The page shows "3 von 7" and the result; it counts nothing.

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
}

/// Answers given and firm ones (right, without help).
#[derive(Default, Clone, Copy)]
struct Count {
    done: usize,
    firm: usize,
}

impl Backend {
    /// Books a saved review answer into today's round; `firm` when right without help.
    pub(crate) fn count_answer(&self, firm: bool, unit: Option<String>, now: Moment) {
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
            c.firm += usize::from(firm);
        }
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
        let left = self.left(unit, now)?;
        let r = self.round.lock().unwrap();
        let c = match r.day == Some(now.day()) {
            true => r.scopes.get(unit).copied().unwrap_or_default(),
            false => Count::default(),
        };
        Ok(json!({
            "done": c.done,
            "right": c.firm,
            "left": left,
            "total": c.done + left,
            "finished": c.done > 0 && left == 0,
        }))
    }

    /// Ends the rounds that are finished when the learner leaves their result; rounds under
    /// way stay.
    pub fn close_round(&self, now: Moment) {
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
    fn only_answers_without_help_are_firm() {
        let b = crate::TempBackend::new("review-round-firm", false).unwrap();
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
