use super::{failure_message, retry_teardown, ScratchState};
use std::time::Duration;

impl ScratchState {
    #[allow(dead_code, reason = "scratch_state_teardown calls teardown itself")]
    pub fn finish(&mut self) -> Result<(), String> {
        let report = retry_teardown(
            || self.teardown(),
            std::thread::sleep,
            Duration::from_millis(100),
            Duration::from_secs(5),
        );
        failure_message(&self.path, &report).map_or(Ok(()), Err)
    }
}
