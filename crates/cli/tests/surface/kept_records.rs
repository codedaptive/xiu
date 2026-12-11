use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::process::Output;

#[cfg(unix)]
use super::sha256;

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
