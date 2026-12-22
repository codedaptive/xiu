use super::EntryKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskEntry {
    pub kind: EntryKind,
    pub mode: u32,
    pub len: u64,
}
