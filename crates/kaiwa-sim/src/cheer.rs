//! The confirmation of a goal reached in a talk (/LF124/), checked on the backend's view.

use anyhow::Result;
use kaiwa_core::Lang;

use crate::run::Outcome;

pub fn check(id: &str) -> Option<Outcome> {
    if id != "mara_goal_cheer" {
        return None;
    }
    Some(match goal_cheer() {
        Ok(None) => Outcome::Pass,
        Ok(Some(why)) => Outcome::Fail(why),
        Err(e) => Outcome::Fail(format!("{e:#}")),
    })
}

/// /LF124/: the goals a talk page gets from the backend carry the character's word for a goal
/// reached (Japanese, in the scenario's register), none of them reached yet at the start. The
/// pulse, the bubble and the tone are tried by `tst_goalchips.qml` (see [`crate::qml`]).
fn goal_cheer() -> Result<Option<String>> {
    // A polite and a casual scenario: the word follows the register.
    for (id, word) in [
        ("n5-02-jikoshoukai", "いいですね！"),
        ("n4-02-kaze", "いいね！"),
    ] {
        let session = crate::talk::open(id, kaiwa_core::Amount::Little)?;
        let goals = kaiwa_backend::summary::goals_view(&session, Lang::De, &[]);
        if goals.is_empty() {
            return Ok(Some(format!("{id}: no goals")));
        }
        if let Some(g) = goals
            .iter()
            .find(|g| g["cheer"] != word || g["done"] != false || g["new"] != false)
        {
            return Ok(Some(format!(
                "{id}: unexpected goal {g}, want the word {word}"
            )));
        }
    }
    Ok(None)
}
