use super::normalise_repo_path;
use std::path::PathBuf;

#[test]
fn normalise_repo_path_folds_the_text_and_refuses_paths_outside_the_repository() {
    let rows: [(&str, Result<&str, &str>); 14] = [
        ("src/lib.rs", Ok("src/lib.rs")),
        ("./src/./lib.rs", Ok("src/lib.rs")),
        ("a/../b.rs", Ok("b.rs")),
        ("a/b/../../c/d.rs", Ok("c/d.rs")),
        ("src/", Ok("src")),
        ("", Err("The path is empty; give a file path relative to the repository.")),
        ("/etc/passwd", Err("`/etc/passwd` is an absolute path; give a file path relative to the repository.")),
        ("C:\\x.rs", Err("`C:\\x.rs` is an absolute path; give a file path relative to the repository.")),
        ("c:x.rs", Err("`c:x.rs` is an absolute path; give a file path relative to the repository.")),
        ("\\x.rs", Err("`\\x.rs` is an absolute path; give a file path relative to the repository.")),
        ("../x.rs", Err("`../x.rs` leads out of the repository.")),
        ("a/../../x.rs", Err("`a/../../x.rs` leads out of the repository.")),
        (".", Err("`.` names the repository itself, not a file in it.")),
        ("a/..", Err("`a/..` names the repository itself, not a file in it.")),
    ];
    for (given, want) in rows {
        let want = want.map(PathBuf::from).map_err(str::to_string);
        assert_eq!(normalise_repo_path(given), want, "{given:?}");
    }
}
