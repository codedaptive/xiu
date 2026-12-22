// codechi:test zut
use super::slashed_path::slashed_path;
use std::path::PathBuf;

#[test]
fn slashed_path_joins_the_components_with_forward_slashes() {
    let rows: [(PathBuf, &str); 4] = [
        (PathBuf::from("a"), "a"),
        (PathBuf::from("a/b/c.txt"), "a/b/c.txt"),
        (["src", "file_verbs", "mod.rs"].iter().collect(), "src/file_verbs/mod.rs"),
        (PathBuf::from(""), ""),
    ];
    for (given, want) in rows {
        assert_eq!(slashed_path(&given), want, "{given:?}");
    }
}
