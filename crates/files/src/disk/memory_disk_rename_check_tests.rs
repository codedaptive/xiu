// codechi:test zut
use super::memory_disk_file_body::MemoryDiskFileBody;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_rename_check::rename_check;
use super::memory_disk_tree::Tree;
use std::io::ErrorKind::{InvalidInput, IsADirectory, NotFound};
use std::path::Path;

#[test]
fn rename_check_rows() {
    let file = || Node::File(MemoryDiskFileBody { bytes: vec![].into(), mode: 0o644.into() }.into());
    let nodes = Tree::from([
        ("/a".into(), Node::Dir { mode: 0o755 }),
        ("/a/b".into(), Node::Dir { mode: 0o755 }),
        ("/a/b/f".into(), file()),
        ("/empty".into(), Node::Dir { mode: 0o755 }),
        ("/f".into(), file()),
        ("/g".into(), file()),
    ]);
    for (row, from, to, expected) in [
        ("missing_same_path", "/missing", "/missing", Err(NotFound)),
        ("same_file", "/f", "/f", Ok(false)),
        ("same_folder", "/a", "/a", Ok(false)),
        ("file_onto_file", "/f", "/g", Ok(true)),
        ("file_onto_folder", "/f", "/empty", Err(IsADirectory)),
        ("folder_onto_full", "/empty", "/a", Err(IsADirectory)),
        ("into_subtree", "/a", "/a/new", Err(InvalidInput)),
        ("folder_onto_file", "/a", "/f", Err(InvalidInput)),
        ("folder_onto_empty", "/a", "/empty", Ok(true)),
        ("full_before_subtree", "/a", "/a/b", Err(IsADirectory)),
    ] {
        assert_eq!(rename_check(&nodes, Path::new(from), Path::new(to)).map_err(|e| e.kind()), expected, "{row}");
    }
}
