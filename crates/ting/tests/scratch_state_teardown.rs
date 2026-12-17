// codechi:test zit
#[path = "support/scratch_state.rs"]
mod scratch_state;

use scratch_state::ScratchState;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static PATH_LOCK: Mutex<()> = Mutex::new(());

fn hold_path() -> MutexGuard<'static, ()> {
    PATH_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn remove_left(folder: &Path) {
    if folder.exists() {
        std::fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
fn teardown_sends_stop_for_lone_builder() {
    let _path = hold_path();
    let mut state = ScratchState::new();
    let folder = PathBuf::from(std::env::var_os("CCTING_STATE_DIR").unwrap());
    std::fs::write(folder.join("builder.pid"), "not-a-pid").unwrap();

    let report = state.teardown();
    remove_left(&folder);
    let output = report.stop.unwrap().unwrap();
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success());
    assert!(printed.contains("No Ting server running"), "{printed}");
}

#[test]
fn drop_with_marker_left_keeps_folder_and_panics_naming_it() {
    let _path = hold_path();
    let state = ScratchState::new();
    let folder = PathBuf::from(std::env::var_os("CCTING_STATE_DIR").unwrap());
    std::fs::write(folder.join("builder.pid"), "not-a-pid").unwrap();
    let empty_bin = folder.join("empty-bin");
    std::fs::create_dir(&empty_bin).unwrap();
    let path = std::env::var_os("PATH");
    std::env::set_var("PATH", &empty_bin);

    let raised = catch_unwind(AssertUnwindSafe(|| drop(state)));
    match path {
        Some(path) => std::env::set_var("PATH", path),
        None => std::env::remove_var("PATH"),
    }
    let kept = folder.join("builder.pid").exists();
    remove_left(&folder);
    let message = raised.unwrap_err().downcast::<String>().unwrap();
    assert!(kept);
    assert!(
        message.starts_with(&format!("failed to clean up {}: ", folder.display())),
        "{message}"
    );
    assert!(
        message.ends_with("; markers still present: builder.pid; folder kept"),
        "{message}"
    );
}
