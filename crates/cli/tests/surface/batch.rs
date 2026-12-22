// codechi:test zit
use super::sha256;
use super::support::{entries, field, Scratch};
use serde_json::{json, Value};
use std::fs;
use std::process::Output;

fn invoke(s: &Scratch, args: &[&str]) -> Output {
    s.command().arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap()
}

fn answer(output: &Output, code: i32, outcome: &str, row: &str) -> String {
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(output.status.code(), Some(code), "{row}: stdout: {text}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(field(&text, "outcome"), format!("\"{outcome}\""), "{row}: {text}");
    text
}

#[cfg(unix)]
#[test]
fn batch_edit_file_refusal_files_cause_kind() {
    use std::os::unix::fs::PermissionsExt;

    let s = Scratch::new();
    let root = s.repo.parent().unwrap();
    let bin = root.join("empty-path");
    let record = root.join("moot-calls");
    let script = bin.join("mootx01");
    fs::write(&script, "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$MOOT_RECORD\"\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    let items = json!([{"op":"edit_file", "path":"a.txt", "old_string":"absent", "new_string":"new"}]).to_string();
    let output = s.command().env("PATH", &bin).env("CCXIU_MOOT", "1").env("MOOT_RECORD", &record)
        .env_remove("XIU_TEST_STOP_AFTER").arg("--json").arg("--repo").arg(&s.repo)
        .args(["batch", "--items", &items]).output().unwrap();
    let text = answer(&output, 1, "refused", "batch edit-file refusal");
    let result: Value = serde_json::from_str(&text).unwrap();
    assert!(result["reason"].as_str().unwrap().starts_with("item 0: "));
    assert_eq!(fs::read_to_string(s.repo.join("a.txt")).unwrap(), "old\n");
    let calls = fs::read_to_string(record).unwrap();
    let args: Vec<_> = calls.lines().collect();
    assert_eq!(&args[..4], ["query", "file_memory", "--json", "--content"]);
    let content: Value = serde_json::from_str(args[4]).unwrap();
    assert_eq!(content["kind"], "old_text_not_found");
}

#[cfg(unix)]
#[test]
fn batch_edit_symbol_with_edit_file() {
    use super::edit::{found, AFTER, BEFORE, NEW, OLD};
    let s = Scratch::new();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    fs::write(s.repo.join("lib.rs"), BEFORE).unwrap();
    let items = json!([
        {"op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new"},
        {"op":"edit", "symbol":"lib.rs::f", "old_source":OLD, "new_source":NEW}
    ]).to_string();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    let output = command.env("TING_SYMBOL", found()).arg("--json").args(["batch", "--items", &items]).output().unwrap();
    let text = answer(&output, 0, "written", "batch edit symbol");
    let result: Value = serde_json::from_str(&text).unwrap();
    let paths: Vec<_> = result["files"].as_array().unwrap().iter().map(|file| file["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["a.txt", "lib.rs"]);
    assert_eq!(fs::read_to_string(s.repo.join("a.txt")).unwrap(), "new\n");
    assert_eq!(fs::read_to_string(s.repo.join("lib.rs")).unwrap(), AFTER);
}

#[cfg(unix)]
fn batch_edit_outside_walls_unreadable(dry_run: bool) {
    use super::edit::{found, BEFORE, NEW, OLD};
    use std::os::unix::fs::PermissionsExt;
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/a.txt"), b"old\n").unwrap();
    let file = s.repo.join("lib.rs");
    fs::write(&file, BEFORE).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        panic!("cannot prove the file is never read: a mode-000 file is readable here (running as root)");
    }
    let items = json!([
        {"op":"edit_file", "path":"inside/a.txt", "old_string":"old", "new_string":"new"},
        {"op":"edit", "symbol":"lib.rs::f", "old_source":OLD, "new_source":NEW}
    ]).to_string();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("CODETEAM_ZONE_WALLS", "inside").env("TING_SYMBOL", found());
    command.args(["--json", "batch", "--items", &items]);
    if dry_run { command.arg("--dry-run"); }
    let output = command.output().unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let text = answer(&output, 1, "refused", "batch edit outside walls");
    let result: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(result["reason"], "item 1: lib.rs: outside the zone walls: lib.rs");
    assert_eq!(fs::read(&file).unwrap(), BEFORE.as_bytes());
    assert_eq!(fs::read(s.repo.join("inside/a.txt")).unwrap(), b"old\n");
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")));
    }
}

#[cfg(unix)]
macro_rules! batch_edit_outside_walls_rows {
    ($($name:ident => $dry_run:literal),* $(,)?) => {
        $(#[test] fn $name() { batch_edit_outside_walls_unreadable($dry_run); })*
    };
}
#[cfg(unix)]
batch_edit_outside_walls_rows! {
    batch_edit_outside_walls_unreadable_write => false,
    batch_edit_outside_walls_unreadable_dry_run => true,
}

#[cfg(unix)]
fn disk_relative_batch(op: &str) {
    use std::os::unix::fs::PermissionsExt;

    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/first.txt"), b"old\n").unwrap();
    let file = s.repo.join("inside/locked.txt");
    fs::write(&file, b"old\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        panic!("mode-000 file is readable here (running as root)");
    }
    let item = if op == "edit_file" {
        json!({"op":op, "path":"inside/locked.txt", "old_string":"old", "new_string":"new"})
    } else {
        json!({"op":op, "path":"inside/locked.txt"})
    };
    let items = json!([
        {"op":"edit_file", "path":"inside/first.txt", "old_string":"old", "new_string":"new"},
        item
    ]).to_string();
    let output = s.command().arg("--json").arg("--repo").arg(&s.repo)
        .args(["batch", "--items", &items]).output();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let text = answer(&output.unwrap(), 5, "failed", op);
    let result: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"old\n");
    assert_eq!(fs::read(s.repo.join("inside/first.txt")).unwrap(), b"old\n");
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| {
            entry.unwrap().path().extension().is_none_or(|ext| ext != "json")
        }));
    }
    let reason = result["reason"].as_str().unwrap();
    assert!(reason.contains("could not read inside/locked.txt:"), "{reason}");
    assert!(!reason.contains(s.repo.to_str().unwrap()), "{reason}");
}

#[cfg(unix)]
macro_rules! disk_relative_batch_rows {
    ($($name:ident => $op:literal),* $(,)?) => {
        $(#[test] fn $name() { disk_relative_batch($op); })*
    };
}

#[cfg(unix)]
disk_relative_batch_rows! {
    disk_relative_batch_edit_file => "edit_file",
    disk_relative_batch_delete => "delete_file",
}

fn good_items() -> String {
    json!([
        {"op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new"},
        {"op":"move_file", "path":"b.txt", "destination":"moved/b.txt"},
        {"op":"delete_file", "path":"c.txt"}
    ]).to_string()
}

fn initial_files(s: &Scratch) {
    for (path, text) in [("a.txt", "old\n"), ("b.txt", "bee\n"), ("c.txt", "see\n")] {
        fs::write(s.repo.join(path), text).unwrap();
    }
}

fn batch_id(text: &str) -> String {
    let id = field(text, "batch_id").trim_matches('"');
    assert!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "batch_id: {id}");
    id.to_string()
}

fn refused_path(row: &str) {
    let s = Scratch::new();
    initial_files(&s);
    let outside = s.repo.parent().unwrap().join("outside.txt");
    fs::write(&outside, "outside\n").unwrap();
    let destination = s.repo.parent().unwrap().join("moved.txt");
    let bad = match row {
        "source_absolute" => json!({"op":"delete_file", "path":outside}),
        "source_parent" => json!({"op":"delete_file", "path":"../outside.txt"}),
        "destination_absolute" => json!({"op":"move_file", "path":"b.txt", "destination":destination}),
        "destination_parent" => json!({"op":"move_file", "path":"b.txt", "destination":"../moved.txt"}),
        #[cfg(unix)]
        "destination_symlink" => {
            let dir = s.repo.parent().unwrap().join("outside-dir");
            fs::create_dir(&dir).unwrap();
            std::os::unix::fs::symlink(&dir, s.repo.join("link")).unwrap();
            json!({"op":"move_file", "path":"b.txt", "destination":"link/x.txt"})
        }
        _ => unreachable!(),
    };
    let items = json!([{ "op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new" }, bad]).to_string();
    let output = invoke(&s, &["batch", "--items", &items]);
    let text = answer(&output, 1, "refused", row);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert!(reason.starts_with("item 1: "), "{row}: {reason}");
    let cause = if row.ends_with("absolute") { "absolute path" } else { "leads out of the repository" };
    assert!(reason.contains(cause), "{row}: {reason}");
    for (path, expected) in [("a.txt", "old\n"), ("b.txt", "bee\n"), ("c.txt", "see\n")] {
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), expected.as_bytes(), "{row}: {path}");
    }
    assert_eq!(fs::read(&outside).unwrap(), b"outside\n", "{row}: outside");
    assert!(!destination.exists(), "{row}: outside destination");
    assert!(!s.repo.join(".xiu/batches").exists(), "{row}: batch record");
    #[cfg(unix)]
    if row == "destination_symlink" {
        assert_eq!(fs::read_dir(s.repo.parent().unwrap().join("outside-dir")).unwrap().count(), 0, "{row}");
    }
}

macro_rules! refused_rows {
    ($($(#[$attr:meta])* $name:ident => $row:literal),* $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { refused_path($row); })*
    };
}
refused_rows! {
    batch_source_absolute => "source_absolute",
    batch_source_parent => "source_parent",
    batch_destination_absolute => "destination_absolute",
    batch_destination_parent => "destination_parent",
    #[cfg(unix)] batch_destination_symlink => "destination_symlink",
}

/// A source or destination under a regular file, and a destination outside the zone walls, are refused (exit 1) on a
/// real run and a dry run alike, with nothing written and no batch record (SPEC-xiu-surface, Paths, links and
/// folders). The depth-two rows pin only the exit code, outcome and files: their reason text is owned by the files
/// crate's parent check.
fn refused_target(row: &str, dry_run: bool) {
    let s = Scratch::new();
    fs::write(s.repo.join("plain"), "plain\n").unwrap();
    fs::write(s.repo.join("b.txt"), "bee\n").unwrap();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/in.txt"), "in\n").unwrap();
    let (item, cause) = match row {
        "delete_under_file" => (json!({"op":"delete_file", "path":"plain/x.rs"}), Some("is under a file, not a folder")),
        "edit_under_file" => (
            json!({"op":"edit_file", "path":"plain/x.rs", "old_string":"a", "new_string":"b"}),
            Some("is under a file, not a folder"),
        ),
        "move_under_file" => (
            json!({"op":"move_file", "path":"plain/x.rs", "destination":"moved.rs"}),
            Some("is under a file, not a folder"),
        ),
        "destination_under_file" => (
            json!({"op":"move_file", "path":"b.txt", "destination":"plain/x.rs"}),
            Some("is under a file, not a folder"),
        ),
        "delete_two_under_file" => (json!({"op":"delete_file", "path":"plain/sub/x.rs"}), None),
        "edit_two_under_file" => (
            json!({"op":"edit_file", "path":"plain/sub/x.rs", "old_string":"a", "new_string":"b"}),
            None,
        ),
        "move_two_under_file" => (json!({"op":"move_file", "path":"plain/sub/x.rs", "destination":"moved.rs"}), None),
        "destination_outside_walls" => (
            json!({"op":"move_file", "path":"inside/in.txt", "destination":"newdir/x.txt"}),
            Some("outside the zone walls"),
        ),
        _ => unreachable!(),
    };
    let items = json!([item]).to_string();
    let mut command = s.command();
    if row == "destination_outside_walls" { command.env("CODETEAM_ZONE_WALLS", "inside"); }
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let output = command.arg("--json").arg("--repo").arg(&s.repo).args(&args).output().unwrap();
    let row = format!("{row} (dry run: {dry_run})");
    let text = answer(&output, 1, "refused", &row);
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert!(parsed.get("files").and_then(Value::as_array).is_none_or(Vec::is_empty), "{row}: {text}");
    if let Some(cause) = cause {
        let reason = parsed["reason"].as_str().unwrap_or_default();
        assert!(reason.contains(cause), "{row}: {reason}");
    }
    for (path, expected) in [("plain", "plain\n"), ("b.txt", "bee\n"), ("inside/in.txt", "in\n")] {
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), expected.as_bytes(), "{row}: {path}");
    }
    for absent in ["moved.rs", "newdir"] {
        assert!(!s.repo.join(absent).exists(), "{row}: {absent}");
    }
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")), "{row}");
    }
}

macro_rules! refused_target_rows {
    ($($name:ident => ($row:literal, $dry_run:literal)),* $(,)?) => {
        $(#[test] fn $name() { refused_target($row, $dry_run); })*
    };
}
refused_target_rows! {
    batch_delete_under_file => ("delete_under_file", false),
    batch_delete_under_file_dry_run => ("delete_under_file", true),
    batch_edit_under_file => ("edit_under_file", false),
    batch_edit_under_file_dry_run => ("edit_under_file", true),
    batch_move_under_file => ("move_under_file", false),
    batch_move_under_file_dry_run => ("move_under_file", true),
    batch_destination_under_file => ("destination_under_file", false),
    batch_destination_under_file_dry_run => ("destination_under_file", true),
    batch_delete_two_under_file => ("delete_two_under_file", false),
    batch_delete_two_under_file_dry_run => ("delete_two_under_file", true),
    batch_edit_two_under_file => ("edit_two_under_file", false),
    batch_edit_two_under_file_dry_run => ("edit_two_under_file", true),
    batch_move_two_under_file => ("move_two_under_file", false),
    batch_move_two_under_file_dry_run => ("move_two_under_file", true),
    batch_destination_outside_walls => ("destination_outside_walls", false),
    batch_destination_outside_walls_dry_run => ("destination_outside_walls", true),
}

fn batch_pass_one(row: &str, dry_run: bool) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::create_dir(s.repo.join("outside")).unwrap();
    for path in ["a.txt", "inside/a.txt", "outside/out.txt"] {
        fs::write(s.repo.join(path), b"old\n").unwrap();
    }
    let outside = s.repo.parent().unwrap().join("outside.txt");
    fs::write(&outside, b"outside\n").unwrap();
    let id = "1".repeat(64);
    let record = s.repo.join(format!(".xiu/batches/{id}.json"));
    let kept = matches!(row, "walls_then_kept" | "kept_then_bad");
    let files = ["outside/out.txt", "inside/a.txt"].map(|path| json!({"op":"write", "path":path,
        "destination":null, "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"),
        "new_hash":sha256::sha256_hex(b"new\n")}));
    let bytes = json!({"batch_id":id, "state":"pending", "files":files}).to_string();
    if kept {
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        fs::write(&record, &bytes).unwrap();
    }
    let edit = json!({"op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new"});
    let items = match row {
        "stale_then_walls" => json!([{"op":"delete_file", "path":"inside/missing.txt", "expected_hash":"a".repeat(64)}, edit]),
        "walls_then_kept" => json!([edit, {"op":"delete_file", "path":"inside/a.txt"}]),
        "kept_then_bad" => json!([{"op":"delete_file", "path":"inside/a.txt"}, {"op":"delete_file", "path":"../outside.txt"}]),
        #[cfg(unix)]
        "ting" => json!([{"op":"edit", "symbol":"lib.rs::f", "old_source":"fn f() {}", "new_source":"fn f() { }"}, edit]),
        #[cfg(unix)]
        "nothing_read" => json!([{"op":"edit_file", "path":"inside/locked.txt", "old_string":"old", "new_string":"new"}, edit]),
        _ => unreachable!(),
    }.to_string();
    let mut command = s.command();
    command.env("CODETEAM_ZONE_WALLS", "inside");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if row == "ting" { s.fake_ting(&mut command, r#"{"parses":true}"#); }
        if row == "nothing_read" {
            let locked = s.repo.join("inside/locked.txt");
            fs::write(&locked, b"old\n").unwrap();
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
            if fs::read(&locked).is_ok() {
                fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();
                eprintln!("{row} skipped: the unreadable file is readable anyway (running as root)");
                return;
            }
        }
    }
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let output = command.arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap();
    #[cfg(unix)]
    if row == "nothing_read" {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(s.repo.join("inside/locked.txt"), fs::Permissions::from_mode(0o644)).unwrap();
    }
    let text = answer(&output, 1, "refused", row);
    let value: Value = serde_json::from_str(&text).unwrap();
    let reason = value["reason"].as_str().unwrap();
    let item = if matches!(row, "walls_then_kept" | "kept_then_bad") { 0 } else { 1 };
    assert!(reason.starts_with(&format!("item {item}: ")), "{row}: {reason}");
    if row == "kept_then_bad" {
        assert!(reason.contains(&format!("overlaps batch {id}")), "{row}: {reason}");
        assert_eq!(value["next"], "recover it from a session without walls", "{row}");
    } else {
        assert!(reason.contains("outside the zone walls: a.txt"), "{row}: {reason}");
    }
    for path in ["a.txt", "inside/a.txt", "outside/out.txt"] {
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), b"old\n", "{row}: {path}");
    }
    assert_eq!(fs::read(outside).unwrap(), b"outside\n", "{row}");
    assert!(!s.repo.join("inside/missing.txt").exists(), "{row}");
    #[cfg(unix)]
    if row == "nothing_read" { assert_eq!(fs::read(s.repo.join("inside/locked.txt")).unwrap(), b"old\n"); }
    #[cfg(unix)]
    if row == "ting" { assert!(!s.repo.parent().unwrap().join("ting-calls").exists(), "{row}"); }
    if kept { assert_eq!(fs::read(&record).unwrap(), bytes.as_bytes(), "{row}"); }
    if record.parent().unwrap().exists() {
        let records: Vec<_> = fs::read_dir(record.parent().unwrap()).unwrap().map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json")).collect();
        assert_eq!(records, if kept { vec![record] } else { vec![] }, "{row}");
    }
}

macro_rules! batch_pass_one_rows {
    ($($(#[$attr:meta])* $name:ident => ($row:literal, $dry_run:literal)),* $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { batch_pass_one($row, $dry_run); })*
    };
}
batch_pass_one_rows! {
    batch_pass_one_stale_then_walls => ("stale_then_walls", false),
    batch_pass_one_stale_then_walls_dry_run => ("stale_then_walls", true),
    batch_pass_one_walls_then_kept => ("walls_then_kept", false),
    batch_pass_one_walls_then_kept_dry_run => ("walls_then_kept", true),
    batch_pass_one_kept_then_bad => ("kept_then_bad", false),
    batch_pass_one_kept_then_bad_dry_run => ("kept_then_bad", true),
    #[cfg(unix)] batch_pass_one_ting => ("ting", false),
    #[cfg(unix)] batch_pass_one_ting_dry_run => ("ting", true),
    #[cfg(unix)] batch_pass_one_nothing_read => ("nothing_read", false),
    #[cfg(unix)] batch_pass_one_nothing_read_dry_run => ("nothing_read", true),
}

fn batch_destination_folders(row: &str, dry_run: bool) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    for (path, text) in [("inside/a.txt", "old\n"), ("inside/b.txt", "bee\n")] {
        fs::write(s.repo.join(path), text).unwrap();
    }
    let first = match row {
        "stale" => json!({"op":"delete_file", "path":"inside/missing.txt", "expected_hash":"a".repeat(64)}),
        #[cfg(unix)]
        "ting" => json!({"op":"edit_file", "path":"inside/a.txt", "old_string":"old", "new_string":"new"}),
        _ => unreachable!(),
    };
    let items = json!([first, {"op":"move_file", "path":"inside/b.txt", "destination":"deep/inner/x.txt"}]).to_string();
    let mut command = s.command();
    command.env("CODETEAM_ZONE_WALLS", "deep/inner:inside");
    #[cfg(unix)]
    if row == "ting" { s.fake_ting(&mut command, r#"{"parses":true}"#); }
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let output = command.arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap();
    let text = answer(&output, 1, "refused", row);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, "item 1: deep/inner/x.txt: outside the zone walls: deep", "{row}");
    #[cfg(unix)]
    if row == "ting" { assert!(!s.repo.parent().unwrap().join("ting-calls").exists(), "{row}"); }
    for (path, text) in [("inside/a.txt", "old\n"), ("inside/b.txt", "bee\n")] {
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), text.as_bytes(), "{row}: {path}");
    }
    for path in ["deep", "inside/missing.txt"] {
        assert!(!s.repo.join(path).exists(), "{row}: {path}");
    }
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")), "{row}");
    }
}

macro_rules! batch_destination_folders_rows {
    ($($(#[$attr:meta])* $name:ident => ($row:literal, $dry_run:literal)),* $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { batch_destination_folders($row, $dry_run); })*
    };
}
batch_destination_folders_rows! {
    batch_destination_folders_stale => ("stale", false),
    batch_destination_folders_stale_dry_run => ("stale", true),
    #[cfg(unix)] batch_destination_folders_ting => ("ting", false),
    #[cfg(unix)] batch_destination_folders_ting_dry_run => ("ting", true),
}

fn batch_destination_links(row: &str, dry_run: bool) {
    let s = Scratch::new();
    let parent = s.repo.parent().unwrap();
    fs::write(s.repo.join("b.txt"), "bee\n").unwrap();
    let (destination, code, outcome, expected) = match row {
        #[cfg(unix)]
        "link_out" => {
            let target = parent.join("outside.txt");
            fs::write(&target, "outside\n").unwrap();
            std::os::unix::fs::symlink(target, s.repo.join("dest-link")).unwrap();
            ("dest-link", 1, "refused", "dest-link already exists".to_string())
        }
        #[cfg(unix)]
        "link_dangling" => {
            std::os::unix::fs::symlink(s.repo.join("missing"), s.repo.join("dest-link")).unwrap();
            ("dest-link", 1, "refused", "dest-link already exists".to_string())
        }
        #[cfg(unix)]
        "folder_link_text_out" => {
            std::os::unix::fs::symlink(parent.join("missing-dir"), s.repo.join("gone")).unwrap();
            ("gone/x.txt", 1, "refused", "item 0: `gone/x.txt` leads out of the repository.".to_string())
        }
        #[cfg(unix)]
        "folder_link_text_inside" => {
            std::os::unix::fs::symlink(s.repo.join("missing-dir"), s.repo.join("gone")).unwrap();
            ("gone/x.txt", 1, "refused", "item 0: gone/x.txt: is under a dangling symlink: gone".to_string())
        }
        "under_file_after_stale" => {
            fs::write(s.repo.join("plain"), "plain\n").unwrap();
            ("plain/x.rs", 4, "stale", format!("missing.txt has changed: expected {}, found absent", "a".repeat(64)))
        }
        _ => unreachable!(),
    };
    let moved = json!({"op":"move_file", "path":"b.txt", "destination":destination});
    let items = if row == "under_file_after_stale" {
        json!([{"op":"delete_file", "path":"missing.txt", "expected_hash":"a".repeat(64)}, moved])
    } else {
        json!([moved])
    }.to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let text = answer(&invoke(&s, &args), code, outcome, row);
    assert_eq!(fs::read(s.repo.join("b.txt")).unwrap(), b"bee\n", "{row}");
    #[cfg(unix)]
    match row {
        "link_out" => {
            assert_eq!(fs::read(parent.join("outside.txt")).unwrap(), b"outside\n", "{row}");
            assert_eq!(fs::read_link(s.repo.join(destination)).unwrap(), parent.join("outside.txt"), "{row}");
        }
        "link_dangling" => assert_eq!(fs::read_link(s.repo.join(destination)).unwrap(), s.repo.join("missing"), "{row}"),
        _ => assert!(fs::symlink_metadata(s.repo.join(destination)).is_err(), "{row}: destination created"),
    }
    #[cfg(not(unix))]
    assert!(fs::symlink_metadata(s.repo.join(destination)).is_err(), "{row}: destination created");
    assert!(!s.repo.join("missing").exists(), "{row}");
    assert!(!parent.join("missing-dir").exists(), "{row}");
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")), "{row}");
    }
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, expected, "{row}");
}

macro_rules! batch_destination_links_rows {
    ($($(#[$attr:meta])* $name:ident => ($row:literal, $dry_run:literal)),* $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { batch_destination_links($row, $dry_run); })*
    };
}
batch_destination_links_rows! {
    #[cfg(unix)] batch_destination_links_out => ("link_out", false),
    #[cfg(unix)] batch_destination_links_out_dry_run => ("link_out", true),
    #[cfg(unix)] batch_destination_links_dangling => ("link_dangling", false),
    #[cfg(unix)] batch_destination_links_dangling_dry_run => ("link_dangling", true),
    #[cfg(unix)] batch_destination_links_folder_text_out => ("folder_link_text_out", false),
    #[cfg(unix)] batch_destination_links_folder_text_out_dry_run => ("folder_link_text_out", true),
    #[cfg(unix)] batch_destination_links_folder_text_inside => ("folder_link_text_inside", false),
    #[cfg(unix)] batch_destination_links_folder_text_inside_dry_run => ("folder_link_text_inside", true),
    batch_destination_links_under_file_after_stale => ("under_file_after_stale", false),
    batch_destination_links_under_file_after_stale_dry_run => ("under_file_after_stale", true),
}

#[cfg(unix)]
#[test]
fn batch_delete_outward_link() {
    let s = Scratch::new();
    let outside = s.repo.parent().unwrap().join("outside.txt");
    fs::write(&outside, b"outside\n").unwrap();
    std::os::unix::fs::symlink(&outside, s.repo.join("link-file")).unwrap();
    let items = json!([{"op":"delete_file", "path":"link-file"}]).to_string();
    let text = answer(&invoke(&s, &["batch", "--items", &items]), 0, "written", "delete outward link");
    let files = entries(field(&text, "files"), '[', ']');
    assert_eq!(files.iter().map(|f| field(f, "path")).collect::<Vec<_>>(), ["\"link-file\""]);
    assert!(fs::symlink_metadata(s.repo.join("link-file")).is_err());
    assert_eq!(fs::read(outside).unwrap(), b"outside\n");
}

#[cfg(unix)]
#[test]
fn batch_link_and_undo() {
    for (row, item, destination) in [
        ("delete", json!({"op":"delete_file", "path":"link-file"}), None),
        ("move", json!({"op":"move_file", "path":"link-file", "destination":"moved/link-file"}), Some("moved/link-file")),
    ] {
        let s = Scratch::new();
        let target = s.repo.join("target.txt");
        fs::write(&target, b"target\n").unwrap();
        let link = s.repo.join("link-file");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let text = answer(&invoke(&s, &["batch", "--items", &json!([item]).to_string()]), 0, "written", row);
        assert!(fs::symlink_metadata(&link).is_err(), "{row}: link gone");
        if let Some(destination) = destination {
            let moved = s.repo.join(destination);
            assert!(fs::symlink_metadata(&moved).unwrap().file_type().is_symlink(), "{row}: moved as a link");
            assert_eq!(fs::read_link(&moved).unwrap(), target, "{row}: moved link text");
        }
        assert_eq!(fs::read(&target).unwrap(), b"target\n", "{row}: target after batch");
        answer(&invoke(&s, &["undo", &batch_id(&text)]), 0, "written", &format!("{row} undo"));
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{row}: link back");
        assert_eq!(fs::read_link(&link).unwrap(), target, "{row}: link text back");
        assert!(destination.is_none_or(|d| fs::symlink_metadata(s.repo.join(d)).is_err()), "{row}: destination gone");
        assert_eq!(fs::read(&target).unwrap(), b"target\n", "{row}: target after undo");
    }
}

#[cfg(unix)]
fn batch_move_link_target(row: &str, outward: bool) {
    let s = Scratch::new();
    let target = if outward { s.repo.parent().unwrap().join("outside.txt") } else { s.repo.join("missing.txt") };
    if outward { fs::write(&target, b"outside\n").unwrap(); }
    let link = s.repo.join("link-file");
    let moved = s.repo.join("moved/link-file");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let items = json!([{"op":"move_file", "path":"link-file", "destination":"moved/link-file"}]).to_string();
    let text = answer(&invoke(&s, &["batch", "--items", &items]), 0, "written", row);
    assert!(fs::symlink_metadata(&link).is_err(), "{row}: source gone");
    assert!(fs::symlink_metadata(&moved).unwrap().file_type().is_symlink(), "{row}: moved link");
    assert_eq!(fs::read_link(&moved).unwrap(), target, "{row}: moved link text");
    if outward { assert_eq!(fs::read(&target).unwrap(), b"outside\n", "{row}: target after batch"); }
    else { assert!(!target.exists(), "{row}: target after batch"); }
    answer(&invoke(&s, &["undo", &batch_id(&text)]), 0, "written", &format!("{row} undo"));
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{row}: link back");
    assert_eq!(fs::read_link(&link).unwrap(), target, "{row}: link text back");
    assert!(fs::symlink_metadata(&moved).is_err(), "{row}: destination gone");
    if outward { assert_eq!(fs::read(&target).unwrap(), b"outside\n", "{row}: target after undo"); }
    else { assert!(!target.exists(), "{row}: target after undo"); }
}

#[cfg(unix)]
macro_rules! move_link_rows {
    ($($name:ident => $row:literal, $outward:literal),* $(,)?) => {
        $(#[test] fn $name() { batch_move_link_target($row, $outward); })*
    };
}
#[cfg(unix)]
move_link_rows! {
    batch_move_dangling_link_and_undo => "dangling", false,
    batch_move_outward_link_and_undo => "outward", true,
}

#[test]
fn batch_good_and_repeat() {
    let s = Scratch::new();
    initial_files(&s);
    let items = good_items();
    let first = answer(&invoke(&s, &["batch", "--items", &items]), 0, "written", "first");
    let id = batch_id(&first);
    let files = entries(field(&first, "files"), '[', ']');
    assert_eq!(files.iter().map(|f| field(f, "path")).collect::<Vec<_>>(), ["\"a.txt\"", "\"b.txt\"", "\"moved/b.txt\"", "\"c.txt\""]);
    let parsed: Vec<Value> = files.iter().map(|f| serde_json::from_str(f).unwrap()).collect();
    assert!(parsed[1].get("new_hash").is_none_or(Value::is_null));
    assert_eq!(parsed[2]["new_hash"], sha256::sha256_hex(b"bee\n"));
    assert!(parsed[3].get("new_hash").is_none_or(Value::is_null));
    assert_eq!(fs::read(s.repo.join("a.txt")).unwrap(), b"new\n");
    assert!(!s.repo.join("b.txt").exists());
    assert_eq!(fs::read(s.repo.join("moved/b.txt")).unwrap(), b"bee\n");
    assert!(!s.repo.join("c.txt").exists());
    let repeat = answer(&invoke(&s, &["batch", "--items", &items]), 0, "written", "repeat");
    assert_eq!(batch_id(&repeat), id);
    assert_eq!(field(&repeat, "reason"), "\"already written; nothing changed\"");
    let files = entries(field(&repeat, "files"), '[', ']');
    assert_eq!(files.iter().map(|f| field(f, "path")).collect::<Vec<_>>(), ["\"a.txt\"", "\"b.txt\"", "\"moved/b.txt\"", "\"c.txt\""]);
    assert_eq!(fs::read(s.repo.join("a.txt")).unwrap(), b"new\n");
    assert!(!s.repo.join("b.txt").exists());
    assert_eq!(fs::read(s.repo.join("moved/b.txt")).unwrap(), b"bee\n");
    assert!(!s.repo.join("c.txt").exists());
}

#[test]
fn batch_repeat_credits_nothing() {
    let s = Scratch::new();
    initial_files(&s);
    fs::write(s.repo.join("a.txt"), format!("old{}", "x".repeat(200))).unwrap();
    let items = good_items();
    answer(&invoke(&s, &["batch", "--items", &items]), 0, "written", "first");
    let repeat = s.command().env("CODETEAM_SESSION", "session-one").arg("--json").arg("--repo").arg(&s.repo)
        .args(["batch", "--items", &items]).output().unwrap();
    let text = answer(&repeat, 0, "written", "repeat");
    let files = entries(field(&text, "files"), '[', ']');
    assert_eq!(files.iter().map(|f| field(f, "path")).collect::<Vec<_>>(), ["\"a.txt\"", "\"b.txt\"", "\"moved/b.txt\"", "\"c.txt\""]);

    let log = s.repo.parent().unwrap().join("home/.local/state/ccxiu/savings.jsonl");
    let text = fs::read_to_string(&log).unwrap();
    let repeat = text.lines().last().unwrap();
    assert_eq!(field(repeat, "session"), "\"session-one\"");
    assert_eq!(field(repeat, "baseline_tokens"), "0");
    assert_eq!(entries(field(repeat, "files"), '[', ']'), Vec::<&str>::new());

    let edit = s.command().env("CODETEAM_SESSION", "session-one").arg("--json").arg("--repo").arg(&s.repo)
        .args(["edit-file", "a.txt", "--old-string", "new", "--new-string", "later"]).output().unwrap();
    answer(&edit, 0, "written", "later edit");
    let text = fs::read_to_string(&log).unwrap();
    let edit = text.lines().last().unwrap();
    assert_eq!(field(edit, "session"), "\"session-one\"");
    assert_eq!(field(edit, "baseline_tokens"), "51");
    assert_eq!(entries(field(edit, "files"), '[', ']'), vec![serde_json::to_string(&s.repo.join("a.txt")).unwrap()]);
}

fn repeat_outside_walls(row: &str, dry_run: bool) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/a.txt"), "old\n").unwrap();
    fs::write(s.repo.join("out.txt"), "out\n").unwrap();
    let items = json!([{"op":"edit_file", "path":"inside/a.txt", "old_string":"old", "new_string":"new"}]).to_string();
    let run = |args: &[&str]| {
        s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap()
    };
    let id = batch_id(&answer(&run(&["batch", "--items", &items]), 0, "written", row));
    let record = s.repo.join(format!(".xiu/batches/{id}.json"));
    let mut done: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    done["files"].as_array_mut().unwrap().push(json!({"op":"write", "path":"out.txt", "destination":null,
        "old_content":null, "old_hash":null, "new_hash":sha256::sha256_hex(b"out\n")}));
    let bytes = done.to_string();
    fs::write(&record, &bytes).unwrap();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let text = answer(&run(&args), 1, "refused", row);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, "out.txt: outside the zone walls: out.txt", "{row}");
    assert_eq!(fs::read(s.repo.join("inside/a.txt")).unwrap(), b"new\n", "{row}");
    assert_eq!(fs::read(s.repo.join("out.txt")).unwrap(), b"out\n", "{row}");
    assert_eq!(fs::read(&record).unwrap(), bytes.as_bytes(), "{row}");
}

macro_rules! batch_repeat_outside_walls_rows {
    ($($name:ident => $dry_run:literal),* $(,)?) => {
        $(#[test] fn $name() { repeat_outside_walls(stringify!($name), $dry_run); })*
    };
}
batch_repeat_outside_walls_rows! {
    batch_repeat_outside_walls => false,
    batch_repeat_outside_walls_dry_run => true,
}

#[cfg(unix)]
fn unreadable_parent(row: &str, dry_run: bool) {
    use std::os::unix::fs::PermissionsExt;
    let s = Scratch::new();
    let locked = s.repo.join("inside/locked");
    fs::create_dir_all(&locked).unwrap();
    fs::write(s.repo.join("inside/b.txt"), "bee\n").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read_dir(&locked).is_ok() {
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("{row} skipped: the locked folder is readable anyway (running as root)");
        return;
    }
    let items = json!([{"op":"move_file", "path":"inside/b.txt", "destination":"inside/locked/sub/x.txt"}]).to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let output = s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json").arg("--repo").arg(&s.repo).args(args)
        .output().unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let text = answer(&output, 5, "failed", row);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, "item 0: could not resolve inside/locked/sub/x.txt: Permission denied (os error 13)", "{row}");
    assert_eq!(fs::read(s.repo.join("inside/b.txt")).unwrap(), b"bee\n", "{row}");
    assert!(!locked.join("sub").exists(), "{row}");
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")), "{row}");
    }
}

#[cfg(unix)]
macro_rules! batch_destination_unreadable_parent_rows {
    ($($name:ident => $dry_run:literal),* $(,)?) => {
        $(#[test] fn $name() { unreadable_parent(stringify!($name), $dry_run); })*
    };
}
#[cfg(unix)]
batch_destination_unreadable_parent_rows! {
    batch_destination_unreadable_parent => false,
    batch_destination_unreadable_parent_dry_run => true,
}

#[test]
fn batch_outside_the_walls() {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::write(s.repo.join("inside/in.txt"), "old\n").unwrap();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    let inside = json!({"op":"edit_file", "path":"inside/in.txt", "old_string":"old", "new_string":"new"});
    let outside = json!({"op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new"});
    let items = json!([inside, outside]).to_string();
    let output = s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json").arg("--repo").arg(&s.repo)
        .args(["batch", "--items", &items]).output().unwrap();
    let text = answer(&output, 1, "refused", "outside walls");
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert!(reason.contains("outside the zone walls") && reason.contains("a.txt"), "{text}");
    assert_eq!(fs::read(s.repo.join("inside/in.txt")).unwrap(), b"old\n");
    assert_eq!(fs::read(s.repo.join("a.txt")).unwrap(), b"old\n");
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")));
    }
    let items = json!([inside]).to_string();
    let output = s.command().env("CODETEAM_ZONE_WALLS", "inside").arg("--json").arg("--repo").arg(&s.repo)
        .args(["batch", "--items", &items]).output().unwrap();
    answer(&output, 0, "written", "inside walls");
    assert_eq!(fs::read(s.repo.join("inside/in.txt")).unwrap(), b"new\n");
}

#[test]
fn batch_edit_without_ting() {
    let s = Scratch::new();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    fs::write(s.repo.join("lib.rs"), "fn f() {}\n").unwrap();
    let items = json!([
        {"op":"edit_file", "path":"a.txt", "old_string":"old", "new_string":"new"},
        {"op":"edit", "symbol":"lib.rs::f", "old_source":"fn f() {}", "new_source":"fn f() { }"}
    ]).to_string();
    answer(&invoke(&s, &["batch", "--items", &items]), 3, "unavailable", "no Ting");
    assert_eq!(fs::read(s.repo.join("a.txt")).unwrap(), b"old\n");
    assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), b"fn f() {}\n");
    assert!(!s.repo.join(".xiu/batches").exists());
}

#[test]
fn batch_undo_and_repeat() {
    let s = Scratch::new();
    initial_files(&s);
    let text = answer(&invoke(&s, &["batch", "--items", &good_items()]), 0, "written", "batch setup");
    let id = batch_id(&text);
    answer(&invoke(&s, &["undo", &id]), 0, "written", "undo");
    for (path, expected) in [("a.txt", "old\n"), ("b.txt", "bee\n"), ("c.txt", "see\n")] {
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), expected.as_bytes(), "undo: {path}");
    }
    assert!(!s.repo.join("moved/b.txt").exists());
    let repeat = answer(&invoke(&s, &["undo", &id]), 0, "written", "undo repeat");
    assert_eq!(entries(field(&repeat, "files"), '[', ']'), Vec::<&str>::new());
    assert_eq!(field(&repeat, "reason"), "\"nothing to undo: already undone\"");
    assert_eq!(batch_id(&repeat), id);
}

#[test]
fn batch_undo_unknown() {
    let s = Scratch::new();
    let id = "a".repeat(64);
    let text = answer(&invoke(&s, &["undo", &id]), 1, "refused", "unknown undo");
    assert!(!field(&text, "reason").contains(s.repo.to_str().unwrap()), "{text}");
}

fn pending(s: &Scratch, id: &str, path: &str, content: &str) {
    fs::create_dir_all(s.repo.join(".xiu/batches")).unwrap();
    fs::write(s.repo.join(path), content).unwrap();
    let record = json!({"batch_id":id, "state":"pending", "files":[{
        "op":"write", "path":path, "destination":null, "old_content":"6f6c640a",
        "old_hash":sha256::sha256_hex(b"old\n"), "new_hash":sha256::sha256_hex(b"new\n")
    }]});
    fs::write(s.repo.join(format!(".xiu/batches/{id}.json")), record.to_string()).unwrap();
}

fn recovery(row: &str) {
    let s = Scratch::new();
    let first = "1".repeat(64);
    let second = "2".repeat(64);
    pending(&s, &first, "one.txt", "new\n");
    pending(&s, &second, "two.txt", if row == "conflict" { "other\n" } else { "new\n" });
    let first_record = fs::read(s.repo.join(format!(".xiu/batches/{first}.json"))).unwrap();
    let second_record = fs::read(s.repo.join(format!(".xiu/batches/{second}.json"))).unwrap();
    fs::write(s.repo.join("target.txt"), "old\n").unwrap();
    let mut args = vec!["edit-file"];
    if row == "dry_run" { args.push("--dry-run"); }
    args.extend(["target.txt", "--old-string", "old", "--new-string", "new"]);
    let output = invoke(&s, &args);
    let text = answer(&output, if row == "conflict" { 1 } else { 0 },
        match row { "dry_run" => "planned", "conflict" => "refused", _ => "written" }, row);
    if row == "conflict" {
        let reason = field(&text, "reason");
        assert!(reason.contains(&format!(".xiu/batches/{second}.json")), "{row}: {text}");
        assert!(!reason.contains(s.repo.to_str().unwrap()), "{row}: {text}");
        let recovered = entries(field(&text, "recovered"), '[', ']');
        assert_eq!(recovered.len(), 1, "{row}: {text}");
        assert_eq!(field(recovered[0], "batch_id"), format!("\"{first}\""));
        assert_eq!(field(recovered[0], "action"), "\"undone\"");
        assert_eq!(fs::read(s.repo.join("one.txt")).unwrap(), b"old\n", "{row}");
        assert_eq!(fs::read(s.repo.join("two.txt")).unwrap(), b"other\n", "{row}");
        assert_eq!(fs::read(s.repo.join("target.txt")).unwrap(), b"old\n", "{row}");
        assert!(!s.repo.join(format!(".xiu/batches/{first}.json")).exists(), "{row}: first record");
        assert_eq!(fs::read(s.repo.join(format!(".xiu/batches/{second}.json"))).unwrap(), second_record, "{row}: second record");
        return;
    }
    let recovered = entries(field(&text, "recovered"), '[', ']');
    assert_eq!(recovered.len(), 2, "{row}: {text}");
    for (id, path) in [(&first, "one.txt"), (&second, "two.txt")] {
        let entry = recovered.iter().find(|entry| field(entry, "batch_id") == format!("\"{id}\"")).unwrap_or_else(|| panic!("{row}: missing {id}: {text}"));
        assert_eq!(field(entry, "action"), if row == "dry_run" { "\"would be undone\"" } else { "\"undone\"" }, "{row}");
        assert_eq!(fs::read(s.repo.join(path)).unwrap(), if row == "dry_run" { b"new\n" } else { b"old\n" }, "{row}: {path}");
        assert_eq!(s.repo.join(format!(".xiu/batches/{id}.json")).exists(), row == "dry_run", "{row}: {id}");
    }
    if row == "dry_run" {
        assert_eq!(fs::read(s.repo.join(format!(".xiu/batches/{first}.json"))).unwrap(), first_record, "{row}: first record");
        assert_eq!(fs::read(s.repo.join(format!(".xiu/batches/{second}.json"))).unwrap(), second_record, "{row}: second record");
    }
    assert_eq!(fs::read(s.repo.join("target.txt")).unwrap(), if row == "dry_run" { b"old\n" } else { b"new\n" }, "{row}");
}

macro_rules! recovery_rows {
    ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { recovery($row); })* };
}
recovery_rows! {
    batch_recovery_writes => "write",
    batch_recovery_dry_run => "dry_run",
    batch_recovery_conflict => "conflict",
}

fn recovery_usage(row: &str) {
    let s = Scratch::new();
    let id = "1".repeat(64);
    pending(&s, &id, "one.txt", "new\n");
    let record = s.repo.join(format!(".xiu/batches/{id}.json"));
    let before = fs::read(&record).unwrap();
    fs::write(s.repo.join("target.txt"), "old\n").unwrap();
    let items = json!([{"op":"move_file", "path":"one.txt"}]).to_string();
    let args = match row {
        "batch" => vec!["batch", "--items", &items],
        _ => vec!["edit-file", "target.txt", "--old-string", "old", "--new-string", "new", "--base-hash", "absent"],
    };
    let output = invoke(&s, &args);
    assert_eq!(output.status.code(), Some(2), "{row}: {output:?}");
    assert!(output.stdout.is_empty(), "{row}: {output:?}");
    assert_eq!(fs::read(&record).ok().as_deref(), Some(before.as_slice()), "{row}: record changed");
    assert_eq!(fs::read(s.repo.join("one.txt")).unwrap(), b"new\n", "{row}");
    let text = answer(&invoke(&s, &["edit-file", "target.txt", "--old-string", "old", "--new-string", "new"]), 0, "written", row);
    let recovered = entries(field(&text, "recovered"), '[', ']');
    assert_eq!(recovered.len(), 1, "{row}: {text}");
    assert_eq!(field(recovered[0], "batch_id"), format!("\"{id}\""));
    assert_eq!(field(recovered[0], "action"), "\"undone\"");
    assert_eq!(fs::read(s.repo.join("one.txt")).unwrap(), b"old\n");
}

macro_rules! usage_rows {
    ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { recovery_usage($row); })* };
}
usage_rows! {
    recovery_usage_batch => "batch",
    recovery_usage_edit_file => "edit-file",
}

#[test]
fn refuses_paths_before_the_record() {
    let s = Scratch::new();
    fs::write(s.repo.join("a.txt"), "old\n").unwrap();
    let items = json!([
        {"op":"delete_file", "path":"a.txt"},
        {"op":"delete_file", "path":"../outside.txt"}
    ]).to_string();
    let id = sha256::sha256_hex(items.as_bytes());
    let record = s.repo.join(format!(".xiu/batches/{id}.json"));
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    let bytes = json!({"batch_id":id, "state":"done", "files":[]}).to_string();
    fs::write(&record, &bytes).unwrap();
    let text = answer(&invoke(&s, &["batch", "--items", &items]), 1, "refused", "existing record");
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert!(reason.starts_with("item 1: ") && reason.contains("leads out of the repository"), "{text}");
    assert_eq!(fs::read(&record).unwrap(), bytes.as_bytes());
}

#[cfg(unix)]
fn leads_out(row: &str, dangling: bool, moving: bool, hashed: bool, dry_run: bool, done: bool) {
    use std::os::unix::fs::symlink;
    let s = Scratch::new();
    let outside = s.repo.parent().unwrap().join("outside-dir");
    fs::create_dir(&outside).unwrap();
    symlink(&outside, s.repo.join("a")).unwrap();
    symlink(s.repo.join("missing"), s.repo.join("gone")).unwrap();
    fs::write(s.repo.join("keep.txt"), b"keep\n").unwrap();
    let mut item = json!({"op": if moving { "move_file" } else { "delete_file" },
        "path": if dangling { "gone/x.txt" } else { "a/b/x.txt" }});
    if moving { item["destination"] = json!("moved.txt"); }
    if hashed { item["expected_hash"] = json!(sha256::sha256_hex(b"x\n")); }
    let items = json!([item]).to_string();
    let record = s.repo.join(format!(".xiu/batches/{}.json", sha256::sha256_hex(items.as_bytes())));
    let bytes = json!({"batch_id":sha256::sha256_hex(items.as_bytes()), "state":"done", "files":[]}).to_string();
    if done {
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        fs::write(&record, &bytes).unwrap();
    }
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let text = answer(&invoke(&s, &args), 1, "refused", row);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, if dangling { "item 0: gone/x.txt: is under a dangling symlink: gone" }
        else { "item 0: `a/b/x.txt` leads out of the repository." }, "{row}");
    assert_eq!(fs::read(s.repo.join("keep.txt")).unwrap(), b"keep\n", "{row}");
    assert!(!s.repo.join("moved.txt").exists(), "{row}");
    assert_eq!(fs::read_dir(outside).unwrap().count(), 0, "{row}");
    if done { assert_eq!(fs::read(record).unwrap(), bytes.as_bytes(), "{row}"); }
    else { assert!(!s.repo.join(".xiu/batches").exists(), "{row}"); }
}

#[cfg(unix)]
macro_rules! leads_out_rows {
    ($($name:ident => ($dangling:literal, $moving:literal, $hashed:literal, $dry:literal, $done:literal)),* $(,)?) => {
        $(#[test] fn $name() { leads_out(stringify!($name), $dangling, $moving, $hashed, $dry, $done); })*
    };
}
#[cfg(unix)]
leads_out_rows! {
    batch_leads_out_delete => (false, false, false, false, false),
    batch_leads_out_delete_dry => (false, false, false, true, false),
    batch_leads_out_delete_hash => (false, false, true, false, false),
    batch_leads_out_delete_hash_dry => (false, false, true, true, false),
    batch_leads_out_move => (false, true, false, false, false),
    batch_leads_out_move_dry => (false, true, false, true, false),
    batch_leads_out_move_hash => (false, true, true, false, false),
    batch_leads_out_move_hash_dry => (false, true, true, true, false),
    batch_leads_out_dangling_delete => (true, false, false, false, false),
    batch_leads_out_dangling_delete_dry => (true, false, false, true, false),
    batch_leads_out_dangling_delete_hash => (true, false, true, false, false),
    batch_leads_out_dangling_delete_hash_dry => (true, false, true, true, false),
    batch_leads_out_dangling_move => (true, true, false, false, false),
    batch_leads_out_dangling_move_dry => (true, true, false, true, false),
    batch_leads_out_dangling_move_hash => (true, true, true, false, false),
    batch_leads_out_dangling_move_hash_dry => (true, true, true, true, false),
    batch_leads_out_existing_done_record => (false, false, false, false, true),
}

#[cfg(unix)]
fn resolver_swap_batch(dangling: bool, dry_run: bool) {
    use std::os::unix::fs::symlink;
    let s = Scratch::new();
    let outside = s.repo.parent().unwrap().join("outside-dir");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("a.txt"), "old\n").unwrap();
    symlink(&outside, s.repo.join("link")).unwrap();
    symlink(s.repo.join("missing"), s.repo.join("gone")).unwrap();
    let path = if dangling { "gone/x.txt" } else { "link/a.txt" };
    let items = json!([{"op":"edit_file", "path":path, "old_string":"old", "new_string":"new"}]).to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let text = answer(&invoke(&s, &args), 1, "refused", path);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, if dangling { "item 0: gone/x.txt: is under a dangling symlink: gone" }
        else { "item 0: `link/a.txt` leads out of the repository." });
    assert_eq!(fs::read(outside.join("a.txt")).unwrap(), b"old\n");
    assert!(!s.repo.join("missing").exists());
    assert!(!s.repo.join(".xiu/batches").exists());
}

#[cfg(unix)]
macro_rules! resolver_swap_batch_rows {
    ($($name:ident => ($dangling:literal, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { resolver_swap_batch($dangling, $dry); })*
    };
}
#[cfg(unix)]
resolver_swap_batch_rows! {
    resolver_swap_dangling_batch_edit => (true, false),
    resolver_swap_dangling_batch_edit_dry => (true, true),
    resolver_swap_leads_out_batch_edit => (false, false),
    resolver_swap_leads_out_batch_edit_dry => (false, true),
}

#[cfg(unix)]
fn root_first_batch(op: &str, dry_run: bool) {
    use std::os::unix::fs::symlink;
    let s = Scratch::new();
    let outside = s.repo.parent().unwrap().join("outside-dir");
    fs::create_dir(&outside).unwrap();
    symlink(outside.join("missing"), outside.join("gone")).unwrap();
    symlink(&outside, s.repo.join("out")).unwrap();
    let mut item = json!({"op":op, "path":"out/gone/x.txt"});
    match op {
        "edit_file" => { item["old_string"] = json!("old"); item["new_string"] = json!("new"); }
        "move_file" => item["destination"] = json!("moved.txt"),
        _ => {}
    }
    let items = json!([item]).to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let text = answer(&invoke(&s, &args), 1, "refused", op);
    let reason: String = serde_json::from_str(field(&text, "reason")).unwrap();
    assert_eq!(reason, "item 0: `out/gone/x.txt` leads out of the repository.", "{op}");
    let names: Vec<_> = fs::read_dir(&outside).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, ["gone"], "{op}");
    assert!(!outside.join("missing").exists(), "{op}");
    assert!(!s.repo.join("moved.txt").exists(), "{op}");
    assert!(!s.repo.join(".xiu/batches").exists(), "{op}");
}

#[cfg(unix)]
macro_rules! root_first_batch_rows {
    ($($name:ident => ($op:literal, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { root_first_batch($op, $dry); })*
    };
}
#[cfg(unix)]
root_first_batch_rows! {
    root_first_batch_edit => ("edit_file", false),
    root_first_batch_edit_dry => ("edit_file", true),
    root_first_batch_delete => ("delete_file", false),
    root_first_batch_delete_dry => ("delete_file", true),
    root_first_batch_move => ("move_file", false),
    root_first_batch_move_dry => ("move_file", true),
}

#[cfg(unix)]
fn recovery_tells_ting(with_ting: bool) {
    let s = Scratch::new();
    pending(&s, &"1".repeat(64), "one.txt", "new\n");
    pending(&s, &"2".repeat(64), "two.txt", "new\n");
    fs::write(s.repo.join("target.txt"), "old\n").unwrap();
    let mut command = s.command();
    if with_ting { s.fake_ting(&mut command, r#"{"parses":true}"#); }
    let output = command.arg("--json").arg("--repo").arg(&s.repo)
        .args(["edit-file", "target.txt", "--old-string", "old", "--new-string", "new"]).output().unwrap();
    let text = answer(&output, 0, "written", "recovery notification");
    if with_ting {
        let log = fs::read_to_string(s.repo.parent().unwrap().join("ting-changed")).unwrap_or_default();
        let lines: Vec<_> = log.lines().filter(|line| {
            let args: Vec<_> = line.split_whitespace().collect();
            args.contains(&"one.txt") && args.contains(&"two.txt")
        }).collect();
        assert_eq!(lines.len(), 1, "changed calls: {log:?}");
    } else {
        assert!(field(&text, "reason").contains("Code Chi Ting was not told of the change"), "{text}");
        let next = field(&text, "next");
        for token in ["ccting changed", "one.txt", "two.txt", "target.txt"] {
            assert!(next.contains(token), "missing {token}: {text}");
        }
    }
}

#[cfg(unix)]
macro_rules! ting_recovery_rows {
    ($($name:ident => $with_ting:literal),* $(,)?) => { $(#[test] fn $name() { recovery_tells_ting($with_ting); })* };
}
#[cfg(unix)]
ting_recovery_rows! {
    recovery_tells_ting_available => true,
    recovery_tells_ting_unavailable => false,
}

fn batch_dotdot(op: &str, dry_run: bool, json_output: bool) {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("a")).unwrap();
    fs::write(s.repo.join("b.rs"), "old\n").unwrap();
    let items = match op {
        "edit_file" => json!([{"op":op, "path":"a/../b.rs", "old_string":"old", "new_string":"new"}]),
        "delete_file" => json!([{"op":op, "path":"a/../b.rs"}]),
        "move_file" => json!([{"op":op, "path":"b.rs", "destination":"a/../b.rs"}]),
        _ => panic!("unknown op: {op}"),
    }.to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let mut command = s.command();
    if json_output { command.arg("--json"); }
    let output = command.arg("--repo").arg(fs::canonicalize(&s.repo).unwrap()).args(args).output().unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "stdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&output.stderr));
    let reason = "item 0: `a/../b.rs` has a `..` part; give the path from the repository root without one.";
    if json_output {
        assert_eq!(field(stdout, "outcome"), "\"refused\"");
        assert_eq!(serde_json::from_str::<String>(field(stdout, "reason")).unwrap(), reason);
    } else {
        assert!(stdout.lines().any(|line| line == format!("reason: {reason}")), "{stdout}");
    }
    assert_eq!(fs::read(s.repo.join("b.rs")).unwrap(), b"old\n");
    assert!(fs::read_dir(s.repo.join("a")).unwrap().next().is_none());
}

macro_rules! batch_dotdot_rows {
    ($($name:ident => ($op:literal, $dry:literal, $json:literal)),* $(,)?) => {
        $(#[test] fn $name() { batch_dotdot($op, $dry, $json); })*
    };
}
batch_dotdot_rows! {
    batch_dotdot_edit_text => ("edit_file", false, false),
    batch_dotdot_edit_json => ("edit_file", false, true),
    batch_dotdot_edit_dry_text => ("edit_file", true, false),
    batch_dotdot_edit_dry_json => ("edit_file", true, true),
    batch_dotdot_delete_text => ("delete_file", false, false),
    batch_dotdot_delete_json => ("delete_file", false, true),
    batch_dotdot_delete_dry_text => ("delete_file", true, false),
    batch_dotdot_delete_dry_json => ("delete_file", true, true),
    batch_dotdot_move_text => ("move_file", false, false),
    batch_dotdot_move_json => ("move_file", false, true),
    batch_dotdot_move_dry_text => ("move_file", true, false),
    batch_dotdot_move_dry_json => ("move_file", true, true),
}
