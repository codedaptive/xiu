use std::cell::Cell;

#[derive(Debug)]
pub(super) struct MemoryDiskFileBody {
    pub(super) bytes: Vec<u8>,
    pub(super) mode: Cell<u32>,
}
