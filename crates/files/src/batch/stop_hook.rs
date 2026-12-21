pub trait StopHook {
    fn after_item(&self, done: usize);
}
