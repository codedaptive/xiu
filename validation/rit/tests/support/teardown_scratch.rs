use std::path::Path;

pub fn teardown_scratch(scratch: &Path, state: &Path) -> Result<(), String> {
    super::check_scratch::check_scratch(scratch, state)?;
    let report = ting::teardown_state_dir(state);
    match report.stop {
        Some(Ok(output)) if !output.status.success() => return Err(format!(
            "private ccting daemon --stop failed: {}: {}",
            output.status, String::from_utf8_lossy(&output.stderr)
        )),
        Some(Err(error)) => return Err(error),
        _ => (),
    }
    if !report.remaining.is_empty() {
        return Err(format!("markers still present: {}; folder kept", report.remaining.join(", ")));
    }
    report.removed?;
    if state.exists() {
        return Err("private Ting scratch was not removed".to_string());
    }
    if std::fs::read(scratch.join("outside-state")).map_err(|error| error.to_string())?
        != b"outside state stays intact"
    {
        return Err("cleanup changed the sentinel outside Ting state".to_string());
    }
    super::check_scratch::check_scratch(scratch, scratch)?;
    std::fs::remove_dir_all(scratch).map_err(|error| error.to_string())
}
