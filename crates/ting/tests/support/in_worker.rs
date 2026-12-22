use super::{run_worker, CALL_BOUND};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WORKER_BOUND: Duration = CALL_BOUND.saturating_mul(20);
const WORKER: &str = "TING_TEST_WORKER";
static LOCK: Mutex<()> = Mutex::new(());

pub fn in_worker(body: impl FnOnce()) {
    if let Some(done) = std::env::var_os(WORKER) {
        body();
        std::fs::write(done, []).unwrap();
        return;
    }

    let thread = std::thread::current();
    let name = thread.name().expect("in_worker requires a named test thread");
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let done = std::env::temp_dir().join(format!(
        "ting-worker-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let output = run_worker(name, &[(WORKER, done.as_os_str())], WORKER_BOUND)
        .unwrap_or_else(|message| panic!("{name} worker: {message}"));
    let finished = std::fs::remove_file(done).is_ok();
    assert!(
        output.status.success() && finished,
        "{name} worker exited with {status} (body finished: {finished}); stderr: {stderr:?}; stdout: {stdout:?}",
        status = output.status,
        stderr = String::from_utf8_lossy(&output.stderr),
        stdout = String::from_utf8_lossy(&output.stdout)
    );
}
