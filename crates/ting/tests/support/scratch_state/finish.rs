use super::{failure_message, ScratchState};

impl ScratchState {
    #[allow(dead_code, reason = "scratch_state_teardown calls teardown itself")]
    pub fn finish(&mut self) -> Result<(), String> {
        let report = self.teardown();
        failure_message(&self.path, &report).map_or(Ok(()), Err)
    }
}
