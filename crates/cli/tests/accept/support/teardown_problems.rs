use std::path::Path;

pub fn teardown_problems(home: &Path) -> Vec<String> {
    let folder = home.join(".local/state/ccting");
    let report = ting::teardown_state_dir(&folder);
    let mut problems = Vec::new();
    match report.stop {
        Some(Err(e)) => problems.push(e),
        Some(Ok(out)) if !out.status.success() => {
            problems.push(format!("ccting daemon --stop {}: {}", out.status, String::from_utf8_lossy(&out.stderr)));
        }
        _ => {}
    }
    if !report.remaining.is_empty() {
        problems.push(format!(
            "failed to clean up {}: markers still present: {}; folder kept",
            folder.display(),
            report.remaining.join(", ")
        ));
    }
    problems
}
