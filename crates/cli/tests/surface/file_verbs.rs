// codechi:test zit
use super::sha256;
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::process::Command;

fn invoke(s: &Scratch, json: bool, args: &[&str]) -> std::process::Output {
    let mut command = s.command();
    if json { command.arg("--json"); }
    command.arg("--repo").arg(&s.repo).args(args).output().unwrap()
}

fn check(output: &std::process::Output, code: i32, outcome: Option<&str>, json: bool) -> Option<Value> {
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(code), "stdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&output.stderr));
    if let Some(outcome) = outcome {
        if json {
            let answer = serde_json::from_str::<Value>(stdout).expect("JSON answer");
            assert_eq!(answer.get("outcome").expect("outcome in answer"), &json!(outcome));
            return Some(answer);
        } else {
            assert!(stdout.lines().last().unwrap_or("").starts_with("next: "), "{stdout}");
        }
    }
    None
}

#[cfg(unix)]
fn bounded_output(command: &mut Command, root: &std::path::Path, verb: &str) -> std::process::Output {
    use std::time::{Duration, Instant};

    let stdout = root.join(format!("{verb}-stdout"));
    let stderr = root.join(format!("{verb}-stderr"));
    let mut child = command.stdout(fs::File::create(&stdout).unwrap())
        .stderr(fs::File::create(&stderr).unwrap()).spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("{verb} did not exit before the deadline");
        }
        if let Some(status) = child.try_wait().unwrap() {
            return std::process::Output { status, stdout: fs::read(stdout).unwrap(), stderr: fs::read(stderr).unwrap() };
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(unix)]
#[test]
fn fifo_target_is_path_refused() {
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};

    let s = Scratch::new();
    assert!(Command::new("mkfifo").current_dir(&s.repo).arg("fifo").status().unwrap().success());
    let root = s.repo.parent().unwrap();
    let script = root.join("empty-path/mootx01");
    fs::write(&script, "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$MOOT_RECORD\"\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let base_hash = sha256::sha256_hex(b"old");
    for args in [
        vec!["write", "fifo", "--content", "new\n", "--base-hash", &base_hash],
        vec!["edit-file", "fifo", "--old-string", "old", "--new-string", "new"],
    ] {
        let record = root.join(format!("moot-{}", args[0]));
        let output = bounded_output(s.command().env("CCXIU_MOOT", "1").env("MOOT_RECORD", &record)
            .env_remove("XIU_TEST_STOP_AFTER").arg("--json").arg("--repo").arg(&s.repo)
            .args(&args), root, args[0]);
        let answer = check(&output, 1, Some("refused"), true).expect("JSON answer");
        assert_eq!(answer.get("reason").expect("reason in answer"), &json!("fifo: is not a regular file"), "{answer}");
        assert!(fs::symlink_metadata(s.repo.join("fifo")).unwrap().file_type().is_fifo());
        let calls = fs::read_to_string(record).unwrap();
        let recorded: Vec<_> = calls.lines().collect();
        assert_eq!(&recorded[..4], ["query", "file_memory", "--json", "--content"]);
        let content: serde_json::Value = serde_json::from_str(recorded[4]).unwrap();
        assert_eq!(content.get("kind").expect("kind in content"), &json!("path_refused"));
    }
}

#[cfg(unix)]
fn disk_relative_file(args: &[&str]) {
    use std::os::unix::fs::PermissionsExt;

    let s = Scratch::new();
    fs::create_dir(s.repo.join("a")).unwrap();
    let file = s.repo.join("a/locked.txt");
    fs::write(&file, b"old\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    let error = match fs::read(&file) {
        Err(error) => error,
        Ok(_) => {
            fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
            panic!("mode-000 file is readable here (running as root)");
        }
    };
    let output = s.command().arg("--json").arg("--repo").arg(&s.repo)
        .args(args).output();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let output = output.unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(5), "{text}");
    let result: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(result["outcome"], "failed");
    assert_eq!(fs::read(&file).unwrap(), b"old\n");
    let reason = result["reason"].as_str().unwrap();
    assert!(reason.starts_with("could not read a/locked.txt:"), "{reason}");
    assert!(!reason.contains(s.repo.to_str().unwrap()), "{reason}");
    assert_eq!(reason, format!("could not read a/locked.txt: {error}"));
}

#[cfg(unix)]
macro_rules! disk_relative_file_rows {
    ($($name:ident => [$($arg:expr),*]),* $(,)?) => {
        $(#[test] fn $name() { disk_relative_file(&[$($arg),*]); })*
    };
}

#[cfg(unix)]
disk_relative_file_rows! {
    disk_relative_write => ["write", "a/locked.txt", "--content", "new"],
    disk_relative_edit_file => [
        "edit-file", "a/locked.txt", "--old-string", "old", "--new-string", "new"
    ],
}

fn files(answer: &Value) -> &[Value] {
    answer.get("files").expect("files in answer").as_array().expect("files array")
}

fn reason_text(answer: &Value) -> &str {
    answer.get("reason").expect("reason in answer").as_str().expect("reason string")
}

fn hash(answer: &Value) -> String {
    files(answer)[0].get("new_hash").expect("new_hash in file")
        .as_str().expect("new_hash string").to_owned()
}

#[derive(Clone, Copy)]
enum Case { Stale, LfToCrlf, CrlfToLf, AbsentExisting, AbsentNew, DryRun, NotFound, Twice, Empty, ReplaceAll, Missing, AbsentEdit, Parent, Absolute, NoTing }

fn file_case(case: Case) {
    for json in [true, false] {
        let s = Scratch::new();
        let root = s.repo.parent().unwrap();
        let outside = root.join("outside.txt");
        fs::write(&outside, "outside\n").unwrap();
        let initial = match case {
            Case::LfToCrlf => "one\r\ntwo\r\n",
            Case::CrlfToLf => "one\ntwo\n",
            Case::Twice | Case::ReplaceAll => "old old\n",
            _ => "old\n",
        };
        if !matches!(case, Case::AbsentNew | Case::Missing) { fs::write(s.repo.join("a.txt"), initial).unwrap(); }
        let absolute = outside.to_str().unwrap();
        let path = match case { Case::Parent => "../outside.txt", Case::Absolute => absolute, _ => "a.txt" };
        let old = match case { Case::NotFound => "missing", Case::Empty => "", Case::LfToCrlf => "one\ntwo", Case::CrlfToLf => "one\r\ntwo", _ => "old" };
        let new = match case { Case::LfToCrlf => "three\nfour", Case::CrlfToLf => "three\r\nfour", _ => "new" };
        let mut args = if matches!(case, Case::AbsentExisting | Case::AbsentNew) {
            vec!["write", path, "--content", "new\n", "--base-hash", "absent"]
        } else {
            vec!["edit-file", path, "--old-string", old, "--new-string", new]
        };
        let wrong_hash = sha256::sha256_hex(b"wrong");
        match case {
            Case::Stale => args.extend(["--base-hash", &wrong_hash]),
            Case::AbsentEdit => args.extend(["--base-hash", "absent"]),
            Case::DryRun => args.push("--dry-run"),
            Case::ReplaceAll => args.push("--replace-all"),
            _ => {}
        }
        let (code, outcome, expected) = match case {
            Case::Stale => (4, Some("stale"), initial),
            Case::AbsentExisting | Case::NotFound | Case::Twice | Case::Empty | Case::Parent | Case::Absolute => (1, Some("refused"), initial),
            Case::Missing => (1, Some("refused"), initial),
            Case::AbsentEdit => (2, None, initial),
            Case::DryRun => (0, Some("planned"), initial),
            Case::LfToCrlf => (0, Some("written"), "three\r\nfour\r\n"),
            Case::CrlfToLf => (0, Some("written"), "three\nfour\n"),
            Case::ReplaceAll => (0, Some("written"), "new new\n"),
            _ => (0, Some("written"), "new\n"),
        };
        let output = invoke(&s, json, &args);
        let answer = check(&output, code, outcome, json);
        if matches!(case, Case::AbsentEdit) {
            assert!(String::from_utf8_lossy(&output.stderr).contains("absent"), "{:?}", output);
        }
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        if matches!(case, Case::AbsentExisting) { assert_reason(stdout, answer.as_ref(), "a.txt already exists"); }
        if matches!(case, Case::Missing) { assert!(stdout.contains("a.txt"), "{stdout}"); }
        if matches!(case, Case::NoTing) { assert!(stdout.contains("not run"), "{stdout}"); }
        if !matches!(case, Case::Missing) { assert_eq!(fs::read_to_string(s.repo.join("a.txt")).unwrap(), expected); }
        assert_eq!(fs::read_to_string(outside).unwrap(), "outside\n");
        if json && matches!(case, Case::LfToCrlf | Case::CrlfToLf | Case::AbsentNew | Case::DryRun | Case::NoTing) {
            let answer = answer.as_ref().expect("JSON answer");
            if matches!(case, Case::LfToCrlf | Case::CrlfToLf) {
                let eol = if matches!(case, Case::LfToCrlf) { "crlf" } else { "lf" };
                assert_eq!(files(answer)[0].get("eol").expect("eol in file"), &json!(eol));
            }
            let bytes = if matches!(case, Case::DryRun) { b"new\n".as_slice() } else { expected.as_bytes() };
            assert_eq!(hash(answer), sha256::sha256_hex(bytes));
            if matches!(case, Case::NoTing) { assert!(reason_text(answer).contains("not run")); }
        }
    }
}

macro_rules! rows {
    ($($name:ident => $case:ident),* $(,)?) => { $(#[test] fn $name() { file_case(Case::$case); })* };
}
rows! {
    stale_hash => Stale, lf_on_crlf => LfToCrlf, crlf_on_lf => CrlfToLf,
    absent_existing => AbsentExisting, absent_new => AbsentNew, dry_run => DryRun,
    old_not_found => NotFound, old_ambiguous => Twice, old_empty => Empty,
    replace_all => ReplaceAll, missing_file => Missing, edit_absent_hash => AbsentEdit,
    parent_path => Parent, absolute_path => Absolute, no_ting => NoTing,
}

fn assert_reason(stdout: &str, answer: Option<&Value>, expected: &str) {
    if let Some(answer) = answer {
        assert_eq!(reason_text(answer), expected, "{stdout}");
    } else {
        let line = format!("reason: {expected}");
        assert!(stdout.lines().any(|l| l == line), "{stdout}");
    }
}

fn file_verbs_respect_zone_walls(verb: &str, path: &str, dry_run: bool, code: i32, outcome: &str) {
    for json in [true, false] {
        let s = Scratch::new();
        fs::create_dir(s.repo.join("inside")).unwrap();
        fs::write(s.repo.join("inside/in.txt"), "old\n").unwrap();
        fs::write(s.repo.join("a.txt"), "old\n").unwrap();
        let mut args = if verb == "write" {
            vec![verb, path, "--content", "new\n"]
        } else {
            vec![verb, path, "--old-string", "old", "--new-string", "new"]
        };
        if dry_run { args.push("--dry-run"); }
        let mut command = s.command();
        command.env("CODETEAM_ZONE_WALLS", "inside");
        if json { command.arg("--json"); }
        let output = command.arg("--repo").arg(&s.repo).args(args).output().unwrap();
        let answer = check(&output, code, Some(outcome), json);
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        if code == 1 {
            assert_reason(stdout, answer.as_ref(), "a.txt: outside the zone walls: a.txt");
            if let Some(answer) = &answer { assert!(files(answer).is_empty(), "{stdout}"); }
        }
        assert_eq!(fs::read_to_string(s.repo.join("a.txt")).unwrap(), "old\n");
        assert_eq!(fs::read_to_string(s.repo.join("inside/in.txt")).unwrap(),
            if code == 0 && !dry_run { "new\n" } else { "old\n" });
    }
}

macro_rules! wall_rows {
    ($($name:ident => ($verb:literal, $path:literal, $dry_run:literal, $code:literal, $outcome:literal)),* $(,)?) => {
        $(#[test] fn $name() { file_verbs_respect_zone_walls($verb, $path, $dry_run, $code, $outcome); })*
    };
}
wall_rows! {
    walls_write_outside => ("write", "a.txt", false, 1, "refused"),
    walls_edit_outside => ("edit-file", "a.txt", false, 1, "refused"),
    walls_write_inside => ("write", "inside/in.txt", false, 0, "written"),
    walls_edit_inside => ("edit-file", "inside/in.txt", false, 0, "written"),
    walls_write_outside_dry_run => ("write", "a.txt", true, 1, "refused"),
    walls_edit_outside_dry_run => ("edit-file", "a.txt", true, 1, "refused"),
    walls_write_inside_dry_run => ("write", "inside/in.txt", true, 0, "planned"),
    walls_edit_inside_dry_run => ("edit-file", "inside/in.txt", true, 0, "planned"),
}

#[derive(Clone, Copy)]
enum FolderCase { Write, DryRun, FileParent, OutsideWalls, EditMissing }

fn file_verbs_missing_parents(case: FolderCase, code: i32, outcome: &str, reason: &str) {
    for json in [true, false] {
        let s = Scratch::new();
        if matches!(case, FolderCase::FileParent) { fs::write(s.repo.join("f.txt"), "old\n").unwrap(); }
        if matches!(case, FolderCase::OutsideWalls) { fs::create_dir(s.repo.join("inside")).unwrap(); }
        let path = if matches!(case, FolderCase::FileParent) { "f.txt/a.txt" } else { "missing/a.txt" };
        let mut args = if matches!(case, FolderCase::EditMissing) {
            vec!["edit-file", path, "--old-string", "old", "--new-string", "new"]
        } else {
            vec!["write", path, "--content", "new\n"]
        };
        if matches!(case, FolderCase::DryRun) { args.push("--dry-run"); }
        let mut command = s.command();
        if matches!(case, FolderCase::OutsideWalls) { command.env("CODETEAM_ZONE_WALLS", "inside"); }
        if json { command.arg("--json"); }
        let output = command.arg("--repo").arg(&s.repo).args(args).output().unwrap();
        let answer = check(&output, code, Some(outcome), json);
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        if matches!(case, FolderCase::OutsideWalls) {
            assert_reason(stdout, answer.as_ref(), "missing/a.txt: outside the zone walls: missing/a.txt");
        } else if !reason.is_empty() {
            assert!(stdout.contains(reason), "{stdout}");
            if let Some(answer) = &answer { assert!(reason_text(answer).contains(reason), "{stdout}"); }
        }
        if matches!(case, FolderCase::Write) {
            assert_eq!(fs::read_to_string(s.repo.join(path)).unwrap(), "new\n");
        } else {
            assert!(!s.repo.join("missing").exists());
        }
        if matches!(case, FolderCase::FileParent) {
            assert_eq!(fs::read_to_string(s.repo.join("f.txt")).unwrap(), "old\n");
        }
    }
}

macro_rules! folder_rows {
    ($($name:ident => ($case:ident, $code:literal, $outcome:literal, $reason:literal)),* $(,)?) => {
        $(#[test] fn $name() { file_verbs_missing_parents(FolderCase::$case, $code, $outcome, $reason); })*
    };
}
folder_rows! {
    folders_write => (Write, 0, "written", ""),
    folders_write_dry_run => (DryRun, 0, "planned", ""),
    folders_file_parent => (FileParent, 1, "refused", "is under a file, not a folder"),
    folders_outside_walls => (OutsideWalls, 1, "refused", "outside the zone walls"),
    folders_edit_missing => (EditMissing, 1, "refused", "missing/a.txt does not exist"),
}

#[cfg(unix)]
fn link_inside_walls_written(args: &[&str]) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/target.txt"), "old\n").unwrap();
    std::os::unix::fs::symlink("target.txt", s.repo.join("inside/link.txt")).unwrap();
    let output = s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json")
        .arg("--repo").arg(&s.repo).args(args).output().unwrap();
    check(&output, 0, Some("written"), true);
    assert_eq!(fs::read(s.repo.join("inside/target.txt")).unwrap(), b"new\n");
    assert!(fs::symlink_metadata(s.repo.join("inside/link.txt")).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(s.repo.join("inside/link.txt")).unwrap(), std::path::Path::new("target.txt"));
}

#[cfg(unix)]
macro_rules! link_inside_rows {
    ($($name:ident => [$($arg:expr),*]),* $(,)?) => {
        $(#[test] fn $name() { link_inside_walls_written(&[$($arg),*]); })*
    };
}
#[cfg(unix)]
link_inside_rows! {
    link_inside_walls_written_write => ["write", "inside/link.txt", "--content", "new\n"],
    link_inside_walls_written_edit => ["edit-file", "inside/link.txt", "--old-string", "old", "--new-string", "new"],
}

#[cfg(unix)]
#[test]
fn link_out_of_walls_dry_run_answers_as_real() {
    for (verb, dry_run) in [("write", false), ("write", true), ("edit-file", false), ("edit-file", true)] {
        let s = Scratch::new();
        fs::create_dir(s.repo.join("inside")).unwrap();
        fs::write(s.repo.join("a.txt"), "old\n").unwrap();
        std::os::unix::fs::symlink(s.repo.join("a.txt"), s.repo.join("inside/link.txt")).unwrap();
        let mut args = if verb == "write" {
            vec![verb, "inside/link.txt", "--content", "new\n"]
        } else {
            vec![verb, "inside/link.txt", "--old-string", "old", "--new-string", "new"]
        };
        if dry_run { args.push("--dry-run"); }
        let output = s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json")
            .arg("--repo").arg(&s.repo).args(args).output().unwrap();
        let answer = check(&output, 1, Some("refused"), true).expect("JSON answer");
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        assert!(files(&answer).is_empty(), "{stdout}");
        assert_reason(stdout, Some(&answer), "inside/link.txt: outside the zone walls: a.txt");
        assert_eq!(fs::read_to_string(s.repo.join("a.txt")).unwrap(), "old\n");
        assert!(fs::symlink_metadata(s.repo.join("inside/link.txt")).unwrap().file_type().is_symlink());
    }
}

#[test]
fn hash_chain() {
    let s = Scratch::new();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    let first = invoke(&s, true, &["edit-file", "a.txt", "--old-string", "old", "--new-string", "middle"]);
    let first_hash = hash(&check(&first, 0, Some("written"), true).expect("JSON answer"));
    assert_eq!(first_hash, sha256::sha256_hex(b"middle\n"));
    let second = invoke(&s, true, &["write", "a.txt", "--content", "final\n", "--base-hash", &first_hash]);
    let answer = check(&second, 0, Some("written"), true).expect("JSON answer");
    assert_eq!(hash(&answer), sha256::sha256_hex(b"final\n"));
    assert_eq!(fs::read(s.repo.join("a.txt")).unwrap(), b"final\n");
}

#[cfg(unix)]
#[derive(Clone, Copy)]
enum ResolverCase { Dangling, NestedDangling, LeadsOut, RootFirstLeadsOut }

#[cfg(unix)]
fn resolver_swap_file(verb: &str, case: ResolverCase, dry_run: bool) {
    for json in [true, false] { resolver_swap_file_in(verb, case, dry_run, json); }
}

#[cfg(unix)]
fn resolver_swap_file_in(verb: &str, case: ResolverCase, dry_run: bool, json: bool) {
    use std::os::unix::fs::symlink;
    let s = Scratch::new();
    let outside = s.repo.parent().unwrap().join("outside-dir");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("a.txt"), "old\n").unwrap();
    symlink(&outside, s.repo.join("link")).unwrap();
    symlink(&outside, s.repo.join("out")).unwrap();
    symlink(outside.join("missing"), outside.join("gone")).unwrap();
    symlink(s.repo.join("missing"), s.repo.join("gone")).unwrap();
    fs::create_dir(s.repo.join("d")).unwrap();
    symlink(s.repo.join("missing"), s.repo.join("d/gone")).unwrap();
    symlink(s.repo.join("d"), s.repo.join("a")).unwrap();
    let (path, link) = match case {
        ResolverCase::Dangling => ("gone/x.txt", Some("gone")),
        ResolverCase::NestedDangling => ("a/gone/x.txt", Some("a/gone")),
        ResolverCase::LeadsOut => ("link/a.txt", None),
        ResolverCase::RootFirstLeadsOut => ("out/gone/x.txt", None),
    };
    let mut args = if verb == "write" {
        vec![verb, path, "--content", "new\n"]
    } else {
        vec![verb, path, "--old-string", "old", "--new-string", "new"]
    };
    if dry_run { args.push("--dry-run"); }
    let repo = fs::canonicalize(&s.repo).unwrap();
    let mut command = s.command();
    if json { command.arg("--json"); }
    let output = command.arg("--repo").arg(&repo).args(args).output().unwrap();
    let answer = check(&output, 1, Some("refused"), json);
    let reason = if let Some(link) = link {
        format!("{path}: is under a dangling symlink: {link}")
    } else {
        format!("`{path}` leads out of the repository.")
    };
    assert_reason(std::str::from_utf8(&output.stdout).unwrap(), answer.as_ref(), &reason);
    assert_eq!(fs::read(outside.join("a.txt")).unwrap(), b"old\n");
    assert!(!s.repo.join("missing").exists());
    assert!(!outside.join("missing").exists());
}

#[cfg(unix)]
macro_rules! resolver_swap_file_rows {
    ($($name:ident => ($verb:literal, $case:ident, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { resolver_swap_file($verb, ResolverCase::$case, $dry); })*
    };
}
#[cfg(unix)]
resolver_swap_file_rows! {
    resolver_swap_dangling_write => ("write", Dangling, false),
    resolver_swap_dangling_write_dry => ("write", Dangling, true),
    resolver_swap_dangling_edit => ("edit-file", Dangling, false),
    resolver_swap_dangling_edit_dry => ("edit-file", Dangling, true),
    resolver_swap_dangling_nested_write => ("write", NestedDangling, false),
    resolver_swap_dangling_nested_write_dry => ("write", NestedDangling, true),
    resolver_swap_dangling_nested_edit => ("edit-file", NestedDangling, false),
    resolver_swap_dangling_nested_edit_dry => ("edit-file", NestedDangling, true),
    resolver_swap_leads_out_write => ("write", LeadsOut, false),
    resolver_swap_leads_out_write_dry => ("write", LeadsOut, true),
    resolver_swap_leads_out_edit => ("edit-file", LeadsOut, false),
    resolver_swap_leads_out_edit_dry => ("edit-file", LeadsOut, true),
    root_first_leads_out_write => ("write", RootFirstLeadsOut, false),
    root_first_leads_out_write_dry => ("write", RootFirstLeadsOut, true),
    root_first_leads_out_edit => ("edit-file", RootFirstLeadsOut, false),
    root_first_leads_out_edit_dry => ("edit-file", RootFirstLeadsOut, true),
}

#[cfg(unix)]
fn parse_case(verb: &str, answer: &str, code: i32, outcome: &str, reason: &[&str]) {
    for json in [true, false] {
        let s = Scratch::new();
        fs::write(s.repo.join("a.rs"), "old\n").unwrap();
        let mut command = s.command();
        s.fake_ting(&mut command, answer);
        if json { command.arg("--json"); }
        let args = if verb == "write" {
            vec!["write", "a.rs", "--content", "new\n"]
        } else {
            vec!["edit-file", "a.rs", "--old-string", "old", "--new-string", "new"]
        };
        let output = command.arg("--repo").arg(&s.repo).args(args).output().unwrap();
        check(&output, code, Some(outcome), json);
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        for token in reason { assert!(stdout.contains(token), "{stdout}"); }
        assert_eq!(fs::read(s.repo.join("a.rs")).unwrap(), if code == 0 { b"new\n" } else { b"old\n" });
        assert_eq!(fs::read(s.repo.parent().unwrap().join("ting-input")).unwrap(), b"new\n");
    }
}

#[cfg(unix)]
macro_rules! parse_rows {
    ($($name:ident => ($verb:expr, $answer:expr, $code:expr, $outcome:expr, $reason:expr)),* $(,)?) => {
        $(#[test] fn $name() { parse_case($verb, $answer, $code, $outcome, $reason); })*
    };
}
#[cfg(unix)]
parse_rows! {
    edit_parse_errors => ("edit-file", r#"{"parses":false,"errors":[{"line":7,"col":2,"message":"bad syntax"}]}"#, 1, "refused", &["line 7", "column", "bad syntax"]),
    write_parse_errors => ("write", r#"{"parses":false,"errors":[{"line":7,"col":2,"message":"bad syntax"}]}"#, 1, "refused", &["line 7", "column", "bad syntax"]),
    edit_parse_unsupported => ("edit-file", r#"{"parses":false,"unsupported":"unknown language"}"#, 0, "written", &["not run", "unknown language"]),
    write_parse_unsupported => ("write", r#"{"parses":false,"unsupported":"unknown language"}"#, 0, "written", &["not run", "unknown language"]),
}
#[cfg(unix)]
#[test]
fn symlink_file_outside() {
    use std::os::unix::fs::symlink;
    for json in [true, false] {
        let s = Scratch::new();
        let outside = s.repo.parent().unwrap().join("outside.txt");
        fs::write(&outside, "old\n").unwrap();
        symlink(&outside, s.repo.join("a.txt")).unwrap();
        let output = invoke(&s, json, &["edit-file", "a.txt", "--old-string", "old", "--new-string", "new"]);
        let answer = check(&output, 1, Some("refused"), json);
        assert_reason(std::str::from_utf8(&output.stdout).unwrap(), answer.as_ref(), "`a.txt` leads out of the repository.");
        assert_eq!(fs::read(&outside).unwrap(), b"old\n");
        assert!(fs::symlink_metadata(s.repo.join("a.txt")).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_link(s.repo.join("a.txt")).unwrap(), outside);
    }
}

#[cfg(unix)]
#[test]
fn symlink_dangling() {
    use std::os::unix::fs::symlink;
    for json in [true, false] {
        let s = Scratch::new();
        symlink(s.repo.join("missing.txt"), s.repo.join("a.txt")).unwrap();
        let output = invoke(&s, json, &["edit-file", "a.txt", "--old-string", "old", "--new-string", "new"]);
        check(&output, 1, Some("refused"), json);
        assert!(String::from_utf8_lossy(&output.stdout).contains("cannot be resolved"));
        assert!(!s.repo.join("missing.txt").exists());
        assert!(fs::symlink_metadata(s.repo.join("a.txt")).unwrap().file_type().is_symlink());
    }
}

#[cfg(unix)]
#[test]
fn read_only_directory() {
    use std::os::unix::fs::PermissionsExt;
    for json in [true, false] {
        let s = Scratch::new();
        let dir = s.repo.join("readonly");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("a.txt"), "old\n").unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(dir.join("probe"), "probe").is_ok() {
            fs::remove_file(dir.join("probe")).unwrap();
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
            eprintln!("read_only_directory skipped: the read-only folder is writable anyway (running as root)");
            return;
        }
        let output = invoke(&s, json, &["edit-file", "readonly/a.txt", "--old-string", "old", "--new-string", "new"]);
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        check(&output, 5, Some("failed"), json);
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"old\n");
    }
}

fn write_savings_baseline(initial: Option<&str>, expected: u64) {
    let s = Scratch::new();
    let path = s.repo.join("a.txt");
    if let Some(contents) = initial { fs::write(&path, contents).unwrap(); }
    let content = "x".repeat(80);
    let output = s.command().env("CODETEAM_SESSION", "zit-session").arg("--json")
        .arg("--repo").arg(&s.repo).args(["write", "a.txt", "--content", &content]).output().unwrap();
    check(&output, 0, Some("written"), true);
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
    let log = s.repo.parent().unwrap().join("home/.local/state/ccxiu/savings.jsonl");
    let text = fs::read_to_string(log).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 1);
    let record = serde_json::from_str::<Value>(lines[0]).expect("JSON savings record");
    assert_eq!(record.get("baseline_tokens").expect("baseline_tokens in record"), &json!(expected));
    assert_eq!(files(&record), &[json!(path.to_string_lossy())]);
}

macro_rules! savings_baseline_rows {
    ($($name:ident => ($initial:expr, $expected:expr)),* $(,)?) => {
        $(#[test] fn $name() { write_savings_baseline($initial, $expected); })*
    };
}

savings_baseline_rows! {
    savings_grow => (Some("0123456789"), 3),
    savings_create => (None, 0),
}

fn dotdot_file(verb: &str, dry_run: bool, json: bool) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("a")).unwrap();
    fs::write(s.repo.join("b.rs"), "old\n").unwrap();
    let mut args = if verb == "write" {
        vec![verb, "a/../b.rs", "--content", "new\n"]
    } else {
        vec![verb, "a/../b.rs", "--old-string", "old", "--new-string", "new"]
    };
    if dry_run { args.push("--dry-run"); }
    let mut command = s.command();
    if json { command.arg("--json"); }
    let output = command.arg("--repo").arg(fs::canonicalize(&s.repo).unwrap()).args(args).output().unwrap();
    let answer = check(&output, 1, Some("refused"), json);
    assert_reason(std::str::from_utf8(&output.stdout).unwrap(), answer.as_ref(),
        "`a/../b.rs` has a `..` part; give the path from the repository root without one.");
    assert_eq!(fs::read(s.repo.join("b.rs")).unwrap(), b"old\n");
}

macro_rules! dotdot_file_rows {
    ($($name:ident => ($verb:literal, $dry:literal, $json:literal)),* $(,)?) => {
        $(#[test] fn $name() { dotdot_file($verb, $dry, $json); })*
    };
}
dotdot_file_rows! {
    dotdot_write_text => ("write", false, false),
    dotdot_write_json => ("write", false, true),
    dotdot_write_dry_text => ("write", true, false),
    dotdot_write_dry_json => ("write", true, true),
    dotdot_edit_text => ("edit-file", false, false),
    dotdot_edit_json => ("edit-file", false, true),
    dotdot_edit_dry_text => ("edit-file", true, false),
    dotdot_edit_dry_json => ("edit-file", true, true),
}

#[test]
fn written_savings() {
    for json in [true, false] {
        let s = Scratch::new();
        fs::write(s.repo.join("a.txt"), format!("old{}", "x".repeat(20000))).unwrap();
        let mut command: Command = s.command();
        command.env("CODETEAM_SESSION", "zit-session");
        if json { command.arg("--json"); }
        let output = command.arg("--repo").arg(&s.repo).args(["edit-file", "a.txt", "--old-string", "old", "--new-string", "new"]).output().unwrap();
        let answer = check(&output, 0, Some("written"), json);
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        if let Some(answer) = answer {
            assert!(answer.get("tokens_saved").expect("tokens_saved in answer").as_u64().expect("unsigned count") > 0);
        }
        else { assert!(stdout.lines().any(|line| line.starts_with("[ccxiu] saved ≈")), "{stdout}"); }
        assert!(fs::read_to_string(s.repo.join("a.txt")).unwrap().starts_with("new"));
    }
}
