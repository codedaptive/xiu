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
    let scratch = base.join(format!(
        "xiu-rit-state-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&scratch).expect("create owned RIT scratch");
    let scratch = scratch.canonicalize().unwrap();
    let state = scratch.join("ting");
    let home = scratch.join("home");
    std::fs::create_dir(&state).expect("create private Ting state");
    std::fs::create_dir(&home).expect("create private Ting home");
    std::fs::write(scratch.join("outside-state"), b"outside state stays intact").unwrap();
    let output = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", test_name, "--nocapture", "--format=pretty", "--color=never"])
        .env(CHILD, test_name)
        .envs(["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"].map(|key| (key, &home)))
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("CCTING_STATE_DIR", &state)
        .output();
    let mut problems: Vec<_> = super::teardown_scratch::teardown_scratch(&scratch, &state)
        .err().into_iter().collect();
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
    assert!(problems.is_empty(), "{}: {}", scratch.display(), problems.join("; "));
    println!("RIT scratch closed and removed: {}", scratch.display());
}
