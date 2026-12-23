// codechi:test zut
use super::kept_overlap_resolved;
use files::{Disk, Kept, KeptOp, KeptSide, MemoryDisk};
use std::path::Path;

#[test]
fn kept_overlap_resolved_rows() {
    let kept = [
        Kept::with_sides(
            "nested",
            vec!["a/b.rs".into()],
            vec![KeptSide { path: "a/b.rs".into(), link: false, op: KeptOp::Write }],
        ),
        Kept::with_sides(
            "root",
            vec!["b.rs".into()],
            vec![KeptSide { path: "b.rs".into(), link: false, op: KeptOp::Write }],
        ),
    ];
    for (path, has_a, expected) in [
        ("a/../b.rs", true, Some("a/../b.rs")),
        ("a/../a/b.rs", true, Some("a/../a/b.rs")),
        ("a/b.rs", true, Some("a/b.rs")),
        ("other.rs", true, None),
        ("", true, None),
        (".", true, None),
        ("/b.rs", true, None),
        ("../x", true, None),
        ("a/../../x", true, None),
        ("a/..", true, None),
        ("a/../b.rs", false, None),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(Path::new("/repo")).unwrap();
        if has_a {
            disk.create_dir_all(Path::new("/repo/a")).unwrap();
            disk.write_new(Path::new("/repo/a/b.rs"), b"").unwrap();
        }
        disk.write_new(Path::new("/repo/b.rs"), b"").unwrap();
        let overlap = kept_overlap_resolved(&disk, Path::new("/repo"), path, &kept);
        assert_eq!(overlap.map(|(_, name)| name).as_deref(), expected, "{path}, has_a={has_a}");
    }
}
