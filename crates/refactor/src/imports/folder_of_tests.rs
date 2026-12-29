// codechi:test zut

use super::folder_of::folder_of;

#[test]
fn folder_of_counts_only_a_whole_index_leaf_at_the_root() {
    for (module, expected) in [("index", Some("")), ("reindex", None)] {
        assert_eq!(folder_of(module), expected, "{module}");
    }
}
