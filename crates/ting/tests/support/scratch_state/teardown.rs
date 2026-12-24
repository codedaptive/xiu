use super::{bounded, ScratchState, TeardownReport};

impl ScratchState {
    pub fn teardown(&mut self) -> TeardownReport {
        self.torn_down = true;
        let path = self.path.clone();
        let report = bounded("ccting daemon --stop (teardown_state_dir)", move || {
            ting::teardown_state_dir(&path)
        });
        std::env::remove_var("CCTING_STATE_DIR");
        for (name, previous) in self.saved_env.drain(..) {
            match previous {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
        report
    }
}
