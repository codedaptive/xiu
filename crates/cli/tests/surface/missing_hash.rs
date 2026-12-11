use super::sha256::sha256_hex;
use super::support::{field, Scratch};
use serde_json::json;
use std::fs;
use std::process::Output;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn answer(s: &Scratch, output: Output, code: i32, under_file: bool) {
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(code), "stdout: {text}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(field(&text, "outcome"), if code == 4 { "\"stale\"" } else { "\"refused\"" }, "{text}");
    if under_file { assert!(field(&text, "reason").contains("is under a file, not a folder"), "{text}"); }
    assert_eq!(fs::read(s.repo.join("plain")).unwrap(), b"plain\n");
    assert_eq!(sha256_hex(&fs::read(s.repo.join("existing.txt")).unwrap()), sha256_hex(b"existing\n"));
    for path in ["missing.txt", "other.txt", "moved.txt", "nofolder"] {
        assert!(!s.repo.join(path).exists(), "created {path}");
    }
    let records = s.repo.join(".xiu/batches");
    if records.exists() {
        assert!(fs::read_dir(records).unwrap().all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")));
    }
}

fn setup() -> Scratch {
    let s = Scratch::new();
    fs::write(s.repo.join("plain"), b"plain\n").unwrap();
    fs::write(s.repo.join("existing.txt"), b"existing\n").unwrap();
    s
}

fn batch_case(row: &str, dry_run: bool) {
    let s = setup();
    let items = match row {
        "delete" => json!([{ "op":"delete_file", "path":"missing.txt", "expected_hash":HASH }]),
        "move" => json!([{ "op":"move_file", "path":"missing.txt", "destination":"moved.txt", "expected_hash":HASH }]),
        "delete_no_hash" => json!([{ "op":"delete_file", "path":"missing.txt" }]),
        "move_no_hash" => json!([{ "op":"move_file", "path":"missing.txt", "destination":"moved.txt" }]),
        "under_file" => json!([{ "op":"delete_file", "path":"plain/x.rs", "expected_hash":HASH }]),
        "edit" => json!([{ "op":"edit_file", "path":"missing.txt", "old_string":"old", "new_string":"new", "base_hash":HASH }]),
        "delete_missing_folder" => json!([{ "op":"delete_file", "path":"nofolder/x.txt", "expected_hash":HASH }]),
        "move_missing_folder" => json!([{ "op":"move_file", "path":"nofolder/x.txt", "destination":"moved.txt", "expected_hash":HASH }]),
        "first_item" => json!([
            { "op":"delete_file", "path":"missing.txt", "expected_hash":HASH },
            { "op":"delete_file", "path":"other.txt" }
        ]),
        _ => unreachable!(),
    }.to_string();
    let mut args = vec!["batch", "--items", &items];
    if dry_run { args.push("--dry-run"); }
    let output = s.command().arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap();
    answer(&s, output, if row.ends_with("no_hash") || row == "under_file" { 1 } else { 4 }, row == "under_file");
}

fn file_case(verb: &str, under_file: bool, dry_run: bool) {
    let s = setup();
    let path = if under_file { "plain/x.rs" } else { "missing.txt" };
    let mut args = if verb == "write" {
        vec![verb, path, "--content", "new", "--base-hash", HASH]
    } else {
        vec![verb, path, "--old-string", "old", "--new-string", "new", "--base-hash", HASH]
    };
    if dry_run { args.push("--dry-run"); }
    let output = s.command().arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap();
    answer(&s, output, if under_file { 1 } else { 4 }, under_file);
}

macro_rules! batch_rows {
    ($($name:ident => ($row:literal, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { batch_case($row, $dry); })*
    };
}
batch_rows! {
    missing_hash_batch_delete => ("delete", false),
    missing_hash_batch_delete_dry_run => ("delete", true),
    missing_hash_batch_move => ("move", false),
    missing_hash_batch_move_dry_run => ("move", true),
    missing_hash_batch_delete_no_hash => ("delete_no_hash", false),
    missing_hash_batch_delete_no_hash_dry_run => ("delete_no_hash", true),
    missing_hash_batch_move_no_hash => ("move_no_hash", false),
    missing_hash_batch_move_no_hash_dry_run => ("move_no_hash", true),
    missing_hash_batch_delete_under_file => ("under_file", false),
    missing_hash_batch_delete_under_file_dry_run => ("under_file", true),
    missing_hash_batch_edit => ("edit", false),
    missing_hash_batch_edit_dry_run => ("edit", true),
    missing_hash_batch_delete_missing_folder => ("delete_missing_folder", false),
    missing_hash_batch_delete_missing_folder_dry_run => ("delete_missing_folder", true),
    missing_hash_batch_move_missing_folder => ("move_missing_folder", false),
    missing_hash_batch_move_missing_folder_dry_run => ("move_missing_folder", true),
    missing_hash_batch_first_item => ("first_item", false),
    missing_hash_batch_first_item_dry_run => ("first_item", true),
}

macro_rules! file_rows {
    ($($name:ident => ($verb:literal, $under:literal, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { file_case($verb, $under, $dry); })*
    };
}
file_rows! {
    missing_hash_write => ("write", false, false),
    missing_hash_write_dry_run => ("write", false, true),
    missing_hash_edit_file => ("edit-file", false, false),
    missing_hash_edit_file_dry_run => ("edit-file", false, true),
    missing_hash_write_under_file => ("write", true, false),
    missing_hash_write_under_file_dry_run => ("write", true, true),
    missing_hash_edit_file_under_file => ("edit-file", true, false),
    missing_hash_edit_file_under_file_dry_run => ("edit-file", true, true),
}
