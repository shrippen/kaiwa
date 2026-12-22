//! The review round's check (/LF230/, D-7) and the words page's (/LF611/, F-7).

use anyhow::Result;
use kaiwa_backend::{TempBackend, views, wordlist};
use serde_json::Value;

/// /LF230/, D-7: the backend counts a review round. The total stays while the learner answers,
/// each saved answer moves "done" by one, "right" counts the firm ones, the round is finished
/// when nothing is left, and leaving its result starts the next round at zero.
/// `tst_review.qml` tries what the page shows of it.
pub fn review_round() -> Result<Option<String>> {
    // The demo's items fall due by the real clock.
    let now = kaiwa_backend::now();
    let b = TempBackend::new("sim-ui-review-round", true)?;
    let items = views::review(&b, now, 10)?;
    let items = items.as_array().cloned().unwrap_or_default();
    if items.len() < 2 {
        return Ok(Some("the demo has fewer than two due items".into()));
    }
    let round = || b.review_round(now, "");
    let total = round()?["total"].clone();
    let mut found = Vec::new();
    let mut firm = 0;
    for (n, item) in items.iter().enumerate() {
        let text = item["text"].as_str().unwrap_or_default();
        // The first answer is wrong, the others are the item itself.
        let said = if n == 0 { "" } else { text };
        let v: Value = b.answer_review(text, said, false, now);
        firm += usize::from(v["right"] == true);
        let r = round()?;
        if r["done"] != n + 1 || r["right"] != firm || r["total"] != total {
            found.push(format!(
                "after answer {}: {r}, wanted right {firm}, total {total}",
                n + 1
            ));
        }
    }
    let r = round()?;
    found.extend((r["finished"] != true).then(|| format!("round not finished at the end: {r}")));
    b.close_round(now);
    let r = round()?;
    let goes_on = r["done"] != 0 || r["finished"] != false;
    found.extend(goes_on.then(|| format!("the round goes on after its result was left: {r}")));
    Ok((!found.is_empty()).then(|| found.join("; ")))
}

fn texts(v: &Value) -> Vec<String> {
    let rows = v.as_array().cloned().unwrap_or_default();
    let mut t: Vec<String> = rows
        .iter()
        .filter_map(|r| r["text"].as_str().map(String::from))
        .collect();
    t.sort();
    t
}

/// /LF611/, F-7: the words page lists every word of the review; firm and unsure split them
/// without remainder; a search finds the kanji and the reading; "review these" starts a round of
/// exactly the shown words, which counts only them and ends when the review is left.
/// `tst_words.qml` tries what the page does with it.
pub fn words() -> Result<Option<String>> {
    let now = kaiwa_backend::now();
    let b = TempBackend::new("sim-ui-words", true)?;
    let all = texts(&wordlist::words(&b, now, "all", "")?);
    if all.len() < 2 {
        return Ok(Some("the demo has fewer than two words".into()));
    }
    let mut found = Vec::new();
    let mut split = texts(&wordlist::words(&b, now, "sure", "")?);
    split.extend(texts(&wordlist::words(&b, now, "unsure", "")?));
    split.sort();
    found.extend((split != all).then(|| "sure and unsure do not split all words".to_string()));

    // The first word, by its text.
    let first = all[0].clone();
    let hit = texts(&wordlist::words(&b, now, "all", &first)?);
    found.extend((!hit.contains(&first)).then(|| format!("a search for {first} misses it")));

    let n = b.review_these(now, "all", &first)?;
    let round = texts(&views::review(&b, now, 50)?);
    found.extend(
        (round != hit || n != hit.len())
            .then(|| format!("the round holds {round:?}, the search showed {hit:?}")),
    );
    let r = b.review_round(now, "")?;
    found.extend((r["total"] != hit.len()).then(|| format!("the round counts {r}")));

    b.end_review_pick();
    let after = texts(&views::review(&b, now, 50)?);
    found.extend(
        (after == round && round.len() < all.len())
            .then(|| "the round stays after leaving the review".to_string()),
    );
    Ok((!found.is_empty()).then(|| found.join("; ")))
}
