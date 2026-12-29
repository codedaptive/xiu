use std::collections::BTreeMap;
use std::path::Path;

pub(super) struct MoveFiles<'a> {
    pub disk: &'a dyn files::Disk,
    pub repo: &'a Path,
    pub walls: Option<&'a str>,
    pub contents: BTreeMap<String, String>,
    pub folder_has_init: bool,
    pub siblings_have_init: bool,
    pub init_path: String,
}
