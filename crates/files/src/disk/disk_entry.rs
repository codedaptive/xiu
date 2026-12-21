use super::EntryKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DiskEntry {
    pub(crate) kind: EntryKind,
    pub(crate) mode: u32,
}
