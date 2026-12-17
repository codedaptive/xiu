use super::{raise_failure, ScratchState};

impl Drop for ScratchState {
    fn drop(&mut self) {
        if self.torn_down {
            return;
        }
        let report = self.teardown();
        raise_failure(&self.path, &report);
    }
}
