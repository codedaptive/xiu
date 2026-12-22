use super::TeardownReport;
use std::path::Path;

pub fn failure_message(folder: &Path, report: &TeardownReport) -> Option<String> {
    let mut problems = Vec::new();
    match &report.stop {
        Some(Ok(output)) if !output.status.success() => problems.push(format!(
            "ccting daemon --stop exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )),
        Some(Err(message)) => problems.push(message.clone()),
        _ => (),
    }
    if !report.remaining.is_empty() {
        problems.push(format!("markers still present: {}; folder kept", report.remaining.join(", ")));
    }
    if let Err(message) = &report.removed {
        problems.push(message.clone());
    }
    if problems.is_empty() {
        return None;
    }
    Some(format!("failed to clean up {}: {}", folder.display(), problems.join("; ")))
}
