use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct MoveFiles {
    pub contents: BTreeMap<String, String>,
    pub folder_has_init: bool,
    pub siblings_have_init: bool,
    pub init_path: String,
}
