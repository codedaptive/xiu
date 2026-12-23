use std::path::Path;

#[derive(Clone, Copy)]
pub struct WriteScope<'a> {
    pub disk: &'a dyn files::Disk,
    pub repo: &'a Path,
    pub walls: Option<&'a str>,
    pub stop: Option<&'a dyn files::StopHook>,
}
