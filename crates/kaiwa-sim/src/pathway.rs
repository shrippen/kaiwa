//! The learning path as a way (/LF600/, /LF119/), checked on the backend's view.

use std::path::Path;

use anyhow::Result;
use kaiwa_backend::{Backend, views};

use crate::profile::temp_dir;

/// /LF600/, /LF119/: the path view is a way. Each level has its header and progress, every
/// locked unit is folded and names its condition, and every talk on the path names a place
/// whose image is in the app's assets.
pub(crate) fn check(root: &Path) -> Result<Option<String>> {
    let dir = temp_dir("path-way");
    let b = Backend::open_at(dir.join("mara.kaiwa"), false)?;
    let levels = views::path(&b)?;
    for level in levels.as_array().into_iter().flatten() {
        let units = level["units"].as_array().into_iter().flatten();
        for u in units {
            let id = &u["id"];
            let locked = u["state"] == "locked";
            if locked && (u["folded"] != true || u["note"].as_str().is_none_or(str::is_empty)) {
                return Ok(Some(format!(
                    "{id}: locked but not folded with a condition"
                )));
            }
            for s in u["scenarios"].as_array().into_iter().flatten() {
                let Some(place) = s["place"].as_str() else {
                    return Ok(Some(format!("{}: no place", s["id"])));
                };
                if !root.join(format!("app/assets/places/{place}.svg")).exists() {
                    return Ok(Some(format!("{}: no image for {place}", s["id"])));
                }
            }
        }
        let header = level["header"].as_str().unwrap_or_default();
        if !header.contains(" von ") || !level["progress"].is_number() {
            return Ok(Some(format!("level without header and progress: {header}")));
        }
    }
    Ok(None)
}
