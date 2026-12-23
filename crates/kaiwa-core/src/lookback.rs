//! What the learner managed alone in a finished talk (/LF608/), for the look back at its end.

use crate::progress::{XpReason, turn_xp};
use crate::session::{TurnRecord, counted};

/// How many sentences the look back shows.
const SHOWN: usize = 3;

/// The learner's sentences that worked without help, in the order they were said: understood,
/// no help on screen before it, not misheard, no mistake counted ("also possible" is none) and
/// more than a word or stock phrase. Of more than [`SHOWN`] the longest stay.
pub fn unaided(turns: &[TurnRecord]) -> Vec<&TurnRecord> {
    let mut earlier: Vec<&str> = Vec::new();
    let mut good: Vec<(usize, &TurnRecord)> = Vec::new();
    for t in turns {
        if managed(t, &earlier) {
            good.push((good.len(), t));
        }
        earlier.push(&t.learner);
    }

    // The longest, then back into the order said.
    good.sort_by_key(|(_, t)| std::cmp::Reverse(crate::norm(&t.learner).chars().count()));
    good.truncate(SHOWN);
    good.sort_by_key(|(said, _)| *said);
    good.into_iter().map(|(_, t)| t).collect()
}

/// Whether the turn counts; `earlier` are the learner's lines before it. A gap in the
/// analysis (`incomplete`) may hide a mistake.
fn managed(t: &TurnRecord, earlier: &[&str]) -> bool {
    if !t.understood || t.helped || t.from_help || t.misrecognized || t.incomplete {
        return false;
    }
    if counted(t).iter().any(|c| !c.also_possible) {
        return false;
    }

    // The same reasons as for the points (/LF603/); typing is no lesser success.
    matches!(
        turn_xp(&t.learner, t.input, earlier, t.from_help).1,
        None | Some(XpReason::Typed)
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use kaiwa_ai::Correction;
    use kaiwa_ai::mock::MockProvider;

    use super::*;
    use crate::{Amount, Input, Lang, Scenario, Session};

    fn turn(text: &str) -> TurnRecord {
        TurnRecord {
            learner: text.into(),
            understood: true,
            ..Default::default()
        }
    }

    fn correction(also_possible: bool) -> Correction {
        serde_json::from_value(serde_json::json!({
            "kind": "particle", "severity": "wrong", "original": "を", "better": "が",
            "explanation": "", "also_possible": also_possible,
        }))
        .unwrap()
    }

    fn said_alone(turns: &[TurnRecord]) -> Vec<&str> {
        unaided(turns).iter().map(|t| t.learner.as_str()).collect()
    }

    #[test]
    fn only_what_worked_alone_counts() {
        let not_understood = TurnRecord {
            understood: false,
            ..turn("ぜんぜんわかりません")
        };
        let read_out = TurnRecord {
            from_help: true,
            helped: false,
            ..turn("コーヒーをください")
        };
        let misheard = TurnRecord {
            misrecognized: true,
            ..turn("えきはどこですか")
        };
        let gaps = TurnRecord {
            incomplete: true,
            ..turn("きっぷをかいます")
        };
        let wrong = TurnRecord {
            corrections: vec![correction(false)],
            ..turn("コーヒーを好きです")
        };
        let turns = [
            not_understood,
            read_out,
            misheard,
            gaps,
            wrong,
            turn("はい"),
            turn("そうですね"),
            turn("東京に住んでいます"),
            turn("東京に住んでいます。"),
        ];

        assert_eq!(said_alone(&turns), ["東京に住んでいます"]);
    }

    #[test]
    fn an_alternative_or_a_disputed_correction_is_no_mistake() {
        let also = TurnRecord {
            corrections: vec![correction(true)],
            ..turn("あしたは行きます")
        };
        let disputed = TurnRecord {
            corrections: vec![correction(false)],
            disputed: vec!["が".into()],
            input: Input::Typed,
            ..turn("きょうは休みです")
        };

        assert_eq!(said_alone(&[also, disputed]).len(), 2);
    }

    #[test]
    fn of_many_the_longest_three_in_the_order_said() {
        let turns = [
            turn("ドイツから来ました"),
            turn("元気です"),
            turn("毎朝コーヒーを飲んでいます"),
            turn("仕事はエンジニアです"),
        ];

        assert_eq!(
            said_alone(&turns),
            [
                "ドイツから来ました",
                "毎朝コーヒーを飲んでいます",
                "仕事はエンジニアです"
            ]
        );
        assert_eq!(said_alone(&[]), [""; 0]);
    }

    fn talk() -> Session {
        let scenario = include_str!("../../../data/scenarios/n5-02-jikoshoukai.json");
        let answers = include_str!("../../../qa/fixtures/n5-02-jikoshoukai.json");
        Session::new(
            Scenario::from_json(scenario).unwrap(),
            Arc::new(MockProvider::from_json(answers).unwrap()),
            Amount::Little,
            Lang::De,
        )
    }

    /// /LF608/: a hint shown before the sentence is help, even when only the keyword was.
    #[test]
    fn a_sentence_after_a_hint_is_not_unaided() {
        let said = "マラです。よろしくおねがいします。";
        let mut s = talk();
        s.help().unwrap();
        s.turn(said, Input::Spoken).unwrap();
        s.turn("ドイツのハンブルクから来ました。", Input::Spoken)
            .unwrap();
        assert_eq!(said_alone(s.turns()), ["ドイツのハンブルクから来ました。"]);

        let mut s = talk();
        s.help().unwrap();
        s.help().unwrap();
        s.turn(said, Input::Spoken).unwrap();
        assert!(said_alone(s.turns()).is_empty());

        // Another goal in between does not make the hinted one unaided.
        let mut s = talk();
        s.help().unwrap();
        s.turn("ドイツのハンブルクから来ました。", Input::Spoken)
            .unwrap();
        s.turn(said, Input::Spoken).unwrap();
        assert!(said_alone(s.turns()).is_empty());
    }
}
