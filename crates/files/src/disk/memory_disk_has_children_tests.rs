// codechi:test zut
use super::memory_disk_has_children::has_children;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::path::Path;

#[test]
fn has_children_rows() {
    let nodes = Tree::from([
        ("/a".into(), Node::Dir { mode: 0o755 }),
        ("/ab".into(), Node::Dir { mode: 0o755 }),
        ("/ab/x".into(), Node::Symlink { text: "/ab".into() }),
        ("/empty".into(), Node::Dir { mode: 0o755 }),
    ]);
    for (row, path, expected) in [
        ("with_child", "/ab", true),
        ("empty", "/empty", false),
        ("symlink", "/ab/x", false),
        ("prefix_sibling", "/a", false),
    ] {
        assert_eq!(has_children(&nodes, Path::new(path)), expected, "{row}");
    }
}
