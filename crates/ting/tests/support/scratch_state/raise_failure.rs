use super::{failure_message, TeardownReport};
use std::path::Path;

pub fn raise_failure(folder: &Path, report: &TeardownReport) {
    if let Some(message) = failure_message(folder, report) {
        if std::thread::panicking() {
            eprintln!("{message}");
        } else {
            panic!("{message}");
        }
    }
}
