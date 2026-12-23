// codechi:test zut
use super::memory_disk_file_body::MemoryDiskFileBody;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_walk::walk;
use super::memory_disk_tree::Tree;
use std::io::ErrorKind::{NotADirectory, NotFound, Other, PermissionDenied};
use std::path::{Path, PathBuf};

#[test]
fn walk_rows() {
    let nodes = Tree::from([
        ("/".into(), Node::Dir { mode: 0o755 }),
        ("/a".into(), Node::Dir { mode: 0o755 }),
        ("/a/f".into(), Node::File(MemoryDiskFileBody { bytes: vec![].into(), mode: 0o644.into() }.into())),
        ("/a/rel".into(), Node::Symlink { text: "f".into() }),
        ("/a/abs".into(), Node::Symlink { text: "/locked".into() }),
        ("/locked".into(), Node::Dir { mode: 0o600 }),
        ("/loop".into(), Node::Symlink { text: "loop".into() }),
    ]);
    for (row, path, expected) in [
        ("plain", "f", Ok("/a/f")),
        ("dot", "./f", Ok("/a/f")),
        ("parent", "..", Ok("/")),
        ("relative_link", "rel", Ok("/a/f")),
        ("absolute_link", "abs", Ok("/locked")),
        ("missing", "missing/f", Err(NotFound)),
        ("through_file", "f/sub", Err(NotADirectory)),
        ("locked", "/locked/sub", Err(PermissionDenied)),
        ("link_loop", "/loop", Err(Other)),
    ] {
        let mut remaining = 2;
        let result = walk(&nodes, "/a".into(), Path::new(path), &mut remaining);
        if expected == Err(Other) {
            assert_eq!(result.as_ref().unwrap_err().to_string(), "link loop", "{row}");
            assert_eq!(remaining, 0, "{row}");
        }
        assert_eq!(result.map_err(|e| e.kind()), expected.map(PathBuf::from), "{row}");
    }
}
