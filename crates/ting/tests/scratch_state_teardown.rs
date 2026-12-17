// codechi:test zit
#[path = "support/scratch_state.rs"]
mod scratch_state;

use scratch_state::ScratchState;
#[cfg(unix)]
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

#[cfg(unix)]
#[test]
fn drop_with_marker_left_keeps_folder_and_panics_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    let _path = hold_path();
    let state = ScratchState::new();
    let folder = PathBuf::from(std::env::var_os("CCTING_STATE_DIR").unwrap());
    std::fs::write(folder.join("builder.pid"), "not-a-pid").unwrap();
    let bin = PathBuf::from(format!(
        "/tmp/ting-stub-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&bin).unwrap();
    let stub = bin.join("ccting");
    std::fs::write(
        &stub,
        "#!/bin/sh\nprintf '%s\\n%s\\n' \"$CCTING_STATE_DIR\" \"$*\" > \"${0%/*}/stop-reached\"\nexit 0\n",
    ).unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH");
    let paths = std::iter::once(bin.clone()).chain(path.iter().flat_map(std::env::split_paths));
    std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
    std::env::remove_var("CCTING_STATE_DIR");

    let raised = catch_unwind(AssertUnwindSafe(|| drop(state)));
    match path {
        Some(path) => std::env::set_var("PATH", path),
        None => std::env::remove_var("PATH"),
    }
    let kept = folder.join("builder.pid").exists();
    let recorded = std::fs::read_to_string(bin.join("stop-reached"));
    remove_left(&bin);
    remove_left(&folder);
    assert!(kept);
    assert_eq!(recorded.unwrap(), format!("{}\ndaemon --stop\n", folder.display()));
    let message = raised.unwrap_err().downcast::<String>().unwrap();
    assert_eq!(
        *message,
        format!("failed to clean up {}: markers still present: builder.pid; folder kept", folder.display())
    );
}
