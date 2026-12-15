use super::System;
pub(super) fn system() -> Result<System, String> {
    let janise = std::env::current_exe().map_err(|e| format!("cannot locate janise: {e}"))?;
    Ok(System { janise })
}
