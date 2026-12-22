// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::disk::{disk_contract::run_contract, Disk, RealDisk};

#[test]
fn real_disk_contract() {
    let scratch = ScratchDir::new();
    let disk = RealDisk;
    let root = disk.canonicalize(scratch.path()).unwrap();
    run_contract(&disk, &root, !cfg!(unix));
}

#[cfg(unix)]
#[test]
fn real_disk_other_entry_metadata() {
    use crate::disk::EntryKind;
    use std::os::unix::{fs::symlink, net::UnixDatagram};

    let scratch = ScratchDir::new();
    let socket_path = scratch.path().join("socket");
    let _socket = UnixDatagram::bind(&socket_path).unwrap();
    let link = scratch.path().join("link");
    symlink("socket", &link).unwrap();
    assert_eq!(RealDisk.symlink_metadata(&socket_path).unwrap().kind, EntryKind::Other);
    assert_eq!(RealDisk.metadata(&link).unwrap().kind, EntryKind::Other);
}
