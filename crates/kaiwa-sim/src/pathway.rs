//! The learning path as a neighbourhood (/LF600/, /LF119/), checked on the backend's view.

use anyhow::Result;
use kaiwa_backend::{Backend, views};

use crate::profile::temp_dir;

/// /LF600/, /LF119/: each level has its header and progress, every locked unit names its
/// condition, and every unit names the face and the place of its next talk. That the place is
/// drawn is checked in the app's tests.
pub(crate) fn check() -> Result<Option<String>> {
    let dir = temp_dir("path-way");
    let b = Backend::open_at(dir.join("mara.kaiwa"), false)?;
    let levels = views::path(&b)?;
    for level in levels.as_array().into_iter().flatten() {
        let units = level["units"].as_array().into_iter().flatten();
        for u in units {
            let id = &u["id"];
            if u["state"] == "locked" && u["note"].as_str().is_none_or(str::is_empty) {
                return Ok(Some(format!("{id}: locked without a condition")));
            }
            if u["place"].as_str().is_none() || u["face"].as_str().is_none() {
                return Ok(Some(format!("{id}: no place or face")));
            }
        }
        let header = level["header"].as_str().unwrap_or_default();
        if !header.contains(" von ") || !level["progress"].is_number() {
            return Ok(Some(format!("level without header and progress: {header}")));
        }
    }
    Ok(None)
}
