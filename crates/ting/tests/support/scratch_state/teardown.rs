use super::{ScratchState, TeardownReport};

impl ScratchState {
    pub fn teardown(&mut self) -> TeardownReport {
        self.torn_down = true;
        let report = ting::teardown_state_dir(&self.path);
        std::env::remove_var("CCTING_STATE_DIR");
        report
    }
}
