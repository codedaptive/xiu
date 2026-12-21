// codechi:test zit
#[path = "support/bounded_within.rs"]
mod bounded_within;
#[path = "support/run_held.rs"]
mod run_held;
#[path = "support/run_worker.rs"]
mod run_worker;

use run_held::run_held;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[test]
fn timed_out_call_runs_nothing_later() {
    const VAR: &str = "TING_TIMEOUT_MARKER";
    const CHILD_LINE: &str = "ting timeout child started";
    if let Some(marker) = std::env::var_os(VAR) {
        println!("{CHILD_LINE}");
        bounded_within::bounded_within(Duration::from_millis(300), "sleep 2 s", move || {
            std::thread::sleep(Duration::from_secs(2));
            std::fs::write(marker, b"late work").unwrap();
        });
        std::thread::sleep(Duration::from_secs(3));
        return;
    }

    let marker = std::env::temp_dir().join(format!(
        "ting-timeout-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let repo = marker.with_extension("repo");
    let output = run_worker::run_worker(
        "timed_out_call_runs_nothing_later",
        &[(VAR, marker.as_os_str()), ("TING_TEST_REPO", repo.as_os_str())],
        Duration::from_secs(60),
    )
    .unwrap();
    let marker_exists = marker.exists();
    if marker_exists {
        std::fs::remove_file(&marker).unwrap();
    }
    assert_eq!(output.status.code(), Some(124));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("sleep 2 s did not answer within 300ms"));
    assert!(stderr.contains(&format!("kept repository folder {}", repo.display())));
    assert!(String::from_utf8_lossy(&output.stdout).contains(CHILD_LINE));
    assert!(!marker_exists);
}
