// codechi:test zut
use super::{disk_contract::run_contract, Disk, MemoryDisk};
use std::path::Path;

#[test]
fn memory_disk_contract() {
    let disk = MemoryDisk::new();
    let root = Path::new("/work");
    assert!(disk.create_dir_all(root).is_ok(), "create contract root");
    run_contract(&disk, root, false);
}
