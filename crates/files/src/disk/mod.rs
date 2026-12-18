#[path = "disk.rs"]
mod interface;
mod disk_entry;
mod entry_kind;
#[cfg(test)]
mod memory_disk;
mod real_disk;

pub(crate) use interface::Disk;
pub(crate) use disk_entry::DiskEntry;
pub(crate) use entry_kind::EntryKind;
#[cfg(test)]
pub(crate) use memory_disk::MemoryDisk;
pub(crate) use real_disk::RealDisk;
