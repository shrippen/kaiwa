//! The checks of the look (/LL301/).

use anyhow::Result;

/// /LL301/: a new profile starts in Kante; a stored choice of another style stays.
pub fn style_default() -> Result<Option<String>> {
    let b = kaiwa_backend::TempBackend::new("style-default", false)?;
    let got = b.profile()?.style;
    if got != kaiwa_store::STYLE_KANTE {
        return Ok(Some(format!("a new profile starts in style {got}")));
    }
    let mut p = b.profile()?;
    p.style = 0;
    b.seed().set_profile(&p)?;
    let got = b.profile()?.style;
    Ok((got != 0).then(|| format!("a chosen System style became {got}")))
}
