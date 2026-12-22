//! Acceptance item A26: MOOT-aware mode.

#![cfg(unix)]

use crate::support::{parse, scratch_env, sha256_hex, Item, Scratch};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

const FILE: &str = "private.rs";
const CONTENT: &str = "fn original_secret() {}\n";
const OLD: &str = "missing_secret_text";
const NEW: &str = "replacement_secret_text";

fn executable(path: &Path, script: &str) {
    fs::write(path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(s: &Scratch, bin: &Path, record: &Path, mode: Option<&str>, behavior: &str, old: &str) -> Output {
    let Some(program) = option_env!("CARGO_BIN_EXE_ccxiu") else { panic!("ccxiu was not built") };
    let mut cmd = Command::new(program);
    scratch_env(&mut cmd, s.home());
    cmd.current_dir(s.repo())
        .args(["--json", "--repo"])
        .arg(s.repo())
        .args(["edit-file", FILE, "--old-string", old, "--new-string", NEW])
        .env("PATH", bin)
        .env("MOOT_RECORD", record)
        .env("MOOT_BEHAVIOR", behavior)
        .env("TING_CALLS", s.home().join("ting-calls"))
        .env("CODECHI_NO_COLOR", "1")
        .env_remove("CCXIU_MOOT")
        .env_remove("CODETEAM_SESSION")
        .env_remove("CCXIU_TOKENS_SAVED")
        .env_remove("CODETEAM_ZONE_WALLS")
        .env_remove("CODECHI_REPO")
        .env_remove("CODECHI_FORMAT")
        .env_remove("XIU_TEST_STOP_AFTER");
    if let Some(value) = mode {
        cmd.env("CCXIU_MOOT", value);
    }
    cmd.output().unwrap()
}

fn case(name: &str) {
    let s = Scratch::new(name);
    s.write(FILE, CONTENT.as_bytes());
    let bin = s.empty_dir("bin");
    let record = s.home().join("moot-calls");
    executable(&bin.join("mootx01"), r##"#!/bin/sh
printf '%s\n' "$@" >> "$MOOT_RECORD"
printf '%s\n' '---' >> "$MOOT_RECORD"
case "$MOOT_BEHAVIOR" in
  fail) exit 1 ;;
  hang) exec /bin/sleep 30 ;;
esac
exit 0
"##);
    executable(&bin.join("ccting"), r##"#!/bin/sh
printf '%s\n' "$1" >> "$TING_CALLS"
case "$1" in
  --version) exit 0 ;;
  --help) printf 'Commands:\n  symbol\n  symbols-in\n  parse-check\n  changed\n';;
  parse-check) /bin/cat > /dev/null; printf '%s\n' '{"parses":true}' ;;
  changed) printf '%s\n' '{"accepted":["private.rs"],"refused":[]}' ;;
  *) exit 1 ;;
esac
"##);

    if name == "config-override" {
        let config = s.home().join(".config/ccxiu");
        fs::create_dir_all(&config).unwrap();
        fs::write(config.join("config.toml"), "moot = true\n").unwrap();
    }
    let baseline = if matches!(name, "fail" | "hang") {
        let start = Instant::now();
        let output = run(&s, &bin, &record, Some("0"), "ok", OLD);
        Some((output, start.elapsed()))
    } else {
        None
    };
    let (mode, behavior, old) = match name {
        "off" => (None, "ok", OLD),
        "config-override" => (Some("0"), "ok", OLD),
        "clean" => (Some("1"), "ok", "original_secret"),
        "fail" => (Some("1"), "fail", OLD),
        "hang" => (Some("1"), "hang", OLD),
        _ => (Some("1"), "ok", OLD),
    };
    let start = Instant::now();
    let result = run(&s, &bin, &record, mode, behavior, old);
    let elapsed = start.elapsed();
    assert_eq!(result.status.code(), Some(if name == "clean" { 0 } else { 1 }), "{name}");
    if let Some((baseline, baseline_elapsed)) = baseline {
        assert_eq!(baseline.status.code(), Some(1), "{name}: baseline");
        assert_eq!(result.stdout, baseline.stdout, "{name}: answer changed");
        if name == "hang" {
            const PROCESS_START_AND_KILL_ALLOWANCE: Duration = Duration::from_secs(2);
            assert!(
                elapsed < baseline_elapsed + Duration::from_secs(5) + PROCESS_START_AND_KILL_ALLOWANCE,
                "hang took {elapsed:?}, mode-off baseline took {baseline_elapsed:?}"
            );
        }
    }
    if name != "clean" {
        assert_eq!(s.read(FILE), CONTENT.as_bytes(), "{name}: file changed");
    }
    let calls = fs::read_to_string(&record).unwrap_or_default();
    if matches!(name, "off" | "config-override" | "clean") {
        assert!(calls.is_empty(), "{name}: unexpected MOOT call: {calls}");
        if name == "clean" {
            let ting = fs::read_to_string(s.home().join("ting-calls")).unwrap();
            assert!(ting.lines().any(|line| line == "parse-check"), "parse check was not run: {ting}");
            assert!(ting.lines().any(|line| line == "changed"), "Ting was not told: {ting}");
            assert_eq!(s.read(FILE), b"fn replacement_secret_text() {}\n");
        }
        return;
    }
    let args: Vec<&str> = calls.lines().collect();
    assert_eq!(args.len(), 16, "{name}: expected exactly one call, got {calls:?}");
    if name != "refused" {
        return;
    }
    let hash = sha256_hex(s.repo().to_str().unwrap().as_bytes());
    let id = &hash[..16];
    assert_eq!(args[..4], ["query", "file_memory", "--json", "--content"]);
    let (subject, location) = (format!("ccxiu {id}"), format!("tools/ccxiu/{id}"));
    assert_eq!(args[5..], ["--subject", subject.as_str(), "--location", location.as_str(),
        "--kind", "structured_json", "--sensitivity", "normal", "--exportability", "private", "---"]);
    let memory = parse(args[4]).expect("MOOT content JSON");
    for (key, expected) in [("tool", "ccxiu"), ("repository", id), ("verb", "edit-file"),
        ("outcome", "refused"), ("kind", "old_text_not_found")] {
        assert_eq!(memory.get(key).and_then(Value::as_str), Some(expected), "{key}");
    }
    for (key, expected) in [("format", 1), ("exit", 1), ("files", 0), ("recovered", 0)] {
        assert_eq!(memory.get(key).and_then(Value::as_i64), Some(expected), "{key}");
    }
    let answer = parse(std::str::from_utf8(&result.stdout).unwrap()).expect("answer JSON");
    let reason = answer.get("reason").and_then(Value::as_str).expect("refusal reason");
    for secret in [FILE, s.path(FILE).to_str().unwrap(), OLD, NEW, CONTENT.trim(), reason] {
        assert!(!calls.contains(secret), "MOOT arguments exposed {secret:?}");
    }
}

#[test]
#[ignore]
fn a26_moot_aware() {
    let _item = Item::new("A26", "MOOT-aware mode");
    let mut failed = Vec::new();
    for name in ["off", "config-override", "refused", "clean", "fail", "hang"] {
        if std::panic::catch_unwind(|| case(name)).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}
