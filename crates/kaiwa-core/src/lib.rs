//! Kaiwa's conversation engine and learning model, without a GUI (Lastenheft /LL505/):
//! scenarios with goals and help, a session that sends each turn to a [`kaiwa_ai::ChatProvider`],
//! the rules for which corrections a learner sees, the summary at the end, and around it the
//! learner model, the difficulty regulator, the curriculum, spaced repetition and the daily goal
//! with streak and XP.

pub mod booking;
pub mod choices;
pub mod clock;
pub mod curriculum;
pub mod diff;
pub mod difficulty;
pub mod event;
pub mod feedback;
pub mod grammar;
pub(crate) mod jlpt;
pub mod lang;
pub mod learner;
pub mod lookback;
pub mod memory;
pub mod placement;
pub mod progress;
pub mod prompts;
pub mod recap;
pub mod romaji;
pub mod scenario;
pub mod session;
pub mod srs;
pub mod stamps;
mod stats;
pub mod trend;
pub mod turn_end;
mod wordfilter;

pub use clock::{Day, Moment};
pub use curriculum::{CourseProgress, Curriculum};
pub use difficulty::{Difficulty, Regulator};
pub use event::Event;
pub use feedback::Amount;
pub use lang::Lang;
pub use learner::LearnerModel;
pub use scenario::Scenario;
pub use session::{Input, Session, SessionState, Stats, Summary, TurnOutcome};

/// A reply's furigana markup as the tutor wrote it, made safe: a reading that is not kana
/// (the tutor put kanji or romaji there) is dropped and the text stays; a brace that opens
/// nothing stays text. KanteRubyText and [`plain`] read the result.
pub fn clean_markup(markup: &str) -> String {
    let kana = |r: &str| {
        !r.is_empty()
            && r.chars()
                .all(|c| matches!(c, '\u{3041}'..='\u{309f}' | '\u{30a0}'..='\u{30ff}'))
    };
    let mut out = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match (tail.find('|'), tail.find('}')) {
            // A '{' before the bar makes this one stray; the next may be markup.
            (Some(bar), Some(end)) if bar < end && !tail[..bar].contains('{') => {
                let (text, ruby) = (&tail[..bar], &tail[bar + 1..end]);
                let reading = ruby.split('|').next().unwrap_or_default();
                if kana(reading) && !text.is_empty() {
                    out.push('{');
                    out.push_str(text);
                    out.push('|');
                    out.push_str(reading);
                    out.push('}');
                } else {
                    out.push_str(text);
                }
                rest = &tail[end + 1..];
            }
            _ => {
                out.push('｛');
                rest = tail;
            }
        }
    }
    out.push_str(&rest.replace('}', "｝"));
    out
}

/// Text without furigana markup (`{漢字|かんじ}` → `漢字`, as in KanteRubyText).
pub fn plain(markup: &str) -> String {
    unmark(markup, false)
}

/// The tutor's reading of the learner's line as clean furigana markup, only when it is the
/// line itself: without the markup exactly the text (a reading that changed a character is
/// dropped, the dictionary's furigana stay), and with at least one reading.
pub(crate) fn own_reading(text: &str, reading: &str) -> String {
    let markup = clean_markup(reading);
    if markup.contains('{') && plain(&markup) == text {
        markup
    } else {
        String::new()
    }
}

/// Text as it is spoken: the readings in place of the kanji, in katakana (`{田中|たなか}` →
/// `タナカ`), so the voice says names and rare words as written and a tokenizer keeps each
/// reading as one word.
pub fn spoken(markup: &str) -> String {
    unmark(markup, true)
}

fn unmark(markup: &str, reading: bool) -> String {
    let mut out = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match (tail.find('|'), tail.find('}')) {
            // A '{' before the bar makes this one stray; the next may be markup.
            (Some(bar), Some(end)) if bar < end && !tail[..bar].contains('{') => {
                let ruby = &tail[bar + 1..end];
                if reading {
                    out.extend(ruby.split('|').next().unwrap_or(ruby).chars().map(katakana));
                } else {
                    out.push_str(&tail[..bar]);
                }
                rest = &tail[end + 1..];
            }
            _ => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

fn katakana(c: char) -> char {
    match c {
        'ぁ'..='ゖ' => char::from_u32(c as u32 + 0x60).unwrap_or(c),
        _ => c,
    }
}

/// Comparison key for Japanese text: without punctuation and white space.
pub fn norm(text: &str) -> String {
    kaiwa_ai::mock::key(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tutors_markup_is_made_safe() {
        // Kana readings stay, katakana too; a reading in kanji or romaji is dropped.
        assert_eq!(
            clean_markup("{何|なん}ですか。{角|kado}を{右|ミギ}へ。{東京|東京}"),
            "{何|なん}ですか。角を{右|ミギ}へ。東京"
        );
        // `new` is not the tutor's to set; stray braces stay text.
        assert_eq!(clean_markup("{駅|えき|new}"), "{駅|えき}");
        assert_eq!(clean_markup("はい{ と }"), "はい｛ と ｝");
        assert_eq!(clean_markup("{ {駅|えき}"), "｛ {駅|えき}");
        assert_eq!(plain(&clean_markup("{仕事|しごと}は？")), "仕事は？");
    }

    #[test]
    fn plain_strips_readings() {
        assert_eq!(plain("{駅|えき}までは{歩|ある|new}いて"), "駅までは歩いて");
        assert_eq!(plain("はい{"), "はい{");
        assert_eq!(plain("a {b} c"), "a {b} c");
    }

    #[test]
    fn spoken_uses_the_readings() {
        assert_eq!(
            spoken("はじめまして。{田中|たなか}です。"),
            "はじめまして。タナカです。"
        );
        assert_eq!(
            spoken("{駅|えき}までは{歩|ある|new}いて"),
            "エキまではアルいて"
        );
        assert_eq!(spoken("はい{"), "はい{");
    }

    #[test]
    fn norm_ignores_punctuation() {
        assert_eq!(norm("コーヒーが 好きです。"), norm("コーヒーが好きです"));
    }

    #[test]
    fn the_tutors_reading_of_the_learners_line_counts_only_when_it_is_the_line() {
        assert_eq!(
            own_reading("何を食べますか。", "{何|なに}を{食|た}べますか。"),
            "{何|なに}を{食|た}べますか。"
        );
        // Not kana, a changed character, or no reading at all: the dictionary's stay.
        assert_eq!(
            own_reading("何を食べますか。", "{何|nani}を食べますか。"),
            ""
        );
        assert_eq!(
            own_reading("何を食べますか。", "{何|なに}を{食|た}べますか？"),
            ""
        );
        assert_eq!(
            own_reading("ビール二ください。", "ビール{二|ふた}つください。"),
            "",
            "a corrected line is not the learner's"
        );
        assert_eq!(own_reading("はい。", "はい。"), "");
        assert_eq!(own_reading("何を食べますか。", ""), "");
    }
}
