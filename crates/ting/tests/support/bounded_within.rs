use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const TIMEOUT_EXIT: i32 = 124;

pub fn bounded_within<T: Send + 'static>(
    bound: Duration,
    call: &str,
    run: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let _ = sender.send(run());
    });
    match receiver.recv_timeout(bound) {
        Ok(value) => value,
        Err(RecvTimeoutError::Disconnected) => std::panic::resume_unwind(worker.join().unwrap_err()),
        Err(RecvTimeoutError::Timeout) => {
            let state = std::env::var_os("CCTING_STATE_DIR").unwrap_or_else(|| "none".into());
            let repo = std::env::var_os("TING_TEST_REPO").unwrap_or_else(|| "none".into());
            eprintln!(
                "{call} did not answer within {bound:?}; exited without cleanup; kept state folder {}; kept repository folder {}",
                state.to_string_lossy(),
                repo.to_string_lossy()
            );
            std::process::exit(TIMEOUT_EXIT);
        }
    }
}
