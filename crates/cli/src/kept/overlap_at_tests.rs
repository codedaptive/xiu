// codechi:test zut
use super::overlap_at::overlap_at;
use files::{Disk, Kept, KeptOp, KeptSide, MemoryDisk};
use std::path::Path;

#[test]
fn overlap_at_rows() {
    use KeptOp::{Delete, MoveDestination, MoveSource, Write};
    let disk = MemoryDisk::new();
    disk.create_dir_all(Path::new("/repo/a")).unwrap();
    disk.write_new(Path::new("/repo/a/b.rs"), b"").unwrap();
    disk.symlink(Path::new("/repo/a"), Path::new("/repo/link")).unwrap();
    for (name, repo, calls, sides, expected) in [
        ("link delete", "/repo", vec!["a/b.rs"], vec![("link", true, Delete)], None),
        ("link move source", "/repo", vec!["a/b.rs"], vec![("link", true, MoveSource)], None),
        ("link move destination", "/repo", vec!["a/b.rs"], vec![("link", true, MoveDestination)], None),
        ("link write", "/repo", vec!["a/b.rs"], vec![("link", true, Write)], Some("a/b.rs")),
        ("non-link delete", "/repo", vec!["a/b.rs"], vec![("link", false, Delete)], Some("a/b.rs")),
        ("held parent", "/repo", vec!["a/b.rs"], vec![("a", false, Write)], Some("a/b.rs")),
        ("first call", "/repo", vec!["link/b.rs", "a/b.rs"], vec![("a", false, Write)], Some("link/b.rs")),
        ("second side", "/repo", vec!["a/b.rs"], vec![("other.rs", false, Write), ("a", false, Write)], Some("a/b.rs")),
        ("missing repo", "/missing", vec!["a/b.rs"], vec![("a", false, Write)], None),
    ] {
        let named: Vec<_> = calls.iter().map(|&path| (path, path.into())).collect();
        let paths = sides.iter().map(|(path, _, _)| (*path).into()).collect();
        let sides = sides.into_iter().map(|(path, link, op)| KeptSide { path: path.into(), link, op }).collect();
        let kept = [Kept::with_sides("batch", paths, sides)];
        let result = overlap_at(&disk, Path::new(repo), &named, &kept);
        assert_eq!(result.map(|(record, path)| (record.batch_id.as_str(), path)), expected.map(|path| ("batch", path.to_string())), "{name}");
    }
}
