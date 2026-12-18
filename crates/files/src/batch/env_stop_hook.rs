use super::{stop_after, StopHook};

pub(crate) struct EnvStopHook {
    stop: Option<usize>,
}

impl EnvStopHook {
    pub(crate) fn from_env() -> Self {
        Self {
            stop: stop_after(std::env::var("XIU_TEST_STOP_AFTER").ok().as_deref()),
        }
    }
}

impl StopHook for EnvStopHook {
    fn after_item(&self, done: usize) {
        if self.stop == Some(done) {
            std::process::exit(9);
        }
    }
}
