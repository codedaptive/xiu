use super::CALL_BOUND;
use std::sync::mpsc::{self, RecvTimeoutError};

pub fn bounded<T: Send + 'static>(
    call: &str,
    run: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    let (sender, receiver) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let _ = sender.send(run());
    });
    match receiver.recv_timeout(CALL_BOUND) {
        Ok(value) => Ok(value),
        Err(RecvTimeoutError::Timeout) => Err(format!(
            "{call} did not answer within {} s",
            CALL_BOUND.as_secs()
        )),
        Err(RecvTimeoutError::Disconnected) => std::panic::resume_unwind(worker.join().unwrap_err()),
    }
}
