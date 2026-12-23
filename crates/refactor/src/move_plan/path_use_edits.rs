use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PathUseEdits {
    pub edits: BTreeMap<String, Vec<crate::ImportEdit>>,
    pub path_only: BTreeSet<String>,
    pub moved: Vec<String>,
    pub blanked: Vec<String>,
}
