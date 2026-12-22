// codechi:test zut
use super::memory_disk_file_body::MemoryDiskFileBody;
use super::memory_disk_location_in::location_in;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::io::ErrorKind::{NotADirectory, NotFound, PermissionDenied};
use std::path::{Path, PathBuf};

#[test]
fn location_in_rows() {
    let file = Node::File(MemoryDiskFileBody { bytes: vec![].into(), mode: 0o644.into() }.into());
    let nodes = Tree::from([
        ("/".into(), Node::Dir { mode: 0o755 }),
        ("/d".into(), Node::Dir { mode: 0o755 }),
        ("/d/f".into(), file.clone()),
        ("/file".into(), file),
        ("/d/link".into(), Node::Symlink { text: "f".into() }),
        ("/ln".into(), Node::Symlink { text: "/d".into() }),
        ("/d/flink".into(), Node::Symlink { text: "/file".into() }),
        ("/locked".into(), Node::Dir { mode: 0o677 }),
    ]);
    for (row, path, expected) in [
        ("plain", "/d/f", Ok("/d/f")),
        ("absent_leaf", "/d/new", Ok("/d/new")),
        ("link_leaf_not_followed", "/d/link", Ok("/d/link")),
        ("parent_link_followed", "/ln/f", Ok("/d/f")),
        ("root", "/", Ok("/")),
        ("trailing_parent", "/d/..", Ok("/")),
        ("missing_parent", "/nope/f", Err(NotFound)),
        ("parent_is_file", "/file/x", Err(NotADirectory)),
        ("parent_link_to_file", "/d/flink/x", Err(NotADirectory)),
        ("locked_parent", "/locked/x", Err(PermissionDenied)),
    ] {
        let result = location_in(&nodes, Path::new(path));
        assert_eq!(result.map_err(|e| e.kind()), expected.map(PathBuf::from), "{row}");
    }
}
