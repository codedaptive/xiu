// codechi:test zut
use super::normalise_repo_path;
use std::path::PathBuf;

#[test]
fn normalise_repo_path_drops_dots_and_refuses_empty_absolute_dotdot_and_root_paths() {
    let rows: [(&str, Result<&str, &str>); 15] = [
        ("src/lib.rs", Ok("src/lib.rs")),
        ("./src/./lib.rs", Ok("src/lib.rs")),
        ("a/../b.rs", Err("`a/../b.rs` has a `..` part; give the path from the repository root without one.")),
        (
            "a/b/../../c/d.rs",
            Err("`a/b/../../c/d.rs` has a `..` part; give the path from the repository root without one."),
        ),
        ("src/", Ok("src")),
        ("", Err("The path is empty; give a file path relative to the repository.")),
        ("/etc/passwd", Err("`/etc/passwd` is an absolute path; give a file path relative to the repository.")),
        ("C:\\x.rs", Err("`C:\\x.rs` is an absolute path; give a file path relative to the repository.")),
        ("c:x.rs", Err("`c:x.rs` is an absolute path; give a file path relative to the repository.")),
        ("\\x.rs", Err("`\\x.rs` is an absolute path; give a file path relative to the repository.")),
        ("../x.rs", Err("`../x.rs` leads out of the repository.")),
        ("a/../../x.rs", Err("`a/../../x.rs` leads out of the repository.")),
        ("a/../..", Err("`a/../..` leads out of the repository.")),
        (".", Err("`.` names the repository itself, not a file in it.")),
        ("a/..", Err("`a/..` has a `..` part; give the path from the repository root without one.")),
    ];
    for (given, want) in rows {
        let want = want.map(PathBuf::from).map_err(str::to_string);
        assert_eq!(normalise_repo_path(given), want, "{given:?}");
    }
}
