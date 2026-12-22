// codechi:test zut
use super::append_savings_log::append_savings_log;
use files::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn append_savings_log_rotates_at_the_size_bound() {
    let log = Path::new("/home/u/.xiu/savings.jsonl");
    let rotated = log.with_extension("jsonl.1");
    let mut failures = Vec::new();
    for (case, len, should_rotate) in [
        ("below", 16 * 1024 * 1024 - 1, false),
        ("at bound", 16 * 1024 * 1024, true),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(log.parent().unwrap()).unwrap();
        let old = vec![b'x'; len];
        disk.write_new(log, &old).unwrap();
        append_savings_log(&disk, log, "new");
        if should_rotate {
            if !disk.read(&rotated).is_ok_and(|bytes| bytes == old) {
                failures.push(format!("{case}: rotated log does not contain the old bytes"));
            }
            if !disk.read(log).is_ok_and(|bytes| bytes == b"new\n") {
                failures.push(format!("{case}: log does not contain the new line"));
            }
        } else {
            if disk.symlink_metadata(&rotated).is_ok() {
                failures.push(format!("{case}: log was rotated"));
            }
            if !disk.symlink_metadata(log).is_ok_and(|entry| entry.len == 16 * 1024 * 1024 - 1 + 4) {
                failures.push(format!("{case}: appended log has the wrong length"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
