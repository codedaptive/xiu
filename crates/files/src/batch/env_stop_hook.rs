use super::{stop_after, StopHook};

pub(crate) struct EnvStopHook;

impl StopHook for EnvStopHook {
    fn after_item(&self, done: usize) {
        if stop_after(std::env::var("XIU_TEST_STOP_AFTER").ok().as_deref()) == Some(done) {
            std::process::exit(9);
        }
    }
}
