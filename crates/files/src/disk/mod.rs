#[path = "disk.rs"]
mod interface;
#[cfg(test)]
pub(crate) mod disk_contract;
mod disk_entry;
mod entry_kind;
#[cfg(test)]
mod memory_disk;
#[cfg(test)]
mod memory_disk_node;
#[cfg(test)]
mod memory_disk_ops;
#[cfg(test)]
mod memory_disk_tests;
mod real_disk;

pub(crate) use interface::Disk;
pub(crate) use disk_entry::DiskEntry;
pub(crate) use entry_kind::EntryKind;
#[cfg(test)]
pub(crate) use memory_disk::MemoryDisk;
pub(crate) use real_disk::RealDisk;
