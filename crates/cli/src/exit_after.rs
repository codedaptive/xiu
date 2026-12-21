pub(crate) struct ExitAfter(pub(crate) usize);

impl files::StopHook for ExitAfter {
    fn after_item(&self, done: usize) {
        if done == self.0 {
            std::process::exit(9);
        }
    }
}
