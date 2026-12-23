// codechi:test zut
use super::memory_disk_file_body::MemoryDiskFileBody;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_search::search;
use super::memory_disk_tree::Tree;
use std::io::ErrorKind::{NotADirectory, NotFound, PermissionDenied};
use std::path::Path;

#[test]
fn search_rows() {
    let nodes = Tree::from([
        ("/open".into(), Node::Dir { mode: 0o100 }),
        ("/locked".into(), Node::Dir { mode: 0o677 }),
        ("/file".into(), Node::File(MemoryDiskFileBody { bytes: vec![].into(), mode: 0o644.into() }.into())),
        ("/link".into(), Node::Symlink { text: "/open".into() }),
    ]);
    for (row, path, expected) in [
        ("owner_x", "/open", Ok(())),
        ("no_owner_x", "/locked", Err(PermissionDenied)),
        ("file", "/file", Err(NotADirectory)),
        ("symlink", "/link", Err(NotADirectory)),
        ("absent", "/absent", Err(NotFound)),
    ] {
        assert_eq!(search(&nodes, Path::new(path)).map_err(|e| e.kind()), expected, "{row}");
    }
}
