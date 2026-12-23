// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::process::Output;

#[cfg(unix)]
use super::sha256;

#[cfg(unix)]
const STEP: &str = "recover it from a session without walls";

fn invoke(s: &Scratch, walls: bool, args: &[&str]) -> Output {
    let mut command = s.command();
    if walls { command.env("CODETEAM_ZONE_WALLS", "inside"); }
    command.arg("--json").arg("--repo").arg(&s.repo).args(args).output().unwrap()
}

fn answer(output: &Output, code: i32, outcome: &str) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(output.status.code(), Some(code), "stdout: {text}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(value["outcome"], outcome, "{text}");
    value
}

fn batch(s: &Scratch, path: &str) -> String {
    fs::write(s.repo.join(path), "old\n").unwrap();
    let items = json!([{"op":"edit_file", "path":path, "old_string":"old", "new_string":"new"}]).to_string();
    let result = answer(&invoke(s, false, &["batch", "--items", &items]), 0, "written");
    result["batch_id"].as_str().unwrap().to_owned()
}

#[cfg(unix)]
fn setup() -> Scratch {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::create_dir(s.repo.join("outside")).unwrap();
    std::os::unix::fs::symlink("../inside", s.repo.join("outside/in")).unwrap();
    s
}

#[cfg(unix)]
fn pending(s: &Scratch, file: Value) -> (String, Vec<u8>) {
    let id = "1".repeat(64);
    let path = s.repo.join(format!(".xiu/batches/{id}.json"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let files = if file.is_array() { file } else { json!([file]) };
    let bytes = json!({"batch_id":id, "state":"pending", "files":files}).to_string().into_bytes();
    fs::write(path, &bytes).unwrap();
    (id, bytes)
}

#[cfg(unix)]
fn pending_write(s: &Scratch) -> (String, Vec<u8>) {
    pending(s, json!({"op":"write", "path":"outside/in/a.txt", "destination":null,
        "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"),
        "new_hash":sha256::sha256_hex(b"new\n")}))
}

#[cfg(unix)]
fn assert_kept(value: &Value, id: &str, paths: &[&str], refused: bool) {
    assert_eq!(value["kept"], json!([{"batch_id":id, "paths":paths}]), "{value}");
    let next = value["next"].as_str().unwrap();
    if refused {
        assert_eq!(next, STEP, "{value}");
        assert!(value["reason"].as_str().unwrap().contains(id), "{value}");
    } else {
        assert!(next.ends_with(STEP), "{value}");
    }
}

#[cfg(unix)]
fn assert_record(s: &Scratch, id: &str, bytes: &[u8]) {
    assert_eq!(fs::read(s.repo.join(format!(".xiu/batches/{id}.json"))).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn kept_overlap_refused_equal() {
    let s = setup();
    fs::write(s.repo.join("inside/a.txt"), "new\n").unwrap();
    let (id, bytes) = pending_write(&s);
    let output = invoke(&s, true, &["write", "inside/a.txt", "--content", "other\n"]);
    let value = answer(&output, 1, "refused");
    assert_kept(&value, &id, &["outside/in/a.txt"], true);
    assert_eq!(fs::read(s.repo.join("inside/a.txt")).unwrap(), b"new\n");
    assert_record(&s, &id, &bytes);

    let output = invoke(&s, true, &["write", "inside/b.txt", "--content", "bee\n"]);
    let value = answer(&output, 0, "written");
    assert_kept(&value, &id, &["outside/in/a.txt"], false);
    assert_eq!(fs::read(s.repo.join("inside/b.txt")).unwrap(), b"bee\n");
    assert_record(&s, &id, &bytes);
}

#[cfg(unix)]
#[test]
fn kept_link_delete_own_location_written() {
    let s = setup();
    let (id, bytes) = pending(&s, json!({"op":"delete", "path":"outside/in", "destination":null,
        "old_content":null, "old_hash":sha256::sha256_hex(b"link:../inside"),
        "new_hash":null, "link":"../inside"}));
    let output = invoke(&s, true, &["write", "inside/c.txt", "--content", "see\n"]);
    let value = answer(&output, 0, "written");
    assert_kept(&value, &id, &["outside/in"], false);
    assert_eq!(fs::read(s.repo.join("inside/c.txt")).unwrap(), b"see\n");
    assert_record(&s, &id, &bytes);
}

#[cfg(unix)]
fn kept_link_move_own_location_written(source: &str, destination: &str) {
    let s = setup();
    let (id, bytes) = pending(&s, json!({"op":"move", "path":source, "destination":destination,
        "old_content":null, "old_hash":sha256::sha256_hex(b"link:../inside"),
        "new_hash":null, "link":"../inside"}));
    let output = invoke(&s, true, &["write", "inside/c.txt", "--content", "see\n"]);
    let value = answer(&output, 0, "written");
    assert_kept(&value, &id, &[source, destination], false);
    assert_eq!(fs::read(s.repo.join("inside/c.txt")).unwrap(), b"see\n");
    assert_record(&s, &id, &bytes);
}

#[cfg(unix)]
macro_rules! kept_link_move_rows {
    ($($name:ident => ($source:literal, $destination:literal)),* $(,)?) => {
        $(#[test] fn $name() { kept_link_move_own_location_written($source, $destination); })*
    };
}
#[cfg(unix)]
kept_link_move_rows! {
    kept_link_move_source_own_location_written => ("outside/in", "outside/moved"),
    kept_link_move_destination_own_location_written => ("outside/gone", "outside/in"),
}

#[cfg(unix)]
#[test]
fn kept_overlap_refused_dangling() {
    let s = setup();
    std::os::unix::fs::symlink("../missing", s.repo.join("outside/dang")).unwrap();
    let (id, bytes) = pending(&s, json!({"op":"delete", "path":"outside/dang", "destination":null,
        "old_content":null, "old_hash":sha256::sha256_hex(b"link:../missing"),
        "new_hash":null, "link":"../missing"}));
    let output = invoke(&s, true, &["write", "outside/dang/a.txt", "--content", "other\n"]);
    let value = answer(&output, 1, "refused");
    assert_kept(&value, &id, &["outside/dang"], true);
    assert!(!s.repo.join("missing/a.txt").exists());
    assert!(!s.repo.join("outside/dang/a.txt").exists());
    assert_record(&s, &id, &bytes);
}

#[cfg(unix)]
#[test]
fn kept_undo_overlap_refused() {
    let s = setup();
    let done = batch(&s, "inside/a.txt");
    let (id, bytes) = pending_write(&s);
    let output = invoke(&s, true, &["undo", &done]);
    let value = answer(&output, 1, "refused");
    assert_kept(&value, &id, &["outside/in/a.txt"], true);
    assert_eq!(fs::read(s.repo.join("inside/a.txt")).unwrap(), b"new\n");
    assert!(s.repo.join(format!(".xiu/batches/{done}.json")).exists());
    assert_record(&s, &id, &bytes);
}

#[test]
fn kept_undo_outside_path_refused() {
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    fs::create_dir(s.repo.join("outside")).unwrap();
    let done = batch(&s, "outside/b.txt");
    let output = invoke(&s, true, &["undo", &done]);
    let value = answer(&output, 1, "refused");
    assert!(value.get("kept").is_none(), "{value}");
    assert_eq!(fs::read(s.repo.join("outside/b.txt")).unwrap(), b"new\n");
}

#[cfg(unix)]
#[test]
fn kept_overlap_refused_inside_side() {
    let s = setup();
    fs::write(s.repo.join("inside/a.txt"), "old\n").unwrap();
    let (id, bytes) = pending(&s, json!([
        {"op":"write", "path":"outside/out.txt", "destination":null,
         "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"),
         "new_hash":sha256::sha256_hex(b"new\n")},
        {"op":"write", "path":"inside/a.txt", "destination":null,
         "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"),
         "new_hash":sha256::sha256_hex(b"new\n")}
    ]));
    let output = invoke(&s, true, &["write", "inside/a.txt", "--content", "x"]);
    let value = answer(&output, 1, "refused");
    assert_kept(&value, &id, &["outside/out.txt"], true);
    assert_eq!(fs::read(s.repo.join("inside/a.txt")).unwrap(), b"old\n");
    assert_record(&s, &id, &bytes);
}

#[cfg(unix)]
fn kept_edit_row(batch: bool, row: &str, dry_run: bool) {
    use super::edit::{found, BEFORE, NEW, OLD};
    use std::os::unix::fs::PermissionsExt;

    let s = setup();
    let file = s.repo.join("inside/a.txt");
    let contents = if row == "stale" { format!("{BEFORE}extra\n") } else { BEFORE.to_owned() };
    fs::write(&file, &contents).unwrap();
    let (id, bytes) = pending(&s, json!([
        {"op":"write", "path":"outside/out.txt", "destination":null,
         "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"), "new_hash":sha256::sha256_hex(b"new\n")},
        {"op":"write", "path":"inside/a.txt", "destination":null,
         "old_content":"6f6c640a", "old_hash":sha256::sha256_hex(b"old\n"), "new_hash":sha256::sha256_hex(b"new\n")}
    ]));
    let mut symbol: Value = serde_json::from_str(&found()).unwrap();
    symbol["id"] = json!("inside/a.txt::f");
    symbol["file"] = json!("inside/a.txt");
    let symbol = match row {
        "ambiguous" => json!({"candidates":[
            {"id":"inside/a.txt::f", "name":"f", "kind":"function", "file":"inside/a.txt", "start_line":2, "end_line":2, "start_byte":10, "end_byte":23, "hash":"unused"},
            {"id":"other.rs::f", "name":"f", "kind":"function", "file":"other.rs", "start_line":9, "end_line":9, "start_byte":0, "end_byte":13, "hash":"unused"}
        ]}),
        "not_found" => json!({"not_found":"f was not found."}),
        _ => symbol,
    };
    let name = if row == "ambiguous" || row == "not_found" { "f" } else { "inside/a.txt::f" };
    let old = if row == "old_source" { "not in the file" } else { OLD };
    let parse = if row == "parse" {
        r#"{"parses":false,"errors":[{"line":7,"col":4,"message":"syntax error"}]}"#
    } else { r#"{"parses":true}"# };
    if row == "unreadable" {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&file).is_ok() {
            fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
            panic!("cannot prove the file is never read: a mode-000 file is readable here (running as root)");
        }
    }
    let mut command = s.command();
    s.fake_ting(&mut command, parse);
    command.env("CODETEAM_ZONE_WALLS", "inside").env("TING_SYMBOL", symbol.to_string()).arg("--json");
    if batch {
        let items = json!([{"op":"edit", "symbol":name, "old_source":old, "new_source":NEW}]).to_string();
        command.args(["batch", "--items", &items]);
    } else {
        command.args(["edit", name, "--old-source", old, "--new-source", NEW]);
    }
    if dry_run { command.arg("--dry-run"); }
    let output = command.output().unwrap();
    if row == "unreadable" { fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap(); }
    assert_eq!(fs::read(&file).unwrap(), contents.as_bytes());
    assert_record(&s, &id, &bytes);
    let value = answer(&output, 1, "refused");
    let reason = value["reason"].as_str().unwrap();
    if row == "ambiguous" || row == "not_found" {
        let expected = if row == "ambiguous" { "f names 2 symbols, so nothing was changed." } else { "f was not found." };
        assert_eq!(reason, if batch { format!("item 0: {expected}") } else { expected.to_owned() });
    } else {
        assert_kept(&value, &id, &["outside/out.txt"], true);
        assert!(reason.contains("overlaps batch "), "{value}");
        assert!(reason.starts_with(if batch { "item 0: " } else { "`inside/a.txt` overlaps batch" }), "{value}");
    }
}

#[cfg(unix)]
macro_rules! kept_edit_rows {
    ($($name:ident => ($batch:literal, $row:literal, $dry:literal)),* $(,)?) => {
        $(#[test] fn $name() { kept_edit_row($batch, $row, $dry); })*
    };
}
#[cfg(unix)]
kept_edit_rows! {
    kept_edit_stale => (false, "stale", false),
    kept_edit_stale_dry => (false, "stale", true),
    kept_edit_old_source => (false, "old_source", false),
    kept_edit_old_source_dry => (false, "old_source", true),
    kept_edit_parse => (false, "parse", false),
    kept_edit_parse_dry => (false, "parse", true),
    kept_edit_unreadable => (false, "unreadable", false),
    kept_edit_unreadable_dry => (false, "unreadable", true),
    kept_batch_edit_stale => (true, "stale", false),
    kept_batch_edit_stale_dry => (true, "stale", true),
    kept_batch_edit_old_source => (true, "old_source", false),
    kept_batch_edit_old_source_dry => (true, "old_source", true),
    kept_batch_edit_parse => (true, "parse", false),
    kept_batch_edit_parse_dry => (true, "parse", true),
    kept_batch_edit_unreadable => (true, "unreadable", false),
    kept_batch_edit_unreadable_dry => (true, "unreadable", true),
    kept_edit_ambiguous => (false, "ambiguous", false),
    kept_edit_not_found => (false, "not_found", false),
    kept_batch_edit_ambiguous => (true, "ambiguous", false),
    kept_batch_edit_not_found => (true, "not_found", false),
}
