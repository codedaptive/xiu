// codechi:test zut
use super::kept_overlap;
use files::{Disk, Kept, KeptOp, KeptSide, MemoryDisk};
use std::path::Path;

#[test]
fn kept_overlap_rows() {
    let disk = MemoryDisk::new();
    disk.create_dir_all(Path::new("/repo/a")).unwrap();
    disk.write_new(Path::new("/repo/a/b.rs"), b"").unwrap();
    disk.symlink(Path::new("/repo/a"), Path::new("/repo/link")).unwrap();
    let kept = [Kept::with_sides(
        "batch",
        vec!["a/b.rs".into()],
        vec![KeptSide { path: "a/b.rs".into(), link: false, op: KeptOp::Write }],
    )];
    for (path, expected) in [
        ("a/b.rs", Some("a/b.rs")),
        ("a", Some("a")),
        ("other.rs", None),
        ("link/b.rs", Some("link/b.rs")),
    ] {
        let overlap = kept_overlap(&disk, Path::new("/repo"), &[path.into()], &kept);
        assert_eq!(overlap.map(|(_, name)| name).as_deref(), expected, "{path}");
    }
}
