// codechi:test zit
use super::scratch_dir_tests::ScratchDir;
use crate::disk::{disk_contract::run_contract, Disk, RealDisk};

#[test]
fn real_disk_contract() {
    let scratch = ScratchDir::new();
    let disk = RealDisk;
    let root = disk.canonicalize(scratch.path()).unwrap();
    run_contract(&disk, &root, !cfg!(unix));
}
