//! Which of the learner's words "Deine Wörter" shows (/LF611/, F-7): all, those not firm yet,
//! those firm ([`Item::is_sure`]).

use crate::clock::Moment;
use crate::srs::Item;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordFilter {
    #[default]
    All,
    Unsure,
    Sure,
}

impl WordFilter {
    /// The filters in the order the page shows them: the names a view hands out and
    /// [`WordFilter::parse`] reads back.
    pub const NAMES: [&'static str; 3] = ["all", "unsure", "sure"];

    /// The filter of a name in [`WordFilter::NAMES`]; anything else shows all.
    pub fn parse(name: &str) -> Self {
        match name {
            "unsure" => Self::Unsure,
            "sure" => Self::Sure,
            _ => Self::All,
        }
    }

    pub fn admits(self, item: &Item, now: Moment) -> bool {
        match self {
            Self::All => true,
            Self::Unsure => !item.is_sure(now),
            Self::Sure => item.is_sure(now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::srs::{Grade, ItemKind, Source};

    fn item(grade: Grade, at: Moment) -> Item {
        let mut item = Item::new("学校", ItemKind::Word, Source::NewWord, at);
        item.review(grade, at);
        item
    }

    #[test]
    fn the_word_filter_splits_firm_from_unsure() {
        let t0 = Moment::new(1_791_100_000, 0);
        let (firm, shaky) = (item(Grade::Good, t0), item(Grade::Again, t0));
        assert_eq!(WordFilter::parse("sure"), WordFilter::Sure);
        assert_eq!(WordFilter::parse("unsure"), WordFilter::Unsure);
        assert_eq!(WordFilter::parse("?"), WordFilter::All);
        let of = |f: WordFilter| (f.admits(&firm, t0), f.admits(&shaky, t0));
        assert_eq!(of(WordFilter::All), (true, true));
        assert_eq!(of(WordFilter::Sure), (true, false));
        assert_eq!(of(WordFilter::Unsure), (false, true));
    }

    #[test]
    fn the_names_parse_back() {
        let all = WordFilter::NAMES.map(WordFilter::parse);
        assert_eq!(all, [WordFilter::All, WordFilter::Unsure, WordFilter::Sure]);
    }
}
