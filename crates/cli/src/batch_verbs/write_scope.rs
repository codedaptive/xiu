use std::path::Path;

#[derive(Clone, Copy)]
pub struct WriteScope<'a> {
    pub repo: &'a Path,
    pub walls: Option<&'a str>,
    pub stop: Option<&'a dyn files::StopHook>,
}
