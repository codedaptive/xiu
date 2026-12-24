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
        let markers: Vec<_> = report.remaining.iter().map(|name| describe_marker(folder, name)).collect();
        problems.push(format!("markers still present: {}; folder kept", markers.join(", ")));
    }
    if let Err(message) = &report.removed {
        problems.push(message.clone());
    }
    if problems.is_empty() {
        return None;
    }
    Some(format!("failed to clean up {}: {}", folder.display(), problems.join("; ")))
}

fn describe_marker(folder: &Path, name: &str) -> String {
    match std::fs::read_to_string(folder.join(name)) {
        Ok(text) => format!("{name} holds {text:?}"),
        Err(error) => format!("{name} unreadable: {error}"),
    }
}
