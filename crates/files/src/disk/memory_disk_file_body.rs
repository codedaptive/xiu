use std::cell::{Cell, RefCell};

#[derive(Debug)]
pub(super) struct MemoryDiskFileBody {
    pub(super) bytes: RefCell<Vec<u8>>,
    pub(super) mode: Cell<u32>,
}
