use super::binary::binary;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub struct Item {
    id: &'static str,
    title: &'static str,
    ting: bool,
}

impl Item {
    pub fn new(id: &'static str, title: &'static str) -> Item {
        Item { id, title, ting: false }
    }

    pub fn with_ting(id: &'static str, title: &'static str) -> Item {
        Item { id, title, ting: true }
    }

    pub fn runs(&self) -> bool {
        binary().is_some() && (!self.ting || ting_on_path())
    }
}

fn ting_on_path() -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path).any(|dir| {
        dir.join("ccting").is_file() || (cfg!(windows) && dir.join("ccting.exe").is_file())
    })
}

impl Drop for Item {
    fn drop(&mut self) {
        let verdict = if !self.runs() {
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
