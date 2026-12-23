#[derive(Clone, Copy)]
pub struct Host<'a> {
    pub disk: &'a dyn files::Disk,
    pub env: &'a dyn Fn(&str) -> Option<String>,
    pub now_secs: &'a dyn Fn() -> u64,
    pub moot: &'a dyn crate::moot::MootRunner,
    pub stop: Option<&'a dyn files::StopHook>,
}
