use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn with_ccting_state(test_name: &str, check: impl FnOnce()) {
    const CHILD: &str = "XIU_RIT_CCTING_CHILD";
    if std::env::var(CHILD).as_deref() == Ok(test_name) {
        assert!(std::env::var_os("CCTING_STATE_DIR").is_some());
        check();
        return;
    }

    #[cfg(unix)]
    let base = std::path::PathBuf::from("/tmp");
    #[cfg(not(unix))]
    let base = std::env::temp_dir();
    let state = base.join(format!(
        "xiu-rit-state-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&state).expect("create private Ting state");
    let output = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", test_name, "--nocapture", "--format=pretty", "--color=never"])
        .env(CHILD, test_name)
        .env("CCTING_STATE_DIR", &state)
        .output();
    let report = ting::teardown_state_dir(&state);
    let mut problems = Vec::new();
    match report.stop {
        Some(Ok(output)) if !output.status.success() => problems.push(format!(
            "private ccting daemon --stop failed: {}: {}",
            output.status, String::from_utf8_lossy(&output.stderr)
        )),
        Some(Err(error)) => problems.push(error),
        _ => (),
    }
    if !report.remaining.is_empty() {
        problems.push(format!("markers still present: {}; folder kept", report.remaining.join(", ")));
    }
    if let Err(error) = report.removed {
        problems.push(error);
    }
    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            print!("{stdout}");
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
            if !output.status.success() {
                problems.push(format!("isolated RIT failed: {}", output.status));
            }
            let named_result = format!("test {test_name} ... ok");
            if !stdout.lines().any(|line| line == named_result)
                || !stdout.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;"))
            {
                problems.push(format!("isolated RIT did not run one passing test named {test_name}"));
            }
        }
        Err(error) => problems.push(format!("could not run isolated RIT: {error}")),
    }
    assert!(problems.is_empty(), "{}: {}", state.display(), problems.join("; "));
}
