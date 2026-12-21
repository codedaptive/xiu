// codechi:test zut
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_put::put;
use super::memory_disk_tree::Tree;
use std::io::ErrorKind::AlreadyExists;
use std::path::Path;

#[test]
fn put_rows() {
    for (row, path, expected, mode) in [
        ("vacant", "/new", Ok(()), 0o755),
        ("occupied", "/old", Err(AlreadyExists), 0o700),
    ] {
        let mut nodes = Tree::from([("/old".into(), Node::Dir { mode: 0o700 })]);
        let result = put(&mut nodes, path.into(), Node::Dir { mode: 0o755 });
        assert_eq!(result.map_err(|e| e.kind()), expected, "{row}");
        assert!(matches!(nodes.get(Path::new(path)), Some(Node::Dir { mode: m }) if *m == mode), "{row}");
    }
}
