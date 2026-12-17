use super::{ScratchState, TeardownReport};

impl ScratchState {
    pub fn teardown(&mut self) -> TeardownReport {
        let stop = self.stop();
        self.finish(stop)
    }
}
