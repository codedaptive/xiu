#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::{undo_batch_within, FilesError};
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn undo_batch_within_refuses_done_record_behind_xiu_link() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"in/x","destination":null,"old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}}]}}"#);
    fs::create_dir(root.join("in")).unwrap();
    fs::write(root.join("in/x"), b"new\n").unwrap();
    fs::create_dir(outside.path().join("batches")).unwrap();
    let record_file = outside.path().join(format!("batches/{id}.json"));
    fs::write(&record_file, &record).unwrap();
    symlink(outside.path(), root.join(".xiu")).unwrap();

    let outcome = undo_batch_within(root, None, id);
    assert!(matches!(outcome, Err(FilesError::Refused { .. })), "{outcome:?}");
    assert_eq!(fs::read(root.join("in/x")).unwrap(), b"new\n");
    assert_eq!(fs::read_link(root.join(".xiu")).unwrap(), outside.path());
    assert_eq!(fs::read_dir(root).unwrap().count(), 2);
    assert_eq!(fs::read_dir(root.join("in")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
    assert_eq!(fs::read_dir(outside.path().join("batches")).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(record_file).unwrap(), record);
}
