//! The report line for one acceptance item: held for the length of the item's test, it writes the verdict when
//! dropped, so a panicking item still reports FAIL.

use super::binary::binary;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub struct Item {
    id: &'static str,
    title: &'static str,
}

impl Item {
    pub fn new(id: &'static str, title: &'static str) -> Item {
        Item { id, title }
    }
}

impl Drop for Item {
    // With ACCEPT_REPORT unset or empty nothing is written. Write errors are ignored: a report that cannot be
    // written must not panic during an unwind, which would abort and hide the test's own result.
    fn drop(&mut self) {
        let verdict = if binary().is_none() {
            "not run"
        } else if std::thread::panicking() {
            "FAIL"
        } else {
            "PASS"
        };
        let Some(path) = std::env::var_os("ACCEPT_REPORT").filter(|p| !p.is_empty()) else { return };
        let path = Path::new(&path);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{}: {}: {}", self.id, self.title, verdict);
        }
    }
}
